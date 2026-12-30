//! Playback of playlists saved in Library → Downloads.
use super::offline_store::Playlist;
pub(super) use super::offline_store::Snapshots;
use crossbeam_channel::{Receiver, TryRecvError};
use egui::{Rect, Response, Sense, Ui, Vec2, pos2, vec2};

use crate::model::Track;
use crate::theme::{self, icon};

use super::pages::Rows;
use super::widgets::{self, chip, pill};
use super::{Action, App, LibTab, Page};

pub(super) struct PendingPlay {
    generation: u64,
    allow_song: bool,
    clean: bool,
    guest: bool,
    ready: Receiver<crate::downloads::CheckedPlaylist>,
}

impl App {
    #[cfg(target_os = "android")]
    pub(super) fn update_local_cards(&mut self) {
        let revision = (crate::downloads::looks(), crate::downloads::saves());
        if self.local_revision == Some(revision) { return; }
        self.local_revision = Some(revision);
        let previous = self.library.as_ref().map(|lib| lib.playlists.as_slice())
            .or(self.sidebar_cache.as_deref()).unwrap_or_default();
        self.local_cards = self.offline_playlist_scope.as_ref()
            .filter(|scope| self.backend.playlist_cache_scope().as_ref() == Some(*scope))
            .map(|scope| self.offline_playlists.cards(scope, previous, crate::downloads::all_listed))
            .unwrap_or_default();
    }

    pub(super) fn show_local_playlists(&mut self) -> bool {
        #[cfg(target_os = "android")]
        if crate::android::network::disconnected() || self.library.as_ref().is_none_or(|l| l.playlists_failed) {
            self.update_local_cards();
            return !self.local_cards.is_empty();
        }
        false
    }

    pub(super) fn switch_offline_playlists(&mut self) {
        self.offline_playlist = None;
        self.offline_play_pending = None;
        let scope = self.backend.playlist_cache_scope();
        let login = scope.as_ref().map_or("", |(login, _)| login.as_str());
        if self.offline_playlists.login != login {
            self.offline_playlists = Snapshots { login: login.to_owned(), ..Snapshots::default() };
            self.offline_playlists.store(self.backend.data_dir());
            #[cfg(target_os = "android")]
            { self.local_revision = None; }
        }
        self.offline_playlist_scope = scope;
        #[cfg(target_os = "android")]
        {
            self.local_cards.clear();
            self.local_revision = None;
        }
    }

    /// Saves list `id` as it's loaded. Its owner is the people its header names, or else
    /// its header's line.
    pub(super) fn remember_offline_playlist(&mut self, id: &str) {
        let Some(scope) = self.offline_playlist_scope.as_ref().filter(|scope| Some(*scope) == self.backend.playlist_cache_scope().as_ref()) else { return };
        let Some(c) = self.lists.get(id).map(|o| &o.c) else { return };
        let names: Vec<&str> = c.artists.iter().map(|a| a.name.as_str()).collect();
        let author = if names.is_empty() { c.subtitle.clone() } else { names.join(", ") };
        if let Some(saved) = self.offline_playlists.for_scope(scope).and_then(|lists| lists.get(id))
            && saved.title == c.title && saved.author == author && saved.thumbs == c.thumbs && saved.tracks == c.tracks {
            return;
        }
        let playlist = Playlist { title: c.title.clone(), author, thumbs: c.thumbs.clone(), tracks: c.tracks.clone() };
        if self.offline_playlists.remember(scope, id, playlist) {
            self.offline_playlists.store(self.backend.data_dir());
            #[cfg(target_os = "android")]
            { self.local_revision = None; }
        }
    }

