//! JNI boundary. Never wait for a picker or a browser on the native event loop.
pub mod files;

use android_activity::AndroidApp;
use jni::{JNIEnv, JavaVM, objects::{GlobalRef, JObject, JString, JValue}};
use souvlaki::{MediaControlEvent, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};
use std::{path::PathBuf, sync::Mutex, time::Duration};

struct Host {
    vm: JavaVM,
    activity: GlobalRef,
    dir: PathBuf,
}

static HOST: Mutex<Option<std::sync::Arc<Host>>> = Mutex::new(None);
static CONTEXT: Mutex<Option<egui::Context>> = Mutex::new(None);

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let Some(dir) = app.internal_data_path() else { return };
    // Both pointers are provided by android-activity for this activity's lifetime.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.unwrap();
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let activity = vm.attach_current_thread().unwrap().new_global_ref(activity).unwrap();
    *HOST.lock().unwrap() = Some(std::sync::Arc::new(Host { vm, activity, dir }));
    if let Err(e) = crate::main(app) {
        log::error!("Android: {e}");
    }
    CONTEXT.lock().unwrap().take();
    HOST.lock().unwrap().take();
}

pub fn data_dir() -> PathBuf {
    HOST.lock().unwrap().as_ref().unwrap().dir.clone()
}

pub fn connect(ctx: &egui::Context) {
    *CONTEXT.lock().unwrap() = Some(ctx.clone());
}

pub fn wake() {
    if let Some(ctx) = CONTEXT.lock().unwrap().clone() {
        ctx.request_repaint();
    }
}

pub fn call(action: &str, data: &str) -> anyhow::Result<String> {
    let host = HOST.lock().unwrap().clone().ok_or_else(|| anyhow::anyhow!("Activity closed"))?;
    let mut env = host.vm.attach_current_thread()?;
    let result = env.with_local_frame(8, |env| -> jni::errors::Result<String> {
        let op = env.new_string(action)?;
        let arg = env.new_string(data)?;
        let value = env.call_method(&host.activity, "request",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            &[JValue::Object(&op), JValue::Object(&arg)])?.l()?;
        let text: String = env.get_string(&JString::from(value))?.into();
        Ok(text)
    });
    if env.exception_check()? {
        env.exception_clear()?;
        anyhow::bail!("Android request failed: {action}");
    }
    Ok(result?)
}

pub fn send(action: &str, data: &str) {
    if let Err(e) = call(action, data) {
        log::warn!("{e}");
    }
}

type Handler = Box<dyn Fn(MediaControlEvent) + Send>;
static HANDLER: Mutex<Option<Handler>> = Mutex::new(None);

#[unsafe(no_mangle)]
extern "system" fn Java_app_aerimusic_android_AeriActivity_command(
    mut env: JNIEnv, _: JObject, event: JString, at: i64,
) {
    use MediaControlEvent::*;
    let Ok(event) = env.get_string(&event) else { return };
    let event = String::from(event);
    let ev = match event.as_str() {
        "pip" => {
            PIP.store(at != 0, std::sync::atomic::Ordering::Relaxed);
            wake();
            return;
        }
        "play" => Play,
        "pause" => Pause,
        "next" => Next,
        "prev" => Previous,
        "seek" => SetPosition(MediaPosition(Duration::from_millis(at.max(0) as u64))),
        _ => {
            if let Some(link) = crate::link::parse(&event) {
                crate::deeplink::push(link);
                wake();
            }
            return;
        }
    };
    if let Some(handler) = HANDLER.lock().unwrap().as_ref() {
        handler(ev);
    }
}

pub struct MediaControls;

impl MediaControls {
    pub fn new(_: PlatformConfig) -> anyhow::Result<Self> { Ok(Self) }

    pub fn attach(&mut self, handler: impl Fn(MediaControlEvent) + Send + 'static) -> anyhow::Result<()> {
        *HANDLER.lock().unwrap() = Some(Box::new(handler));
        Ok(())
    }

    pub fn detach(&mut self) -> anyhow::Result<()> {
        HANDLER.lock().unwrap().take();
        call("stop", "")?;
        Ok(())
    }

    pub fn set_metadata(&self, m: MediaMetadata<'_>) -> anyhow::Result<()> {
        let body = serde_json::json!([m.title, m.artist, m.album.unwrap_or_default(),
            m.duration.unwrap_or_default().as_millis(), m.cover_url.unwrap_or_default()]);
        call("track", &body.to_string())?;
        Ok(())
    }

    pub fn set_playback(&self, state: MediaPlayback) -> anyhow::Result<()> {
        let (action, position) = match state {
            MediaPlayback::Playing { progress } => ("playing", progress),
            MediaPlayback::Paused { progress } => ("paused", progress),
            MediaPlayback::Stopped => ("stop", None),
        };
        call(action, &position.map(|v| v.0.as_millis()).unwrap_or_default().to_string())?;
        Ok(())
    }
}

impl Drop for MediaControls {
    fn drop(&mut self) { let _ = self.detach(); }
}

static INPUT: Mutex<Vec<egui::Event>> = Mutex::new(Vec::new());
pub static PIP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn input(raw: &mut egui::RawInput) {
    raw.events.append(&mut INPUT.lock().unwrap());
}

pub fn output(ctx: &egui::Context) {
    let ime = ctx.output_mut(|output| {
        output.commands.retain(|cmd| match cmd {
            egui::OutputCommand::CopyText(text) => {
                send("copy", text);
                false
            }
            _ => true,
        });
        output.ime.is_some()
    });
    let id = egui::Id::unique("android-keyboard");
    let old = ctx.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<bool>(id), ime));
    if old != ime || (ime && ctx.input(|i| i.pointer.any_click())) {
        send("keyboard", if ime { "1" } else { "0" });
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_app_aerimusic_android_AeriActivity_edit(
    mut env: JNIEnv, _: JObject, action: i32, value: JString,
) {
    use egui::{Event, ImeEvent, Key};
    let Ok(text) = env.get_string(&value) else { return };
    let text = String::from(text);
    let mut queue = INPUT.lock().unwrap();
    match action {
        0 => queue.push(Event::Text(text)),
        1 => queue.push(Event::Ime(ImeEvent::Preedit { text, active_range_chars: None })),
        2 => queue.push(Event::Ime(ImeEvent::Commit(text))),
        3..=5 => {
            let key = match action { 3 => Key::Backspace, 4 => Key::Enter, _ => Key::Delete };
            for pressed in [true, false] {
                queue.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE });
            }
        }
        _ => return,
    }
    drop(queue);
    wake();
}

#[unsafe(no_mangle)]
extern "system" fn Java_app_aerimusic_android_AeriActivity_label(
    mut env: JNIEnv, _: JObject, action: JString,
) -> jni::sys::jstring {
    let Ok(action) = env.get_string(&action) else { return std::ptr::null_mut() };
    let label = match String::from(action).as_str() {
        "prev" => crate::tr!("ui-previous"),
        "next" => crate::tr!("ui-next"),
        "pause" => crate::tr!("ui-pause"),
        _ => crate::tr!("ui-play"),
    };
    env.new_string(label).map(JString::into_raw).unwrap_or(std::ptr::null_mut())
}
