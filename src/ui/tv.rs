//! Remote input for the existing Aeri widgets. Use the hit rectangles from
//! the last completed layout, including transforms and scroll clipping.
use egui::{Color32, Context, Event, Id, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use std::time::Duration;

#[cfg(target_os = "android")]
pub fn enabled() -> bool {
    crate::android::TV.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(not(target_os = "android"))]
fn enabled() -> bool { true } // Host-side tests only.

/// Prefer readable type at viewing distance, not more columns just because
/// the panel has more pixels. Android may report a 1080p surface on a 4K TV.
pub fn display(raw: &mut RawInput, zoom: f32) -> f32 {
    let native = raw.viewports.entry(raw.viewport_id).or_default().native_pixels_per_point
        .filter(|value| value.is_finite() && *value > 0.).unwrap_or(1.);
    let zoom = if zoom.is_finite() && zoom > 0. { zoom } else { 1. };
    let Some(screen) = raw.screen_rect else { return native * zoom };
    if !screen.is_finite() || !screen.is_positive() {
        raw.screen_rect = None;
        return native * zoom;
    }
    let px = screen.size() * (native * zoom);
    let height = if px.y >= 1800.0 { 704. } else if px.y >= 1000. { 672. } else { 640. };
    let density = (px.y / height).max(0.75);
    let ratio = native / density;
    raw.viewports.get_mut(&raw.viewport_id).unwrap().native_pixels_per_point = Some(density);
    raw.screen_rect = Some(Rect::from_min_size(screen.min, screen.size() * ratio));
    // Physical mice and air remotes still use winit's original coordinates.
    for event in &mut raw.events {
        match event {
            Event::PointerMoved(p) | Event::PointerButton { pos: p, .. } | Event::Touch { pos: p, .. } => *p = *p * ratio,
            _ => {}
        }
    }
    density * zoom
}

pub fn safe_area(raw: &mut RawInput) {
    if let Some(rect) = raw.screen_rect {
        let margin = raw.safe_area_insets.get_or_insert_default();
        // An IME left over from the launcher can cover the entire window
        // during focus transfer. Never pass an empty content area to egui.
        let guard = rect.size() * 0.045;
        if margin.0.top + margin.0.bottom + 2. * guard.y >= rect.height() {
            margin.0.top = 0.;
            margin.0.bottom = 0.;
        }
        if margin.0.left + margin.0.right + 2. * guard.x >= rect.width() {
            margin.0.left = 0.;
            margin.0.right = 0.;
        }
        margin.0.left = margin.0.left.max(guard.x);
        margin.0.right = margin.0.right.max(guard.x);
        margin.0.top = margin.0.top.max(guard.y);
        margin.0.bottom = margin.0.bottom.max(guard.y);
    }
}

#[derive(Clone, Copy)]
struct Pane {
    rect: Rect,
    axis: usize,
    offset: f32,
    end: f32,
}

fn panes_id() -> Id { Id::unique("tv-scroll-regions") }

/// Retain only the rectangles and extents. No track data or textures.
pub fn pane<T>(ui: &egui::Ui, out: &egui::scroll_area::ScrollAreaOutput<T>, horizontal: bool) {
    if !enabled() { return; }
    let axis = usize::from(!horizontal);
    let mut rect = out.inner_rect;
    if horizontal { rect.max.y = rect.max.y.min(rect.top() + out.content_size.y); }
    let end = out.content_size[axis] - rect.size()[axis];
    if end <= 0.5 { return; }
    let pane = Pane {
        rect: rect.intersect(ui.clip_rect()), axis, end,
        offset: out.state.clamped_offset()[axis],
    };
    ui.data_mut(|d| d.get_temp_mut_or_default::<Vec<Pane>>(panes_id()).push(pane));
}

fn direction(key: Key) -> Option<(usize, f32)> {
    match key {
        Key::ArrowLeft => Some((0, -1.)),
        Key::ArrowRight => Some((0, 1.)),
        Key::ArrowUp => Some((1, -1.)),
        Key::ArrowDown => Some((1, 1.)),
        _ => None,
    }
}

/// Use the start of a wide row, leaving the artist, album and overflow
/// actions inside the row reachable with Right.
fn hit(rect: Rect) -> Pos2 {
    if rect.width() > 240. && rect.height() >= 32. && rect.width() > 4. * rect.height() {
        egui::pos2(rect.left() + 36., rect.center().y)
    } else { rect.center() }
}

fn next(rects: &[Rect], from: Rect, axis: usize, sign: f32) -> Option<Rect> {
    let cross = 1 - axis;
    let origin = hit(from);
    rects.iter().copied().filter_map(|r| {
        let delta = hit(r) - origin;
        let along = delta[axis] * sign;
        if along < 5.0 { return None; }
        let across = delta[cross].abs();
        let gap = (r.min[cross] - from.max[cross]).max(from.min[cross] - r.max[cross]).max(0.);
        // Don't jump to a distant column for a tiny offset within a row.
        if across > along * 2.5 + 35. && gap > 2. { return None; }
        Some((along + across * 1.6 + gap * 2.0, r))
    }).min_by(|a,b| a.0.total_cmp(&b.0)).map(|(_, r)| r)
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

#[derive(Default)]
pub struct Remote {
    focus: Option<Rect>,
    held: Option<Pos2>,
    view: Option<Id>,
    previous: Vec<(Id, Rect)>,
    refresh: u8,
    last_step: Option<(Key, f64)>,
    back_down: bool,
    mouse: bool,
}

impl Remote {
    fn targets(ctx: &Context, screen: Rect, panes: &[Pane], overlay: Option<Rect>, sheet: bool) -> Vec<Rect> {
        let clip = overlay.unwrap_or(screen).intersect(screen);
        let mut rects = ctx.interactive_rects_last_pass();
        // The settings backdrop is drawn after the page, before the sheet.
        // Keep the rows of the sheet, never the page controls underneath.
        if sheet && let Some(i) = rects.iter().rposition(|r| r.area() > screen.area() * 0.6) {
            rects.drain(..=i);
        }
        rects.retain(|r| {
            r.width() >= 8. && r.height() >= 6. && clip.contains(hit(*r))
                && r.area() < screen.area() * 0.34
                && !(r.width() > 0.55 * screen.width() && r.height() > 100.)
                && !panes.iter().any(|p| (p.rect.size() - r.size()).length_sq() < 16. && p.rect.center().distance_sq(r.center()) < 16.)
        });
        rects
    }

    fn follow(&mut self, rects: &[Rect], screen: Rect) {
        let at = self.focus.map(hit).unwrap_or(screen.min);
        self.focus = rects.iter().copied().min_by(|a,b| {
            let score = |r: Rect| hit(r).distance_sq(at) + self.focus.map_or(0., |f| (r.size() - f.size()).length_sq() * 0.15);
            score(*a).total_cmp(&score(*b))
        });
    }

    fn step(&mut self, rects: &[Rect], panes: &[Pane], axis: usize, sign: f32, events: &mut Vec<Event>) {
        let Some(from) = self.focus else { return };
        let to = next(rects, from, axis, sign);
        let origin = hit(from);
        // Nested shelves scroll independently of the surrounding page.
        if let Some(p) = panes.iter().filter(|p| p.axis == axis && p.rect.contains(origin)
            && if sign > 0. { p.offset < p.end - 1. } else { p.offset > 1. }).min_by(|a,b| a.rect.area().total_cmp(&b.rect.area()))
            && to.is_none_or(|r| !p.rect.contains(hit(r)) || r.size()[axis] < 12.)
        {
            let mut delta = Vec2::ZERO;
            delta[axis] = -sign * (p.rect.size()[axis] * 0.45).clamp(48., 300.);
            events.push(Event::PointerMoved(origin));
            events.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point, delta, modifiers: Modifiers::NONE,
                phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Trackpad,
            });
            self.refresh = 3;
            return;
        }
        if let Some(r) = to {
            self.focus = Some(r);
            events.push(Event::PointerMoved(hit(r)));
        }
    }

    pub fn input(&mut self, ctx: &Context, raw: &mut RawInput, page: Id, editing: bool, sheet: bool) {
        let panes = ctx.data_mut(|d| d.remove_temp::<Vec<Pane>>(panes_id())).unwrap_or_default();
        let Some(screen) = raw.screen_rect.map(|s| s - raw.safe_area_insets.unwrap_or_default()) else { return };
        if !screen.is_finite() || !screen.is_positive() || !raw.focused || editing {
            self.last_step = None;
            self.back_down = false;
            if let Some(pos) = self.held.take() {
                raw.events.push(button(pos, false));
                raw.events.push(Event::PointerGone);
            }
            self.refresh = 2;
            return;
        }
        let popup = egui::Popup::is_any_open(ctx);
        let layer = ctx.memory(|m| m.top_modal_layer().or_else(|| {
            if popup { m.areas().top_layer_id(egui::Order::Foreground) } else { None }
        }));
        let overlay = layer.and_then(|l| ctx.memory(|m| m.area_rect(l.id)));
        // A popup or a sheet can share the same coordinates with the page.
        let mut panes = panes;
        if let Some(rect) = overlay {
            panes.retain(|p| rect.expand(2.).contains_rect(p.rect));
        }
        let view = page.with(layer);
        if self.view != Some(view) {
            if let (Some(old), Some(rect)) = (self.view, self.focus) {
                self.previous.retain(|(id, _)| *id != old);
                if self.previous.len() >= 12 { self.previous.remove(0); }
                self.previous.push((old, rect));
            }
            self.focus = self.previous.iter().rev().find(|(id, _)| *id == view).map(|(_, r)| *r);
            self.view = Some(view);
            self.refresh = 3;
        }
        // No rescan during ordinary playback frames or redraw timer of our own.
        if raw.events.is_empty() && self.refresh == 0 { return; }
        let rects = Self::targets(ctx, screen, &panes, overlay, sheet);
        if self.held.is_none() { self.follow(&rects, screen); }
        if self.refresh > 0 {
            self.refresh -= 1;
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        let time = raw.time.unwrap_or_default();
        let mut events = Vec::with_capacity(raw.events.len() + 2);
        for event in raw.events.drain(..) {
            if let Event::Key { key, pressed, repeat, .. } = event {
                if let Some((axis, sign)) = direction(key) {
                    // egui-winit fills in repeat only *after* raw_input_hook.
                    // Track down/up here so rapid individual taps still work.
                    if !pressed {
                        if self.last_step.is_some_and(|(k, _)| k == key) { self.last_step = None; }
                    } else if !self.last_step.is_some_and(|(k, at)| k == key && time - at < 0.095) {
                        self.last_step = Some((key, time));
                        self.mouse = false;
                        if let Some(p) = &mut self.held {
                            // Hold OK and move for sliders, seek bars and dragging.
                            p[axis] = (p[axis] + sign * 12.).clamp(screen.min[axis], screen.max[axis]);
                            events.push(Event::PointerMoved(*p));
                        } else {
                            self.step(&rects, &panes, axis, sign, &mut events);
                        }
                    }
                    continue;
                }
                if key == Key::Enter || key == Key::Space {
                    self.mouse = false;
                    if pressed && !repeat && self.held.is_none() && let Some(r) = self.focus {
                        let p = hit(r);
                        events.push(Event::PointerMoved(p));
                        events.push(button(p, true));
                        self.held = Some(p);
                    } else if !pressed && let Some(pos) = self.held.take() {
                        events.push(button(pos, false));
                        self.refresh = 3;
                    }
                    continue;
                }
                if key == Key::Escape && !pressed { self.back_down = false; }
                if key == Key::Escape && pressed {
                    if repeat || self.back_down { continue; }
                    self.back_down = true;
                    if self.held.take().is_some() {
                        events.push(button(screen.min - Vec2::splat(100.), false));
                        events.push(Event::PointerGone);
                    }
                    self.refresh = 3;
                }
            }
            if matches!(event, Event::PointerMoved(_) | Event::PointerButton { .. } | Event::Touch { .. }) {
                self.mouse = true;
            }
            events.push(event);
        }
        raw.events = events;
    }

    pub fn paint(&self, ctx: &Context, accent: Color32) {
        if self.mouse || ctx.text_edit_focused() { return; }
        let Some(focus) = self.focus else { return };
        let ring = focus.expand(3.).intersect(ctx.content_rect().shrink(2.));
        if !ring.is_positive() { return; }
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Debug, Id::unique("tv-focus")));
        painter.rect_stroke(ring, 7., (5., Color32::BLACK), egui::StrokeKind::Middle);
        painter.rect_stroke(ring, 7., (2.5, Color32::WHITE), egui::StrokeKind::Middle);
        if let Some(at) = self.held { painter.circle_filled(at, 5., accent); }
    }
}
