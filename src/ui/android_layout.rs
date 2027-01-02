//! NativeActivity spans the display. egui gives the root Ui the full viewport,
//! even with safe-area insets present. Put every panel in the same coordinates
//! as popups and the Now Playing overlay, without translating pointer events.
use egui::{Ui, UiBuilder};

/// The usual layer painter is clipped to content_rect. Fills must reach
/// the physical edges, while input always uses the inset content child.
pub fn edge_painter(ctx: &egui::Context, layer: egui::LayerId) -> egui::Painter {
    egui::Painter::new(ctx.clone(), layer, ctx.viewport_rect())
}

pub fn content(root: &mut Ui) -> Ui {
    let safe = root.ctx().content_rect().intersect(root.max_rect());
    let mut content = root.new_child(UiBuilder::new().id_salt("android-content").max_rect(safe));
    content.set_clip_rect(safe.intersect(root.clip_rect()));
    content
}

pub fn filters(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let out = egui::ScrollArea::horizontal()
        .id_salt("mood-filters")
        .auto_shrink([false, true])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                add(ui);
            });
        });
    nested_drag(ui, out.id);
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

pub fn fit_picture(screen: egui::Rect, aspect: f32) -> egui::Rect {
    let h = screen.height().min(screen.width() / aspect);
    egui::Rect::from_center_size(screen.center(), egui::vec2(h * aspect, h))
}

/// Short labels lend space to longer translations. Keep the full row inside
/// the phone, including when the optional Comments panel is visible.
pub fn panel_tabs(header: egui::Rect, widths: &[f32]) -> Vec<egui::Rect> {
    let n = widths.len() as f32;
    let gap = 4.0;
    let room = (header.width() - (n - 1.0) * gap).max(0.0);
    let base = 50.0_f32.min(room / n);
    let weight = |w: f32| (w + 14.0 - base).max(5.0);
    let total: f32 = widths.iter().map(|w| weight(*w)).sum();
    let mut x = header.left();
    widths.iter().map(|w| {
        let width = base + (room - base * n) * weight(*w) / total;
        let r = egui::Rect::from_min_size(egui::pos2(x, header.bottom()), egui::vec2(width, 44.0));
        x = r.right() + gap;
        r
    }).collect()
}

/// Give a vertical swipe that started on a shelf to the surrounding page.
/// egui then handles momentum, interruption and the edges just as on playlists.
pub fn page_scroll(ui: &Ui, id: egui::Id) {
    let key = ui.layer_id().id.with("page-drag-target");
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data_mut(|d| d.insert_temp(key, (pass, id.with("area"))));
}

pub fn handoff(ui: &Ui) {
    let key = ui.layer_id().id.with("page-drag-target");
    if let Some((pass, target)) = ui.data(|d| d.get_temp::<(u64, egui::Id)>(key))
        && pass == ui.ctx().cumulative_pass_nr()
        && ui.ctx().read_response(target).is_some_and(|r| r.enabled())
    {
        ui.ctx().set_dragged_id(target);
    }
}

pub fn nested_drag(ui: &Ui, id: egui::Id) {
    let drag = id.with("area");
    if ui.ctx().is_being_dragged(drag) && ui.input(|i| i.any_touches())
        && let Some(delta) = ui.ctx().read_response(drag).and_then(|r| r.total_drag_delta())
        && delta.y.abs() > 6.0 && delta.y.abs() > delta.x.abs()
    {
        handoff(ui);
    }
}

pub fn search_id() -> egui::Id {
    egui::Id::unique("android-main-search")
}

/// The keyboard shortens the content, but is not a rotation. Keep the same
/// sidebar and search position until the window itself changes size.
pub fn navigation_rect(ctx: &egui::Context) -> egui::Rect {
    let key = egui::Id::unique("android-navigation-rect");
    let viewport = ctx.viewport_rect();
    let safe = ctx.content_rect();
    if ctx.input(|i| i.safe_area_insets().0.bottom > 100.0) {
        if let Some((window, previous)) = ctx.data(|d| d.get_temp::<(egui::Rect, egui::Rect)>(key))
            && window == viewport && previous.x_range() == safe.x_range()
        {
            return previous;
        }
        return safe.with_max_y(viewport.bottom());
    }
    ctx.data_mut(|d| d.insert_temp(key, (viewport, safe)));
    safe
}

pub fn coasting(state: &egui::scroll_area::State) -> bool {
    state.velocity().y.abs() > 1.0 || state.overscroll().y.abs() > 0.5
}

/// Song columns have a nested UI. Reserve each row at its actual theme
/// height to keep pixel rounding, the last partial column and scroll range.
/// Avoid rating lookups, animation passes and response construction offscreen.
pub fn skip_song_column(ui: &mut Ui, count: usize, height: f32) -> bool {
    let clip = ui.clip_rect().expand(32.);
    let x = ui.cursor().left();
    let width = ui.available_width();
    if ui.is_sizing_pass() || (x <= clip.right() && x + width >= clip.left()) {
        return false;
    }
    for _ in 0..count {
        ui.allocate_space(egui::vec2(width, height));
    }
    true
}

/// Invisible cards keep the same layout and implicit widget ID as a rendered
/// card, without starting animations or looking up metadata.
pub fn skip_card(ui: &mut Ui, width: f32, side: f32) -> bool {
    let size = egui::vec2(width, side + 58.);
    let x = ui.cursor().left();
    let clip = ui.clip_rect().expand(32.);
    if !ui.is_sizing_pass() && (x > clip.right() || x + width < clip.left()) {
        ui.allocate_space(size);
        return true;
    }
    false
}

