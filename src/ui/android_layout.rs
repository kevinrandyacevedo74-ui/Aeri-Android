//! NativeActivity spans the display. egui gives the root Ui the full viewport,
//! even with safe-area insets present. Put every panel in the same coordinates
//! as popups and the Now Playing overlay, without translating pointer events.
use egui::{Ui, UiBuilder};

pub fn content(root: &mut Ui) -> Ui {
    let safe = root.ctx().content_rect().intersect(root.max_rect());
    let mut content = root.new_child(UiBuilder::new().id_salt("android-content").max_rect(safe));
    content.set_clip_rect(safe.intersect(root.clip_rect()));
    content
}

pub fn filters(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::horizontal()
        .id_salt("mood-filters")
        .auto_shrink([false, true])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                add(ui);
            });
        });
}

pub fn typing_in_short_window(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.content_rect().height() < 235.0 && i.safe_area_insets().0.bottom > 100.0)
}
