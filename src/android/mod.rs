//! JNI boundary. Never wait for a picker or a browser on the native event loop.
pub mod covers;
pub(crate) mod load_control;
pub mod files;
pub mod network;
pub mod music;
pub mod pcm;
pub mod playlist;
pub mod song_search;
pub mod video_cache;
pub(crate) mod policy;

static UI_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn system_light() -> Option<bool> {
    policy::system_light(UI_MODE.load(std::sync::atomic::Ordering::Relaxed))
}

pub static SAVE_NOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static HIDE_SEARCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

use android_activity::AndroidApp;
use jni::{JNIEnv, JavaVM, objects::{GlobalRef, JObject, JString, JValue}};
use souvlaki::{MediaControlEvent, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};
use std::{path::PathBuf, sync::Mutex, time::Duration};

struct Host {
    vm: JavaVM,
    looper: android_activity::AndroidAppWaker,
    activity: GlobalRef,
}

// Workers can finish after the activity releases its Java references.
// App-private storage belongs to the process and survives activity recreation.
static DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
static HOST: Mutex<Option<std::sync::Arc<Host>>> = Mutex::new(None);
static CONTEXT: Mutex<Option<egui::Context>> = Mutex::new(None);

fn host_for(app: &AndroidApp) -> anyhow::Result<Host> {
    // Android owns these two pointers for the lifetime of the activity.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let mut env = vm.attach_current_thread()?;
    let activity = env.new_global_ref(activity)?;
    let dir = match app.internal_data_path().filter(|path| path.is_absolute()) {
        Some(dir) => dir,
        None => {
            // Some devices omit the NativeActivity path. Ask the same
            // Activity for its private directory, never shared storage.
            let file = env.call_method(&activity, "getFilesDir", "()Ljava/io/File;", &[])?.l()?;
            let name = env.call_method(file, "getAbsolutePath", "()Ljava/lang/String;", &[])?.l()?;
            PathBuf::from(String::from(env.get_string(&JString::from(name))?))
        }
    };
    anyhow::ensure!(dir.is_absolute(), "Missing Android private files directory");
    std::fs::create_dir_all(&dir)?;
    DATA_DIR.get_or_init(|| dir);
    drop(env);
    Ok(Host { vm, activity, looper: app.create_waker() })
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let host = match host_for(&app) {
        Ok(host) => host,
        Err(error) => {
            eprintln!("Aeri: Android initialization failed: {error:#}");
            return;
        }
    };
    *HOST.lock().unwrap() = Some(std::sync::Arc::new(host));
    if let Ok(value) = call("ui-mode", "") && let Ok(mode) = value.parse::<u8>() {
        UI_MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
    }
    if let Err(e) = crate::main(app) {
        log::error!("Android: {e}");
    }
    CONTEXT.lock().unwrap().take();
    HOST.lock().unwrap().take();
}

pub fn data_dir() -> PathBuf {
    DATA_DIR.get().expect("android_main initializes storage before the app").clone()
}

pub fn connect(ctx: &egui::Context) {
    *CONTEXT.lock().unwrap() = Some(ctx.clone());
}