/// Five independent touch targets, including on a portrait video with
/// letterboxing. A short stage leaves seeking to the main player bar.
pub struct VideoControls {
    pub buttons: [egui::Rect; 5],
    pub seek: Option<egui::Rect>,
}

pub fn video_controls(area: egui::Rect) -> VideoControls {
    let width = (area.width() - 4.).max(1.);
    let pitch = (width / 5.).min(74.);
    let side = pitch.min(48.).min(area.height().max(1.));
    let seek = (area.height() >= 90. && width >= 90.).then(|| {
        egui::Rect::from_center_size(egui::pos2(area.center().x, area.bottom()-19.), egui::vec2(width-24.,34.))
    });
    let cy = area.center().y.min(seek.map_or(area.bottom(), |r| r.top()) - side/2.);
    let buttons = std::array::from_fn(|i| {
        let x = area.center().x + (i as f32 - 2.) * pitch;
        egui::Rect::from_center_size(egui::pos2(x,cy),egui::Vec2::splat(side))
    });
    VideoControls { buttons, seek }
}

/// A playlist may switch between the inline and wrapped toolbars while the
/// IME animates. Its editor belongs to the playlist, not to either toolbar.
pub fn playlist_field_width(available: f32) -> f32 {
    // An unusually narrow remainder wraps the field to the next line.
    available.clamp(132., 440.)
}

pub fn playlist_id(playlist: &str) -> egui::Id {
    egui::Id::unique("playlist-filter").with(playlist)
}

/// A focus target only. Android owns the text and the input connection.
pub fn playlist_target(ui: &Ui, inner: egui::Rect, owner: &str) -> egui::Response {
    let response = ui.interact(inner, playlist_id(owner), egui::Sense::click());
    if response.clicked() { response.request_focus(); }
    response
}

/// Applying a second scroll target before the first one lands can overshoot
/// in landscape. Only IME corrections are immediate. Touch inertia is unchanged.
pub fn playlist_scroll(area: egui::ScrollArea, ctx: &egui::Context, list: &str) -> egui::ScrollArea {
    area.animated(!ctx.memory(|m| m.has_focus(playlist_id(list))))
}

fn playlist_marker() -> egui::Id {
    egui::Id::unique("playlist-ime-owner")
}

/// Keep the same Android input connection
/// while the scroll area catches up, but never carry it to a different page.
pub fn playlist_editing(ctx: &egui::Context) -> bool {
    let pass = ctx.cumulative_pass_nr();
    let marker = ctx.data(|d| d.get_temp::<(u64, egui::Id)>(playlist_marker()));
    marker.is_some_and(|(frame, id)| frame == pass && ctx.memory(|m| m.has_focus(id)))
}

pub fn reveal_playlist_filter(ui: &Ui, field: egui::Rect, edit: &egui::Response) {
    if !ui.memory(|m| m.has_focus(edit.id)) { return; }
    let clip = ui.clip_rect().intersect(ui.ctx().content_rect());
    let pass = ui.ctx().cumulative_pass_nr();
    let key = edit.id.with("visible-list");
    let resized = ui.data_mut(|d| {
        d.insert_temp(playlist_marker(), (pass, edit.id));
        let previous = d.get_temp::<egui::Rect>(key);
        d.insert_temp(key, clip);
        previous != Some(clip)
    });
    if !resized && !edit.gained_focus() && !edit.changed() && !edit.clicked() { return; }
    // Reserve some space below the box for the first match. Do not fight
    // deliberate scrolling while the user browses the results.
    let spare = (clip.height() - field.height()).max(0.);
    let gap = (spare / 3.).min(12.);
    let mut target = field;
    target.min.y -= gap;
    target.max.y += (spare - 2. * gap).min(84.);
    if target.bottom() > clip.bottom() || target.top() < clip.top() {
        ui.scroll_to_rect_animation(target, None, egui::style::ScrollAnimation::none());
        ui.ctx().request_repaint();
    }
}

/// Android selection positions count UTF-16 code units, egui counts scalar values.
pub fn query_cursor(text: &str, offset: usize) -> usize {
    let mut units = 0;
    text.chars().take_while(|c| { units += c.len_utf16(); units <= offset }).count()
}

pub fn paint_query(ui: &Ui, rect: egui::Rect, text: &str, hint: &str, range: Option<(usize, usize)>,
                   font: egui::FontId, color: egui::Color32, faint: egui::Color32) {
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let (label, ink) = if text.is_empty() { (hint, faint) } else { (text, color) };
    let galley = painter.layout_no_wrap(label.to_owned(), font, ink);
    let x = |offset| galley.pos_from_cursor(egui::text::CCursor::new(query_cursor(text, offset))).left();
    let (a, b) = range.unwrap_or((usize::MAX, usize::MAX));
    let (start, end) = (x(a), x(b));
    let offset = (end - rect.width() + 3.).max(0.);
    let origin = egui::pos2(rect.left() + 1. - offset, rect.center().y - galley.size().y * 0.5);
    let top = origin.y;
    let bottom = top + galley.size().y;
    let from = egui::pos2(origin.x + start, top);
    let to = egui::pos2(origin.x + end, bottom);
    if a == b {
        painter.line_segment([from, to], (1.4, color));
    } else {
        painter.rect_filled(egui::Rect::from_two_pos(from, to), 1., color.gamma_multiply(0.24));
    }
    painter.galley(origin, galley, ink);
}

pub fn copy_playlist_text(ctx: &egui::Context, query: &str, range: Option<egui::text::CCursorRange>) {
    let text = range.filter(|r| !r.is_empty()).map_or(query, |r| r.slice_str(query));
    if !text.is_empty() { ctx.copy_text(text.to_owned()); }
}
