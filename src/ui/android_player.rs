//! The native event loop owns App, including its queue. Keep exactly one
//! consumer of audio events, even between TerminateWindow and InitWindow.
use std::{cell::RefCell, rc::Rc, time::Duration};
use eframe::{App as FrameApp, Frame};
use super::App;

pub(crate) struct NativePlayer(Rc<RefCell<App>>, Option<super::tv::Remote>);

impl NativePlayer {
    pub(crate) fn new(app: App, ctx: egui::Context) -> Self {
        let owner = Rc::new(RefCell::new(app));
        let weak = Rc::downgrade(&owner);
        // This runs on android_main between event dispatches, never on a
        // Java binder thread and never during an egui pass. No GL or window.
        winit::platform::android::task::set_poll_task(Some(Box::new(move |paused| {
            let owner = weak.upgrade()?;
            let mut app = owner.borrow_mut();
            // A notification shade can obscure an activity without pausing it.
            // A pending transport command must not wait for a frame there either.
            if !paused && app.ch.media_rx.is_empty() {
                return None;
            }
            let now = ctx.input(|i| i.time);
            app.pump(&ctx, now);
            app.sync_sleep();
            app.sync_staged();
            if paused {
                // No drawable surface, so App::logic may never see a hidden
                // frame. PiP with a surface still draws. Keep audio independent.
                if app.spectrum_running {
                    app.audio.set_spectrum(false);
                    app.spectrum_running = false;
                }
                app.drop_cover_clip(now);
                app.release_video();
                app.skip_segments(&ctx);
                app.keep_looping(&ctx);
                super::jam::tick(&mut app);
                app.poll_offline_play();
                app.sync_scrobbles();
                app.sync_history();
            }
            app.sync_media_session(&ctx);
            let playing = app.playing();
            let timed = app.ab_stretch().is_some() || (app.sponsorblock && app.segments.as_ref().is_some_and(|(_, segments)| !segments.is_empty()));
            super::android_schedule::wait(app.hidden_wait(playing), playing, timed)
        })));
        Self(owner, super::tv::enabled().then(super::tv::Remote::default))
    }
}

impl Drop for NativePlayer {
    fn drop(&mut self) {
        winit::platform::android::task::set_poll_task(None);
    }
}

// All window and persistence operations stay with eframe.
impl FrameApp for NativePlayer {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut Frame) {
        self.0.borrow_mut().logic(ctx, frame);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut Frame) {
        let mut app = self.0.borrow_mut();
        app.ui(ui, frame);
        if let Some(remote) = &self.1
            && !crate::android::PIP.load(std::sync::atomic::Ordering::Acquire)
            && !super::android_layout::playlist_editing(ui.ctx())
        {
            remote.paint(ui.ctx(), app.accent_color());
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let mut app = self.0.borrow_mut();
        app.raw_input_hook(ctx, raw);
        if let Some(remote) = &mut self.1
            && !crate::android::PIP.load(std::sync::atomic::Ordering::Acquire)
        {
            let page = egui::Id::unique((&app.page, app.np_open, app.queue_open, app.settings_open, app.fullscreen, app.video_full));
            let editing = ctx.text_edit_focused() || super::android_layout::playlist_editing(ctx);
            if app.video_full && raw.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. })) {
                super::nowplaying::wake_video_controls(ctx);
            }
            remote.input(ctx, raw, page, editing, app.settings_open);
        }
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        self.0.borrow().clear_color(visuals)
    }

    fn persist_egui_memory(&self) -> bool { self.0.borrow().persist_egui_memory() }
    fn auto_save_interval(&self) -> Duration { self.0.borrow().auto_save_interval() }
    fn save(&mut self, storage: &mut dyn eframe::Storage) { self.0.borrow_mut().save(storage); }
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) { self.0.borrow_mut().on_exit(gl); }
}