pub fn wake() {
    // egui coalesces repaint requests until the next frame. There may be no
    // next frame for hours, so notify the native looper independently.
    if let Some(host) = HOST.lock().unwrap().as_ref() {
        host.looper.wake();
    }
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
        "ui-mode" => {
            if UI_MODE.swap(at as u8, std::sync::atomic::Ordering::Relaxed) != at as u8 {
                wake();
            }
            return;
        }
        "save-state" => {
            SAVE_NOW.store(true, std::sync::atomic::Ordering::Release);
            wake();
            return;
        }
        "keyboard-closed" => {
            HIDE_SEARCH.store(true, std::sync::atomic::Ordering::Release);
            wake();
            return;
        }
        "network" => { network::update(at as u64); return; }
        "microphone" => {
            MIC_REPLY.store(if at == 1 { 1 } else { -1 }, std::sync::atomic::Ordering::Release);
            wake();
            return;
        }
        "pip" => {
            PIP.store(at > 0, std::sync::atomic::Ordering::Release);
            if at < 0 { PIP_FAILED.store(true, std::sync::atomic::Ordering::Release); }
            wake();
            return;
        }
        "play" => Play,
        "pause" => Pause,
        "next" => Next,
        "prev" => Previous,
        "forward" => Seek(souvlaki::SeekDirection::Forward),
        "rewind" => Seek(souvlaki::SeekDirection::Backward),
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
pub static MIC_REPLY: std::sync::atomic::AtomicI8 = std::sync::atomic::AtomicI8::new(0);
pub use winit::platform::android::task::PICTURE_IN_PICTURE as PIP;
pub static PIP_FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// Insets arrive in window pixels, including the camera cutout and IME.
// Convert on each pass because zoom and display density can change independently.
static INSETS: Mutex<[i32; 4]> = Mutex::new([0; 4]);

#[unsafe(no_mangle)]
extern "system" fn Java_app_aerimusic_android_AeriActivity_insets(
    _: JNIEnv, _: JObject, left: i32, top: i32, right: i32, bottom: i32,
) {
    *INSETS.lock().unwrap() = [left, top, right, bottom];
    wake();
}

pub fn input(raw: &mut egui::RawInput, scale: f32) {
    let [left, top, right, bottom] = INSETS.lock().unwrap().map(|px| px as f32 / scale.max(0.01));
    let mut safe = egui::SafeAreaInsets::default();
    safe.0.left = left;
    safe.0.right = right;
    safe.0.top = top;
    safe.0.bottom = bottom;
    raw.safe_area_insets = Some(if PIP.load(std::sync::atomic::Ordering::Acquire) {
        egui::SafeAreaInsets::default()
    } else { safe });
    raw.events.append(&mut INPUT.lock().unwrap());
}

// The real Android editor owns the composing span and selection. Rust
// receives complete values, including autocorrect, paste and replacement.
static LIST_EDIT: Mutex<Option<playlist::Edit>> = Mutex::new(None);

pub fn playlist_input(id: egui::Id) -> (Option<String>, Option<(usize, usize)>) {
    let mut input = LIST_EDIT.lock().unwrap();
    let Some(edit) = input.as_mut().filter(|e| e.owner == id.value()) else { return (None, None) };
    (edit.text.take(), Some(edit.selection))
}

pub fn reset_playlist_input() {
    LIST_EDIT.lock().unwrap().take();
}

fn editor_bounds(ui: &egui::Ui, rect: egui::Rect, font: f32) -> [i32; 5] {
    let scale = ui.ctx().pixels_per_point();
    let area = rect.intersect(ui.clip_rect()).intersect(ui.ctx().content_rect());
    let px = |n: f32| (n * scale).round() as i32;
    [px(area.left()), px(area.top()), px(area.width().max(0.)), px(area.height().max(0.)), px(font)]
}

pub fn playlist_field(ui: &egui::Ui, edit: &egui::Response, rect: egui::Rect, text: &str, clear: bool) {
    let bounds = editor_bounds(ui, rect, 14.);
    let tint = crate::theme::text().to_array();
    let key = egui::Id::unique("playlist-native-position");
    let state = (edit.id, bounds, tint);
    if !clear && ui.data(|d| d.get_temp::<(egui::Id, [i32; 5], [u8; 4])>(key)) == Some(state) { return; }
    ui.data_mut(|d| d.insert_temp(key, state));
    send("playlist-field", &serde_json::json!([edit.id.value().to_string(), bounds, tint, text,
        crate::tr!("ui-find-list"), clear]).to_string());
}

static SEARCH_EDIT: std::sync::LazyLock<Mutex<playlist::SearchInput>> =
    std::sync::LazyLock::new(Default::default);

pub fn search_input(query: &mut String) -> (bool, Option<(usize, usize)>, bool) {
    SEARCH_EDIT.lock().unwrap().apply(query)
}

pub fn reset_search_input() {
    SEARCH_EDIT.lock().unwrap().close();
}

pub fn search_field(ui: &egui::Ui, rect: egui::Rect, text: &str, hint: &str, clear: bool) {
    let session = SEARCH_EDIT.lock().unwrap().attach(clear);
    let bounds = editor_bounds(ui, rect, 15.);
    let key = egui::Id::unique("main-search-position");
    let state = (session, bounds);
    if ui.data(|d| d.get_temp::<(u64, [i32; 5])>(key)) == Some(state) { return; }
    ui.data_mut(|d| d.insert_temp(key, state));
    // A prefix distinguishes main search sessions from numeric playlist IDs.
    send("playlist-field", &serde_json::json!([format!("s{session}"), bounds, [], text, hint, clear]).to_string());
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
        // The focused Java editor owns this IME. Leaving the request in
        // PlatformOutput makes winit also try to focus the NativeActivity.
        output.ime.take().is_some()
    });
    let list = crate::ui::android_layout::playlist_editing(ctx);
    let main = ctx.memory(|m| m.has_focus(crate::ui::android_layout::search_id()));
    let mode = if list { 3u8 } else if main { 2 } else if ime { 1 } else { 0 };
    let id = egui::Id::unique("android-keyboard");
    let old = ctx.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<u8>(id), mode));
    if old == 2 && !main { reset_search_input(); }
    if old == 3 && !list {
        ctx.data_mut(|d| d.remove::<(egui::Id, [i32; 5], [u8; 4])>(egui::Id::unique("playlist-native-position")));
    }
    // Both searches use the same EditText. Never hide it after another
    // search has just taken ownership, or focus the generic keyboard over it.
    if matches!(old, 2 | 3) && mode < 2 {
        send("playlist-close", "");
    }
    if mode < 2 && (old != mode || (ime && ctx.input(|i| i.pointer.any_click()))) {
        send("keyboard", if mode == 1 { "1" } else { "0" });
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_app_aerimusic_android_AeriActivity_edit(
    mut env: JNIEnv, _: JObject, action: i32, value: JString,
) {
    use egui::{Event, ImeEvent, Key};
    let Ok(text) = env.get_string(&value) else { return };
    let text = String::from(text);
    if matches!(action, 12 | 13) {
        if let Some(edit) = playlist::Edit::parse(&text)
            && SEARCH_EDIT.lock().unwrap().receive(edit, action == 13) {
            wake();
        }
        return;
    }
    if action == 11 {
        if let Some(edit) = playlist::Edit::parse(&text) {
            *LIST_EDIT.lock().unwrap() = Some(edit);
            wake();
        }
        return;
    }
    if action == 6 {
        *network::VOICE.lock().unwrap() = Some(text);
        wake();
        return;
    }
    let mut queue = INPUT.lock().unwrap();
    match action {
        0 => queue.push(Event::Text(text)),
        7 => queue.push(Event::Copy),
        8 => queue.push(Event::Cut),
        9 => queue.push(Event::Paste(text)),
        10 => {
            for pressed in [true, false] {
                queue.push(Event::Key {
                    key: Key::A, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::COMMAND,
                });
            }
        }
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
        "rewind" => crate::tr!("ui-rewind-ten"),
        "forward" => crate::tr!("ui-forward-ten"),
        "next" => crate::tr!("ui-next"),
        "pause" => crate::tr!("ui-pause"),
        _ => crate::tr!("ui-play"),
    };
    env.new_string(label).map(JString::into_raw).unwrap_or(std::ptr::null_mut())
}

/// Run JNI on the calling worker. Do not retain local references between frames.
fn on_worker<T>(host: &Host, f: impl FnOnce(&mut JNIEnv) -> anyhow::Result<T>) -> anyhow::Result<T> {
    let mut env = host.vm.attach_current_thread_permanently()?;
    let result = env.with_local_frame(24, f);
    if env.exception_check()? {
        env.exception_clear()?;
        anyhow::bail!("Android worker operation failed");
    }
    result
}

pub fn artwork(key: &str, bytes: &[u8]) -> anyhow::Result<()> {
    let host = HOST.lock().unwrap().clone().ok_or_else(|| anyhow::anyhow!("Activity closed"))?;
    on_worker(&host, |env| {
        let key = env.new_string(key)?;
        let data = env.byte_array_from_slice(bytes)?;
        env.call_method(&host.activity, "artwork", "(Ljava/lang/String;[B)V",
            &[JValue::Object(&key), JValue::Object(&data)])?;
        Ok(())
    })
}

pub struct Codec {
    host: std::sync::Arc<Host>,
    decoder: GlobalRef,
}

impl Codec {
    pub fn open(width: u32, height: u32, params: &[u8]) -> anyhow::Result<Self> {
        let host = HOST.lock().unwrap().clone().ok_or_else(|| anyhow::anyhow!("Activity closed"))?;
        let decoder = on_worker(&host, |env| {
            let setup = env.byte_array_from_slice(params)?;
            let decoder = env.call_method(&host.activity, "decoder", "(II[B)Lapp/aerimusic/android/Avc;",
                &[JValue::Int(width as i32), JValue::Int(height as i32), JValue::Object(&setup)])?.l()?;
            anyhow::ensure!(!decoder.is_null(), "No hardware AVC decoder");
            Ok(env.new_global_ref(decoder)?)
        })?;
        Ok(Self { host, decoder })
    }

    /// Read the three YUV planes in place, only while the codec owns the output buffer.
    pub fn decode<T>(&mut self, packet: &[u8], pts: f64, read: impl FnOnce(f64, [i32; 10], [&[u8]; 3]) -> anyhow::Result<T>) -> anyhow::Result<Option<T>> {
        use jni::objects::{JByteBuffer, JIntArray};
        on_worker(&self.host, |env| {
            let bytes = env.byte_array_from_slice(packet)?;
            let time = env.call_method(&self.decoder, "decode", "([BJ)J",
                &[JValue::Object(&bytes), JValue::Long((pts * 1e6).round() as i64)])?.j()?;
            if time == i64::MIN { return Ok(None); }
            let layout = JIntArray::from(env.get_field(&self.decoder, "layout", "[I")?.l()?);
            let mut info = [0; 10];
            env.get_int_array_region(&layout, 0, &mut info)?;
            let mut planes: [&[u8]; 3] = [&[]; 3];
            for (index, name) in ["y", "u", "v"].into_iter().enumerate() {
                let buf = JByteBuffer::from(env.get_field(&self.decoder, name, "Ljava/nio/ByteBuffer;")?.l()?);
                let ptr = env.get_direct_buffer_address(&buf)?;
                let len = env.get_direct_buffer_capacity(&buf)?;
                // SAFETY: Direct slices stay referenced by Avc and its Image until
                // the next exclusive decode/close. The closure cannot return a borrow.
                planes[index] = unsafe { std::slice::from_raw_parts(ptr, len) };
            }
            read(time as f64 / 1e6, info, planes).map(Some)
        })
    }
}

impl Drop for Codec {
    fn drop(&mut self) {
        let _ = on_worker(&self.host, |env| {
            env.call_method(&self.decoder, "close", "()V", &[])?;
            Ok(())
        });
    }
}

// Keep one JNI buffer and one local frame for this entire, time-limited run.
// The receiver belongs to this specific recognition attempt.
pub fn microphone(stop: &std::sync::atomic::AtomicBool, mut samples: impl FnMut(&[i16]) -> bool) -> anyhow::Result<()> {
    let host = HOST.lock().unwrap().clone().ok_or_else(|| anyhow::anyhow!("Activity closed"))?;
    let mut env = host.vm.attach_current_thread()?;
    let result = env.with_local_frame(8, |env| -> anyhow::Result<()> {
        let mut pcm = [0_i16; 800];
        let buffer = env.new_short_array(pcm.len() as i32)?;
        let mic = env.call_method(&host.activity, "openMicrophone", "()Lapp/aerimusic/android/AeriActivity$Microphone;", &[])?.l()?;
        let reading = (|| -> anyhow::Result<()> {
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                let n = env.call_method(&mic, "read", "([S)I", &[JValue::Object(&buffer)])?.i()?;
                anyhow::ensure!((0..=800).contains(&n), "Microphone stopped");
                if n == 0 {
                    std::thread::sleep(Duration::from_millis(20));
                    continue;
                }
                let chunk = &mut pcm[..n as usize];
                env.get_short_array_region(&buffer, 0, chunk)?;
                if !samples(chunk) { break; }
            }
            Ok(())
        })();
        if env.exception_check()? { env.exception_clear()?; }
        env.call_method(&mic, "close", "()V", &[])?;
        reading
    });
    if env.exception_check()? { env.exception_clear()?; }
    result
}
