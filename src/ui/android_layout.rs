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

/// Measure each Home shelf once, then reuse that space outside the viewport.
/// A scope and a placeholder each consume one auto ID, so cards in subsequent
/// shelves keep their touch, scroll and popup state while the page moves.
pub fn home_shelf(ui: &mut Ui, slot: usize, content: egui::Id, draw: impl FnOnce(&mut Ui)) {
    let key = ui.make_persistent_id(("home-height", slot));
    let layout = content.with((ui.available_width().to_bits(), ui.ctx().pixels_per_point().to_bits()));
    let cached = ui.ctx().data(|d| d.get_temp::<(egui::Id, f32)>(key));
    if let Some((old, height)) = cached
        && old == layout
        && !ui.is_sizing_pass()
    {
        let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), height));
        // Keep shadows and a small lead-in on either side of the viewport.
        if !ui.clip_rect().expand(64.0).intersects(rect) {
            ui.advance_cursor_after_rect(rect);
            return;
        }
    }
    let rect = ui.push_id(key, draw).response.rect;
    if !ui.is_sizing_pass() && cached != Some((layout, rect.height())) {
        ui.ctx().data_mut(|d| d.insert_temp(key, (layout, rect.height())));
    }
}
