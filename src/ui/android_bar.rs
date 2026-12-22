//! Touch navigation and the collapsed presentation of the existing player.
use egui::{Color32, Rect, Sense, Ui, Vec2, pos2, vec2};
use crate::theme::{self, icon};
use super::{Action, App, LibTab, Page, android_layout, shell, widgets};

impl App {
    pub(super) fn dock(&self, ctx: &egui::Context) -> Option<android_layout::Dock> {
        let mut size = ctx.content_rect().size();
        if self.np_open || !super::responsive::drawer(size.x, size.y) {
            return None;
        }
        let chrome = &self.look().chrome;
        if chrome.player_bar == crate::preset::PlayerBar::Floating {
            size.x = (size.x - 2.0 * chrome.bar_margin[0]).min(chrome.bar_max_px.unwrap_or(f32::MAX));
        }
        let loaded = self.current().is_some();
        let controls = self.stacked_player(ctx).map_or(chrome.bar_height, |p| p.height);
        Some(android_layout::Dock::fit(size, loaded, self.controls_open, controls))
    }
}

pub(super) fn navigation(app: &mut App, ui: &mut Ui, nav: Rect, labels: bool) {
    let expanded = app.controls_open;
    let items = [
        (icon::HOUSE, crate::tr!("settings-home"), app.page == Page::Home, Some(Page::Home)),
        (icon::COMPASS, crate::tr!("nav-explore"), matches!(app.page, Page::Explore | Page::NewReleases | Page::Mood(_)), Some(Page::Explore)),
        (icon::LIBRARY, crate::tr!("nav-library"), matches!(app.page, Page::Library(_)), Some(Page::Library(LibTab::Playlists))),
        (if expanded { icon::CHEVRON_DOWN } else { icon::CHEVRON_UP }, crate::tr!("player-more"), expanded, None),
    ];
    for (i, (glyph, label, selected, page)) in items.into_iter().enumerate() {
        let rect = android_layout::destination(nav, i);
        let resp = widgets::named(ui.interact(rect, ui.scope_id().with(("destination", i)), Sense::click()), label);
        let active = selected && (page.is_none() || (!app.settings_open && !expanded));
        let on = theme::anim_bool(ui.ctx(), resp.id.with("active"), active, 0.16);
        let fg = theme::lerp_color(theme::text_dim(), theme::text(), on);
        let center = rect.center() - vec2(0.0, if labels { 9.0 } else { 0.0 });
        let pill = Rect::from_center_size(center, vec2(56.0_f32.min(rect.width() - 6.0), 30.0));
        let press = if resp.is_pointer_button_down_on() { 0.12 } else { 0.0 };
        ui.painter().rect_filled(pill, 15.0, theme::glass(0.15 * on + press));
        widgets::focus_ring(ui, &resp, pill, 15.0);
        widgets::icon_at(ui, center, glyph, 21.0, fg);
        if labels {
            let font = if active { theme::semibold(12.0) } else { theme::regular(12.0) };
            let g = widgets::galley_based(ui, label, font, Color32::PLACEHOLDER, rect.width() - 4.0, widgets::ui_base());
            ui.painter().galley(rect.center() + vec2(0.0, 13.0) - g.size() / 2.0, g, fg);
        }
        if resp.clicked() {
            if let Some(page) = page {
                app.queue_open = false;
                app.actions.push(Action::Go(page));
            } else {
                app.actions.push(Action::ToggleControls);
            }
        }
    }
}

pub(super) fn mini(app: &mut App, ui: &mut Ui, now: f64, bottom: bool) {
    let Some(track) = app.current() else { return };
    let row = android_layout::mini_row(ui.max_rect(), bottom);
    let (previous, play, next) = android_layout::mini_buttons(row);
    let art = Rect::from_center_size(pos2(row.left() + 30.0, row.center().y), Vec2::splat(40.0));
    let radius = app.look().chrome.thumb_radius.unwrap_or(theme::thumb_radius() + 1.0);
    let px = (art.width() * ui.ctx().pixels_per_point()) as u32;
    super::cover_fade::show(ui, "bar", track, |ui, t| widgets::paint_song_cover_shown(ui, art, t, radius, px));
    let x = art.right() + 10.0;
    let width = (previous.unwrap_or(play).left() - x - 6.0).max(1.0);
    let cy = row.center().y;
    let artist = track.artist_line();
    let y = cy - if artist.is_empty() { 9.0 } else { 18.0 };
    widgets::text_at_elided(ui, pos2(x, y), &track.title, theme::semibold(14.0), theme::text(), width);
    widgets::text_at_elided(ui, pos2(x, cy + 1.0), &artist, theme::regular(12.0), theme::text_dim(), width);
    let skip = |rect: Rect, glyph, label: &str| {
        let resp = widgets::named(ui.interact(rect, ui.scope_id().with(glyph), Sense::click()), label);
        if resp.is_pointer_button_down_on() {
            ui.painter().circle_filled(rect.center(), 20.0, theme::glass(0.15));
        }
        widgets::icon_at(ui, rect.center(), glyph, 22.0, theme::text());
        resp.clicked()
    };
    if previous.is_some_and(|r| skip(r, icon::SKIP_BACK, crate::tr!("ui-previous"))) {
        app.prev();
    }
    if skip(next, icon::SKIP_FORWARD, crate::tr!("ui-next")) {
        app.next();
    }
    shell::play_button(app, ui, now, play, 0.84);
}