    /// The batch can start from a card without opening its page. Keep the
    /// ordered rows before deduplication, including repeated occurrences.
    pub(super) fn remember_batch(&mut self, id: String, title: String, tracks: Vec<Track>) {
        let Some(scope) = self.offline_playlist_scope.as_ref().filter(|s| Some(*s) == self.backend.playlist_cache_scope().as_ref()) else { return };
        let header = self.lists.get(&id).map(|o| &o.c);
        let playlist = Playlist {
            title,
            author: header.map(|c| c.subtitle.clone()).unwrap_or_default(),
            thumbs: header.map(|c| c.thumbs.clone()).unwrap_or_default(),
            tracks,
        };
        if self.offline_playlists.remember(scope, &id, playlist) {
            self.offline_playlists.store(self.backend.data_dir());
            #[cfg(target_os = "android")]
            { self.local_revision = None; }
        }
    }

    /// A full set of individual downloads also makes a playlist portable.
    /// Never replace a good copy with a failed page or a search selection.
    pub(super) fn remember_completed_downloads(&mut self) {
        let ids = self.lists.downloaded_playlists();
        for id in ids { self.remember_offline_playlist(&id); }
    }

    pub(super) fn forget_offline_playlist(&mut self, id: &str) {
        if let Some(scope) = &self.offline_playlist_scope
            && let Some(playlists) = self.offline_playlists.channels.get_mut(&scope.1)
            && playlists.remove(id).is_some()
        {
            if playlists.is_empty() {
                self.offline_playlists.channels.remove(&scope.1);
            }
            if self.offline_playlist.as_deref() == Some(id) {
                self.offline_playlist = None;
                self.offline_play_pending = None;
            }
            self.offline_playlists.store(self.backend.data_dir());
            #[cfg(target_os = "android")]
            { self.local_revision = None; }
        }
    }

    pub(super) fn poll_offline_play(&mut self) {
        let Some(pending) = &self.offline_play_pending else { return };
        if self.page != Page::Library(LibTab::Downloads)
            || self.offline_playlist_scope != self.backend.playlist_cache_scope()
            || pending.generation != self.generation
            || pending.allow_song != (cfg!(target_os = "android") || self.allows_song_versions())
            || pending.clean != self.hide_explicit
            || pending.guest != self.jam.guest()
        {
            self.offline_play_pending = None;
            return;
        }
        let checked = match pending.ready.try_recv() {
            Ok(checked) => checked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Default::default(),
        };
        self.offline_play_pending = None;
        if !checked.missing.is_empty() && let Some(downloads) = &mut self.downloads {
            downloads.retain(|t| !checked.missing.contains(&t.id) || crate::downloads::can_play(t, false, false));
        }
        if let Some((queue, start)) = checked.queue {
            self.apply(Action::PlayOffline(queue, start));
        } else {
            self.toast(crate::tr!("nav-offline-track-missing"));
        }
    }
}

/// A kept playlist's row: its cover, title and owner.
fn playlist_row(ui: &mut Ui, playlist: &Playlist, width: f32, selected: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 56.0), Sense::click());
    let resp = widgets::named(resp, &playlist.title).on_hover_cursor(egui::CursorIcon::PointingHand);
    let h = theme::anim_bool(ui.ctx(), resp.id.with("h"), resp.hovered(), 0.15);
    let fill = if selected { 0.12 } else { 0.05 + 0.05 * h };
    ui.painter().rect_filled(r, theme::thumb_radius().min(8.0) + 2.0, theme::glass(fill));
    widgets::focus_ring(ui, &resp, r, theme::thumb_radius().min(8.0) + 2.0);
    let art = Rect::from_center_size(pos2(r.left() + 28.0, r.center().y), Vec2::splat(40.0));
    widgets::paint_cover(ui, art, &playlist.thumbs, theme::thumb_radius().min(6.0), 1.0);
    let x = art.right() + 12.0;
    let w = (r.right() - x - 12.0).max(0.0);
    if playlist.author.is_empty() {
        widgets::text_at(ui, pos2(x, r.center().y - 9.0), &playlist.title, theme::semibold(14.0), theme::text(), w);
    } else {
        widgets::text_at(ui, pos2(x, r.center().y - 19.0), &playlist.title, theme::semibold(14.0), theme::text(), w);
        widgets::text_at(ui, pos2(x, r.center().y + 2.0), &playlist.author, theme::regular(13.0), theme::text_dim(), w);
    }
    resp
}

