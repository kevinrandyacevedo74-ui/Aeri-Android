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

/// The bottom panel and its hit regions use the same safe-area measurement.
/// A short landscape window can put the destinations beside the song.
#[derive(Clone, Copy, Debug)]
pub struct Dock {
    pub height: f32,
    pub mini: bool,
    inline: bool,
    nav_height: f32,
}

impl Dock {
    pub fn fit(size: egui::Vec2, loaded: bool, expanded: bool, controls_height: f32) -> Self {
        let short = size.y < 480.0;
        let mini = loaded && !expanded;
        let inline = short && mini && size.x >= 560.0;
        let nav_height = if short { 48.0 } else { 60.0 };
        let body = if expanded { controls_height } else if mini { 62.0 } else { 0.0 };
        Self { height: body + if inline { 0.0 } else { nav_height }, mini, inline, nav_height }
    }

    pub fn split(self, panel: egui::Rect) -> (egui::Rect, egui::Rect) {
        if self.inline {
            let x = panel.right() - (panel.width() * 0.40).clamp(224.0, 320.0);
            (panel.with_max_x(x), panel.with_min_x(x))
        } else {
            let y = (panel.bottom() - self.nav_height).max(panel.top());
            (panel.with_max_y(y), panel.with_min_y(y))
        }
    }

    pub fn labels(self) -> bool {
        self.nav_height >= 60.0
    }
}

pub fn destination(nav: egui::Rect, index: usize) -> egui::Rect {
    let edge = |i| egui::lerp(nav.x_range(), i as f32 / 4.0);
    egui::Rect::from_x_y_ranges(edge(index)..=edge(index + 1), nav.y_range())
}

/// Leave 14 points for the seek strip at the edge chosen by the theme.
pub fn mini_row(panel: egui::Rect, bottom: bool) -> egui::Rect {
    let delta = (panel.height() - 48.0).max(0.0);
    if bottom { panel.with_max_y(panel.bottom() - delta) } else { panel.with_min_y(panel.top() + delta) }
}

pub fn mini_buttons(row: egui::Rect) -> (Option<egui::Rect>, egui::Rect, egui::Rect) {
    let button = |n: f32| {
        let right = row.right() - 4.0 - n * 48.0;
        egui::Rect::from_x_y_ranges(right - 48.0..=right, row.y_range())
    };
    ((row.width() >= 320.0).then(|| button(2.0)), button(1.0), button(0.0))
}