/// Returns true when a kept playlist is open in the Downloads tab.
pub(super) fn draw(app: &mut App, ui: &mut Ui, rows: &Rows) -> bool {
    let Some(scope) = app.backend.playlist_cache_scope() else { return false };
    let Some(playlists) = app.offline_playlists.for_scope(&scope) else { return false };
    let mut selected = app.offline_playlist.clone();
    ui.label(crate::tr!("nav-kept-playlists"));
    if chip(ui, crate::tr!("nav-all-downloads"), selected.is_none()).clicked() {
        selected = None;
    }
    ui.add_space(8.0);
    // As many columns of rows as fit, each at most 320 wide.
    let gap = ui.spacing().item_spacing.x;
    let room = ui.available_width();
    let columns = ((room + gap) / (240.0 + gap)).floor().max(1.0);
    // In whole points, so rounding never takes a row past the edge or onto the next line.
    let width = ((room + gap) / columns - gap).min(320.0).floor().max(0.0);
    ui.horizontal_wrapped(|ui| {
        for (id, playlist) in playlists {
            ui.push_id(id, |ui| {
                if playlist_row(ui, playlist, width, selected.as_ref() == Some(id)).clicked() {
                    selected = Some(id.clone());
                }
            });
        }
    });
    ui.add_space(12.0);
    if app.offline_playlist != selected {
        #[cfg(target_os = "android")]
        if crate::android::network::repair_allowed()
            && let Some(playlist) = selected.as_ref().and_then(|id| playlists.get(id)) {
            app.backend.repair_download_lyrics(playlist.tracks.iter().map(|t| t.id.clone()).collect());
        }
        app.offline_playlist = selected;
        app.offline_play_pending = None;
        app.selection.clear();
    }
    let Some(playlist) = app.offline_playlist.as_ref()
        .and_then(|id| app.offline_playlists.for_scope(&scope)?.get(id)) else { return false };
    let tracks: Vec<&Track> = playlist.tracks.iter().filter(|t| rows.shows(t)).collect();
    let allow_song = cfg!(target_os = "android") || app.allows_song_versions();
    let clean = app.hide_explicit;
    let is_available = |t: &Track| crate::downloads::can_play(t, allow_song, clean);
    let checking = app.offline_play_pending.is_some();
    let can_play = !checking && tracks.iter().any(|t| is_available(t));
    let play_label = if checking { crate::tr!("ui-loading") } else { crate::tr!("ui-play") };
    let play_all = ui.add_enabled_ui(can_play, |ui| pill(ui, play_label, Some(icon::PLAY), true).clicked()).inner;
    let mut picked = None;
    ui.add_space(12.0);
    if tracks.is_empty() {
        ui.label(crate::tr!("nav-empty"));
    }
    let dur_w = widgets::list_dur_w(tracks.iter().copied());
    widgets::visible_rows(ui, tracks.len(), |ui, i| {
        let track = tracks[i];
        let available = is_available(track);
        let mut opts = rows.opts(&app.liked, track, Some(i + 1), false);
        opts.dur_w = dur_w;
        if !available {
            opts.added = Some(crate::tr!("nav-offline-track-missing").to_owned());
        }
        let resp = ui.add_enabled_ui(available, |ui| widgets::track_row(ui, track, &opts, &mut app.actions)).inner;
        if widgets::row_activated(ui, &resp, false) {
            picked = Some(i);
        }
    });
    // The song playing, clicked in the list the queue plays from: it pauses or resumes.
    let toggles = picked.is_some_and(|i| app.playing_song().is(&tracks[i].id)) && app.resume_at.is_none() && !app.click_replays();
    if toggles {
        app.actions.push(Action::TogglePlay);
    } else if play_all || picked.is_some() {
        let tracks = tracks.into_iter().cloned().collect();
        app.drop_pending_play();
        let ready = app.backend.check_offline_playlist(tracks, picked, allow_song, clean);
        app.offline_play_pending = Some(PendingPlay { generation: app.generation, allow_song, clean, guest: app.jam.guest(), ready });
    }
    true
}
