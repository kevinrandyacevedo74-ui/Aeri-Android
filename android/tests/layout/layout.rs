#[path = "../../../src/ui/tv.rs"]
mod tv;
#[path = "../../../src/ui/android_layout.rs"]
mod android_layout;
#[path = "../../../src/android/playlist.rs"]
mod playlist;
#[path = "../../../src/ui/responsive.rs"]
mod responsive;

use egui::{Context, RawInput, Rect, Pos2, Sense, vec2, SafeAreaInsets};

fn input(w: f32, h: f32, scale: f32, margins: [f32;4]) -> RawInput {
    let [left, top, right, bottom] = margins.map(|v| v / scale);
    let mut insets = SafeAreaInsets::default();
    insets.0.left = left;
    insets.0.top = top;
    insets.0.right = right;
    insets.0.bottom = bottom;
    let mut raw = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h) / scale)),
        safe_area_insets: Some(insets), ..Default::default()
    };
    raw.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().native_pixels_per_point = Some(scale);
    raw
}

#[test]
fn root_panels_stay_clear_on_rotation_and_when_switching_navigation() {
    let ctx = Context::default();
    for (w,h,scale,edges) in [
        (720.,1600.,1.83,[14.,78.,14.,48.]),
        (720.,1600.,1.83,[0.,78.,0.,100.]),
        (1600.,720.,1.83,[90.,48.,0.,44.]),
        (1600.,720.,1.83,[110.,48.,70.,0.]),
        (1080.,2340.,3.,[24.,126.,24.,80.]),
        (2560.,1600.,2.,[0.,72.,0.,110.]),
        (1600.,2560.,2.,[0.,72.,0.,110.]),
    ] {
        for loaded in [false, true] {
            let mut output = ctx.run_ui(input(w,h,scale,edges), |root| {
                // The root exposes the entire viewport. A direct bottom panel used
                // to overlap the gesture strip even with correct RawInput insets.
                assert!(root.max_rect().top() < root.ctx().content_rect().top());
                let mut ui = android_layout::content(root);
                let safe = ctx.content_rect();
                assert_eq!(ui.max_rect(), safe);
                let controls = responsive::Player::fit(safe.width(), safe.height(), false, loaded).map_or(80., |bar| bar.height);
                let height = if responsive::drawer(safe.width(), safe.height()) {
                    android_layout::Dock::fit(safe.size(), loaded, false, controls).height
                } else { controls };
                let player = egui::Panel::bottom("player").resizable(false).exact_size(height).show_separator_line(false)
                    .frame(egui::Frame::NONE).show(&mut ui, |ui| ui.max_rect()).inner;
                let search = egui::CentralPanel::default().frame(egui::Frame::NONE)
                    .show(&mut ui, |ui| ui.allocate_exact_size(vec2(ui.available_width(),48.),Sense::click()).0).inner;
                assert!(search.top()*scale >= edges[1] - 1.0);
                assert!(player.bottom()*scale <= h - edges[3] + 1.0);
                assert!(search.bottom() < player.top());
                assert!((player.height()-height).abs() < 1.0,"actual {player:?}, expected {height}, safe {safe:?}");
                assert!(player.left()*scale >= edges[0] - 1.0 && player.right()*scale <= w - edges[2] + 1.0);
            });
            output.textures_delta.clear();
        }
    }
}

#[test]
fn spanish_filters_use_one_line_and_keep_a_second_card() {
    let ctx = Context::default();
    let mut output = ctx.run_ui(input(720.,1600.,1.83,[14.,78.,14.,48.]), |root| {
        let mut ui = android_layout::content(root);
        ui.set_max_width(ui.available_width()-24.);
        let before = ui.available_width();
        let top = ui.cursor().top();
        let mut row = vec![];
        android_layout::filters(&mut ui, |ui| {
            for name in ["Relajación", "Dormir", "Tristeza", "Romance", "Energía", "Buen rollo", "Fiesta", "Entrenamiento", "En el camino", "Concentración"] {
                row.push(ui.add_sized([96.0,38.0], egui::Button::new(name)).rect);
            }
        });
        assert!(row.iter().all(|r| (r.top() - row[0].top()).abs()<1.));
        assert!(row.last().unwrap().right() > ui.clip_rect().right());
        assert!(ui.cursor().top()-top < 50.);
        assert!((before-ui.available_width()).abs()<1.);
        let (side, gap) = responsive::cards(ui.available_width());
        let right = ui.max_rect().right();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let a = ui.allocate_exact_size(vec2(side,side+58.),Sense::click()).0;
            let b = ui.allocate_exact_size(vec2(side,side+58.),Sense::click()).0;
            assert_eq!(a.top(),b.top());
            assert!((right-b.right()).abs()<2.);
            assert!(a.right()<b.left());
        });
    });
    output.textures_delta.clear();
}

#[test]
fn keyboard_releases_player_space_only_when_necessary() {
    let ctx = Context::default();
    for (w,h,ime,short) in [(720.,1600.,650.,false),(1600.,720.,386.,true),(1600.,720.,36.,false),(720.,1600.,36.,false)] {
        let mut output = ctx.run_ui(input(w,h,2.,[84.,48.,0.,ime]), |ui| {
            assert_eq!(android_layout::typing_in_short_window(ui.ctx()), short);
        });
        output.textures_delta.clear();
    }
}

#[test]
fn swiping_the_filters_does_not_select_a_mood_or_move_the_page() {
    swipe_filters(false);
}

#[test]
fn vertical_swipe_over_a_shelf_keeps_scrolling_after_release() {
    swipe_filters(true);
}

fn swipe_filters(vertical: bool) {
    use egui::{Event, TouchPhase, TouchDeviceId, TouchId, PointerButton, Modifiers, pos2};
    let ctx = Context::default();
    let coasting = std::cell::Cell::new(false);
    let mut t = 0.;
    let mut frame = |events| {
        let mut raw = input(720.,1600.,1.83,[14.,78.,14.,48.]);
        raw.events = events;
        raw.time = Some(t);
        t += 1./60.;
        let mut first = Rect::NOTHING;
        let mut output = ctx.run_ui(raw, |root| {
            let mut ui = android_layout::content(root);
            let salt = "vertical-page";
            android_layout::page_scroll(&ui, ui.make_persistent_id(egui::IdSalt::new(salt)));
            let out = egui::ScrollArea::vertical().id_salt(salt).show(&mut ui, |ui| {
                ui.add_space(180.);
                android_layout::filters(ui, |ui| {
                    for i in 0..10 {
                        let (r, tap) = ui.allocate_exact_size(vec2(94.,38.), Sense::click());
                        if i == 0 { first = r; }
                        assert!(!tap.clicked());
                    }
                });
                ui.add_space(1600.);
            });
            coasting.set(android_layout::coasting(&out.state));
        });
        output.textures_delta.clear();
        first
    };
    let touch = |phase, pos| Event::Touch { device_id: TouchDeviceId(1), id: TouchId(1), phase, pos, force: None };
    let press = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    let outside = pos2(330.,550.);
    frame(vec![touch(TouchPhase::Start,outside),touch(TouchPhase::End,outside)]);
    frame(vec![]);
    let first = frame(vec![]);
    let from = pos2(300.,first.center().y);
    frame(vec![touch(TouchPhase::Start,from), Event::PointerMoved(from), press(from,true)]);
    let mut end = from;
    for _ in 0..12 {
        end -= if vertical { vec2(0.,7.) } else { vec2(16.,0.) };
        frame(vec![touch(TouchPhase::Move,end),Event::PointerMoved(end)]);
    }
    let moved = frame(vec![press(end,false),touch(TouchPhase::End,end)]);
    if vertical {
        assert!((first.left()-moved.left()).abs()<1.);
        assert!(first.top()-moved.top()>32., "before {first:?}, after {moved:?}");
        frame(vec![]);
        assert!(frame(vec![]).top() < moved.top()-2.);
        assert!(coasting.get());
        return;
    }
    assert!(first.left()-moved.left()>100., "before {first:?}, after {moved:?}");
    assert!((first.top()-moved.top()).abs()<1.);
}

#[path = "../../../src/ui/android_schedule.rs"]
mod schedule;
#[path = "../../../vendor/winit/src/platform/android_task.rs"]
mod android_task;

#[test]
fn looper_can_drain_repeated_wakes_without_frames_or_duplicate_delivery() {
    use std::{cell::RefCell, rc::Rc, sync::mpsc, time::Duration};
    let (tx, rx) = mpsc::channel();
    let consumed = Rc::new(RefCell::new(Vec::new()));
    let log = consumed.clone();
    assert_eq!(android_task::before_poll(true), None);
    android_task::set_poll_task(Some(Box::new(move |paused| {
        for event in rx.try_iter() {
            log.borrow_mut().push((paused, event));
        }
        schedule::wait(None, true, false)
    })));
    for event in ["next", "seek", "previous", "finished", "prepared", "finished"] {
        tx.send(event).unwrap();
        assert_eq!(android_task::before_poll(true), Some(Some(Duration::from_secs(5))));
    }
    android_task::before_poll(false);
    assert_eq!(&*consumed.borrow(), &[(true,"next"), (true,"seek"), (true,"previous"),
        (true,"finished"), (true,"prepared"), (true,"finished")]);
    android_task::set_poll_task(None);
    assert_eq!(android_task::before_poll(true), None);
}

#[test]
fn no_background_spin_and_deadlines_are_preserved() {
    use std::time::Duration;
    assert_eq!(schedule::wait(None, false, true), None);
    assert_eq!(schedule::wait(None, true, true), Some(Duration::from_millis(100)));
    let sleep = Some(Duration::from_millis(20));
    assert_eq!(schedule::wait(sleep, true, true), sleep);
    assert_eq!(schedule::wait(Some(Duration::ZERO), true, false), Some(Duration::from_millis(1)));
}

#[test]
fn long_home_preserves_scroll_extent_and_skips_distant_shelves() {
    let ctx = Context::default();
    let frame = |width, scroll, revision| {
        let mut measured = Vec::new();
        let mut extent = 0.;
        let mut out = ctx.run_ui(input(width,1600.,2.,[0.,80.,0.,60.]), |root| {
            let mut ui = android_layout::content(root);
            let page = egui::ScrollArea::vertical().vertical_scroll_offset(scroll).show(&mut ui, |ui| {
                ui.set_max_width(width / 2. - 32.);
                for slot in 0..80 {
                    let key = egui::Id::unique((slot, if slot == 70 { revision } else { 0 }));
                    android_layout::home_shelf(ui, slot, key, |ui| {
                        measured.push(slot);
                        let (side, _) = responsive::cards(ui.available_width());
                        ui.allocate_exact_size(vec2(side, side + 104. + (slot%3) as f32), Sense::click());
                    });
                }
            });
            extent = page.content_size.y;
        });
        out.textures_delta.clear();
        (measured,extent)
    };
    let (first, total) = frame(720., 0., 0);
    let (middle, after) = frame(720., total / 2., 0);
    assert_eq!(first.len(), 80);
    assert_eq!(total, after);
    assert!(middle.contains(&40) && middle.len() <= 6, "{middle:?}");
    let (updated, _) = frame(720., 0., 1);
    assert!(updated.contains(&70) && updated.contains(&0) && updated.len() <= 6);
    let (rotated, _) = frame(1600., 0., 1);
    assert_eq!(rotated.len(), 80);
    println!("Home simulation: {} initial shelves, {} laid out mid-scroll, same height {} pt", first.len(), middle.len(), total);
}

#[test]
fn navigation_and_song_share_only_the_space_they_need() {
    use android_layout::{Dock, destination, mini_buttons, mini_row};
    for width in 232..=1024 {
        for height in [300., 479., 480., 720., 1100.] {
            let size = vec2(width as f32, height);
            if !responsive::drawer(size.x, size.y) { continue; }
            for loaded in [true, false] {
                for expanded in [true, false] {
                    let controls = responsive::Player::fit(size.x, size.y, true, loaded).map_or(80., |p| p.height);
                    let dock = Dock::fit(size, loaded, expanded, controls);
                    let screen = Rect::from_min_size(egui::pos2(13., 48.), size);
                    let panel = screen.with_min_y(screen.bottom() - dock.height);
                    let (body, nav) = dock.split(panel);
                    assert!(panel.contains_rect(nav) && panel.contains_rect(body));
                    assert!(body.intersect(nav).area() <= 0.);
                    assert_eq!(dock.labels(), height >= 480.);
                    assert_eq!(dock.mini, loaded && !expanded);
                    if expanded {
                        assert!((body.height() - controls).abs() < 0.001);
                    } else if !loaded {
                        assert_eq!(panel, nav);
                    } else {
                        assert_eq!(body.height(), 62.);
                        assert_eq!(dock.height, if height >= 480. { 122. } else if width >= 560 { 62. } else { 110. });
                        for bottom in [true, false] {
                            let row = mini_row(body, bottom);
                            assert_eq!(row.height(), 48.);
                            assert_eq!(if bottom { body.bottom() - row.bottom() } else { row.top() - body.top() }, 14.);
                            let (prev, play, next) = mini_buttons(row);
                            assert!(prev.unwrap_or(play).left() - row.left() >= 132.);
                            assert!(play.right() <= next.left() && next.right() <= row.right());
                            if let Some(prev) = prev { assert!(prev.right() <= play.left()); }
                        }
                    }
                    let mut edge = nav.left();
                    for index in 0..4 {
                        let hit = destination(nav, index);
                        assert_eq!(hit.left(), edge);
                        assert!(hit.width() >= 48. && hit.height() >= 48.);
                        edge = hit.right();
                    }
                    assert_eq!(nav.right(), edge);
                }
            }
        }
    }
}

#[test]
fn taps_at_each_destination_and_transport_are_distinct() {
    use android_layout::{Dock, destination, mini_buttons, mini_row};
    use egui::{Event, PointerButton, Modifiers, TouchPhase, TouchDeviceId, TouchId};
    for (w,h,edges) in [(720.,1600.,[14.,78.,14.,48.]), (1600.,720.,[110.,48.,70.,0.])] {
        let ctx = Context::default();
        let frame = |events| {
            let mut raw = input(w, h, 1.83, edges);
            raw.events = events;
            let mut hits = Vec::new();
            let mut centers = Vec::new();
            let mut output = ctx.run_ui(raw, |root| {
                let ui = android_layout::content(root);
                let safe = ui.max_rect();
                let dock = Dock::fit(safe.size(), true, false, 144.);
                let (body, nav) = dock.split(safe.with_min_y(safe.bottom() - dock.height));
                hits.clear();
                centers.clear();
                // As in player_contents, the song registers before the playback controls.
                let song = ui.interact(body, egui::Id::unique("song-area"), Sense::click());
                let mut check = |r: Rect, i: usize| {
                    centers.push(r.center());
                    if ui.interact(r, egui::Id::unique(("button", i)), Sense::click()).clicked() {
                        hits.push(i);
                    }
                };
                for i in 0..4 { check(destination(nav, i), i); }
                let (prev, play, next) = mini_buttons(mini_row(body, false));
                check(prev.unwrap(), 4);
                check(play, 5);
                check(next, 6);
                centers.push(egui::pos2(body.left() + 30., body.center().y));
                if song.clicked() { hits.push(7); }
            });
            output.textures_delta.clear();
            (centers, hits)
        };
        let (centers, _) = frame(vec![]);
        for (i, pos) in centers.into_iter().enumerate() {
            let touch = |phase| Event::Touch { device_id: TouchDeviceId(1), id: TouchId(1), phase, pos, force: None };
            let press = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            assert!(frame(vec![touch(TouchPhase::Start), Event::PointerMoved(pos), press(true)]).1.is_empty());
            assert_eq!(frame(vec![press(false), touch(TouchPhase::End)]).1, vec![i]);
        }
    }
}

#[test]
fn headings_follow_content_width_and_themes_can_choose_smaller_type() {
    for width in 232..=1600 {
        let w = width as f32;
        let page = responsive::page_title(w, 34.);
        let section = responsive::section_title(w, 24.);
        assert!((23.0..=32.0).contains(&page));
        assert!((18.0..=23.0).contains(&section));
        assert!(page > section);
        assert_eq!(responsive::section_title(w, 17.), 17.);
    }
}

#[test]
fn player_tabs_stay_below_selector_on_narrow_phones() {
    for width in [232., 280., 300., 340., (720.-28.)/1.83-20., 420., 575., 790.] {
        let header = Rect::from_min_size(egui::pos2(11., 50.), vec2(width, 48.));
        for count in [3,4] {
            let tabs = android_layout::panel_tabs(header, &[37.,98.,92.,88.][..count]);
            assert_eq!(count, tabs.len());
            assert!(tabs.iter().all(|r| r.top() >= header.bottom() && r.width() >= 44. && r.height() >= 44.));
            assert!(tabs.windows(2).all(|w| w[0].right() < w[1].left()));
            assert_eq!(tabs[0].left(),header.left());
            assert!((tabs[count-1].right() - header.right()).abs() < 0.01);
        }
    }
}

#[test]
fn pip_draws_while_visible_and_preserves_the_video_aspect() {
    use android_task::{can_draw,PICTURE_IN_PICTURE};
    assert!(!PICTURE_IN_PICTURE.load(std::sync::atomic::Ordering::Relaxed));
    assert!(can_draw(true,true,true,false));
    assert!(can_draw(false,true,true,true));
    assert!(!can_draw(false,true,true,false));
    assert!(!can_draw(false,false,true,true));
    assert!(!can_draw(true,true,false,true));
    for size in [vec2(180.,110.), vec2(180.,180.),vec2(90.,156.)] {
        let rect = Rect::from_min_size(egui::pos2(20.,50.), size);
        for ratio in [1.,9./16.,16./9.,2.6] {
            let image = android_layout::fit_picture(rect,ratio);
            assert!(rect.expand(0.01).contains_rect(image));
            assert!(rect.center().distance(image.center()) < 0.01);
            assert!((image.aspect_ratio()-ratio).abs()<0.001);
        }
    }
}

#[path = "../../../src/ytm_pages.rs"]
mod ytm_pages;

#[test]
fn search_respects_selected_tab_and_does_not_play_the_menu_seed() {
    use serde_json::json;
    let row = json!({"overlay":{"musicItemThumbnailOverlayRenderer":{"content":{
        "musicPlayButtonRenderer":{"playNavigationEndpoint":{"watchEndpoint":{"videoId":"song"}}}
    }}},"menu":{"watchEndpoint":{"videoId":"seed"}}});
    let shelf = json!({"contents":[{"musicResponsiveListItemRenderer":row}],
        "continuations":[{"nextContinuationData":{"continuation":"more"}}]});
    let section = json!({"contents":[{"itemSectionRenderer":{"contents":[{"musicShelfRenderer":shelf}]}}]});
    let response = json!({"contents":{"tabbedSearchResultsRenderer":{"tabs":[{},{
        "tabRenderer":{"selected":true,"content":{"sectionListRenderer":section}}
    }]}}});
    for data in [response,json!({"continuationContents":{"musicShelfContinuation":shelf}})] {
        let (rows, token) = ytm_pages::search_page_rows(&data);
        assert_eq!(token.as_deref(),Some("more"));
        assert_eq!(rows.len(),1);
        assert_eq!(ytm_pages::playback_id(&rows[0]["musicResponsiveListItemRenderer"]),Some("song"));
    }
    assert_eq!(ytm_pages::playback_id(&json!({"menu":row})),None);
}

#[test]
fn continuation_formats_and_repeated_song_ids() {
    use serde_json::json;
    for key in ["onResponseReceivedActions","onResponseReceivedCommands","onResponseReceivedEndpoints"] {
        let response = json!({(key):[{"appendContinuationItemsAction":{"continuationItems":[
            {"musicResponsiveListItemRenderer":{}},
            {"continuationItemRenderer":{"continuationEndpoint":{"commandExecutorCommand":{"commands":[
                {"continuationCommand":{"token":""}},{"continuationCommand":{"token":"next"}}
            ]}}}}
        ]}}]});
        let (rows, token) = ytm_pages::search_page_rows(&response);
        assert_eq!(rows.len(),1);
        assert_eq!(token.as_deref(),Some("next"));
    }
    let mut list = vec!["first","second"];
    ytm_pages::merge(&mut list, ["second","third","first"], |id| *id);
    assert_eq!(list,["first","second","third"]);
}

#[path = "../../../src/recognize/signature.rs"]
mod signature;

#[test]
fn microphone_format_produces_a_signature_at_sixteen_khz() {
    use base64::Engine;
    let mut audio = vec![];
    for frame in 0..80 {
        let pcm = (0..800).map(|i| {
            let t = (frame * 800 + i) as f32 / 16_000.;
            let hz = if frame % 10 < 5 { 880. } else { 1320. };
            (16000. * (hz * std::f32::consts::TAU * t).sin()) as i16
        });
        audio.extend(pcm.map(|s| f32::from(s) / 32768.0));
    }
    let fingerprint = signature::Signature::from_samples(&audio);
    assert_eq!(fingerprint.duration_ms(), 4000);
    assert!(fingerprint.peaks() > 0);
    let uri = fingerprint.to_uri();
    let payload = uri.strip_prefix("data:audio/vnd.shazam.sig;base64,").unwrap();
    assert_eq!(base64::prelude::BASE64_STANDARD.decode(payload).unwrap(), fingerprint.to_binary());
}

#[test]
fn spanish_player_labels_fit_the_phone_in_the_report() {
    use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};
    let ctx = Context::default();
    let mut fonts = FontDefinitions::default();
    let face = FontData::from_static(include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"));
    fonts.font_data.insert("Inter".into(), std::sync::Arc::new(face));
    fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "Inter".into());
    ctx.set_fonts(fonts);
    for scale in [1.83, 2.0, 2.25] {
        let mut output = ctx.run_ui(input(720.,1600.,scale,[14.,78.,14.,48.]), |ui| {
            let safe = ui.ctx().content_rect();
            let width = safe.width() - 24.;
            let header = Rect::from_min_size(safe.min + vec2(12.,8.),vec2(width,44.));
            let labels = ["Letras","A continuación","Relacionado","Comentarios"];
            let measure = |text: &str, px| ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(px), Color32::WHITE).size().x;
            for n in [3,4] {
                let px = if width < 320. || n == 4 { 11.5 } else { 12.5 };
                let widths = labels.map(|label| measure(label,px));
                let tabs = android_layout::panel_tabs(header,&widths[..n]);
                for (tab,label) in tabs.iter().zip(labels) {
                    let mut job = egui::text::LayoutJob::simple(label.to_owned(), FontId::proportional(px), Color32::WHITE, tab.width()-6.);
                    job.wrap.max_rows = 2;
                    job.wrap.break_anywhere = false;
                    let galley = ui.fonts_mut(|f| f.layout_job(job));
                    assert!(!galley.elided, "{label} at {scale}");
                    assert!(galley.size().x <= tab.width() && galley.size().y <= tab.height());
                }
            }
            assert!(measure("Te Entiendo (Remix)",19.) < width-16.);
            assert!(measure("Maisak, Feid, Maluma",15.) < width-16.);
        });
        output.textures_delta.clear();
    }
}

#[test]
fn system_background_reaches_the_edges_while_controls_keep_clear() {
    let ctx = Context::default();
    for nav in [29.,88.,0.,29.] {
        let mut output = ctx.run_ui(input(720.,1600.,1.83,[7.,72.,7.,nav]), |root| {
            let viewport = ctx.viewport_rect();
            let safe = ctx.content_rect();
            let painter = android_layout::edge_painter(&ctx,root.layer_id());
            assert_eq!(painter.clip_rect(),viewport);
            assert_eq!(android_layout::content(root).clip_rect(),safe);
            assert!((safe.top()*1.83-72.).abs() < 0.1);
            assert!((safe.bottom()*1.83-(1600.-nav)).abs() < 0.1);
            for tempo in [false, true] {
                let p = responsive::Player::fit(safe.width(),safe.height(),tempo,true).unwrap();
                let y = safe.bottom()-p.height;
                let mut hits = Vec::new();
                for i in -2i32..=2 {
                    let at = egui::pos2(safe.left()+p.transport_x+i as f32*p.pitch,y+p.transport_y);
                    let size = if i == 0 { vec2(p.play,p.play) } else { vec2(p.pitch.min(54.),48.) };
                    hits.push(Rect::from_center_size(at,size));
                }
                for i in 0..if tempo {7} else {6} {
                    let at = egui::pos2(safe.left()+p.tools_right-(i as f32+0.5)*p.button_step, y+p.tools_y);
                    hits.push(Rect::from_center_size(at,vec2(p.button_step.min(52.),48.)));
                }
                for (i,r) in hits.iter().enumerate() {
                    assert!(safe.contains_rect(*r) && r.width()>=47.99 && r.height()>=47.99);
                    for other in &hits[..i] {
                        assert!(r.intersect(*other).area() < 0.01);
                    }
                }
            }
        });
        output.textures_delta.clear();
    }
}

#[test]
fn keyboard_preserves_tablet_navigation_but_not_across_rotation() {
    let ctx = Context::default();
    for (w,h,bottom,expected) in [
        (1600.,1400.,70.,635.), (1600.,1400.,690.,635.),
        (720.,1600.,690.,770.), (720.,1600.,48.,746.),
    ] {
        let mut output = ctx.run_ui(input(w,h,2.,[0.,60.,0.,bottom]), |root| {
            let nav = android_layout::navigation_rect(root.ctx());
            assert_eq!(nav.height(), expected);
            assert_eq!(nav.width(), w/2.);
            assert_eq!(nav.top(), 30.);
            assert_eq!(responsive::drawer(nav.width(),nav.height()), w == 720.);
            assert_eq!(android_layout::content(root).max_rect().bottom(), (h-bottom)/2.);
        });
        output.textures_delta.clear();
    }
}

#[test]
fn search_keeps_focus_and_composition_when_the_keyboard_opens() {
    simulate_search(false);
    simulate_search(true);
}

fn simulate_search(commit_on_enter: bool) {
    use egui::{Event, ImeEvent, Key, Modifiers};
    let ctx = Context::default();
    let id = android_layout::search_id();
    let mut query = String::new();
    let mut position = None;
    for (i, bottom) in [48.,680.,680.,680.,48.].into_iter().enumerate() {
        let mut raw = input(720.,1600.,1.83,[0.,78.,0.,bottom]);
        raw.events = match i {
            1 | 2 => vec![Event::Ime(ImeEvent::Preedit {
                text: if i == 1 { "Ma" } else { "Malu" }.into(), active_range_chars: None,
            })],
            3 if !commit_on_enter => vec![Event::Ime(ImeEvent::Commit("Maluma".into()))],
            4 => vec![if commit_on_enter {
                Event::Ime(ImeEvent::Commit("Maluma Te entiendo".into()))
            } else { Event::Text(" Te entiendo".into()) }, Event::Key {
                key: Key::Enter, physical_key: None, modifiers: Modifiers::NONE,
                pressed: true, repeat: false,
            }],
            _ => vec![],
        };
        let mut output = ctx.run_ui(raw, |root| {
            let mut ui = android_layout::content(root);
            let rect = Rect::from_min_size(ui.max_rect().min,vec2(190.,40.));
            if i == 0 { ctx.memory_mut(|m| m.request_focus(id)); }
            if bottom > 100. { ui.allocate_space(vec2(1.,1.)); }
            let edit = ui.put(rect, egui::TextEdit::singleline(&mut query).id(id).frame(egui::Frame::NONE));
            assert_eq!(edit.rect.min, *position.get_or_insert(edit.rect.min));
            if i < 4 { assert!(edit.has_focus()); } else { assert!(edit.lost_focus()); }
        });
        output.textures_delta.clear();
    }
    assert_eq!(query, "Maluma Te entiendo");
}

#[test]
fn video_buttons_and_scrubber_stay_separate_at_phone_and_tablet_sizes() {
    for w in [232.,248.,320.,360.,393.,780.,1280.] {
        for h in [60.,90.,136.,190.,320.,640.] {
            let area = Rect::from_min_size(egui::pos2(13.,47.),vec2(w,h));
            let layout = android_layout::video_controls(area);
            assert_eq!(layout.seek.is_some(), h >= 90.);
            let mut targets = layout.buttons.to_vec();
            targets.extend(layout.seek);
            for (i, r) in targets.iter().enumerate() {
                assert!(area.expand(0.01).contains_rect(*r));
                assert!(r.width() >= 44.);
                for other in &targets[..i] {
                    let overlap = r.intersect(*other);
                    assert!(overlap.width() < 0.01 || overlap.height() < 0.01);
                }
            }
        }
    }
}

#[test]
fn offscreen_cards_preserve_row_width_and_widget_ids() {
    let ctx = Context::default();
    let mut expected = None;
    for cull in [false,true] {
        let mut output = ctx.run_ui(input(720.,1600.,2.,[0.,78.,0.,48.]), |root| {
            let mut ui = android_layout::content(root);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.;
                let mut count = 0;
                for _ in 0..60 {
                    if cull && android_layout::skip_card(ui,148.,148.) { continue; }
                    count += 1;
                    ui.allocate_exact_size(vec2(148.,206.),Sense::click());
                }
                if cull { assert!((3..=4).contains(&count)); }
                let result = (ui.min_rect(), ui.next_auto_id());
                assert_eq!(result, *expected.get_or_insert(result));
            });
        });
        output.textures_delta.clear();
    }
}

#[path = "../../../src/android/policy.rs"]
mod policy;

#[test]
fn playlist_filter_survives_keyboard_overlap_and_keeps_selection() {
    use egui::{Event, ImeEvent, Key, Modifiers};
    for (w, h, scale, y, ime) in [
        (720., 1600., 2., 550., 740.),  // fully covered
        (720., 1600., 2., 355., 740.),  // bottom edge
        (1600., 720., 2., 240., 360.),  // landscape
        (1600., 2560., 2., 245., 880.), // tablet
    ] {
        let ctx = Context::default();
        let id = android_layout::playlist_id("first");
        let mut query = String::new();
        let mut copied = false;
        for frame in 0..9 {
            let mut raw = input(w, h, scale, [0., 60., 0., if frame == 0 { 42. } else { ime }]);
            raw.events = match frame {
                2 => vec![Event::Ime(ImeEvent::Preedit { text: "Mú".into(), active_range_chars: None })],
                3 => vec![Event::Ime(ImeEvent::Commit("Música 🎵".into()))],
                4 => vec![Event::Key { key: Key::A, pressed: true, physical_key: None, repeat: false,
                                       modifiers: Modifiers::COMMAND }, Event::Copy],
                5 => vec![Event::Paste("Álbum".into())],
                7 => vec![Event::Key { key: Key::Enter, pressed: true, physical_key: None, repeat: false,
                                       modifiers: Modifiers::NONE }],
                _ => vec![],
            };
            let mut out = ctx.run_ui(raw, |root| {
                let mut ui = android_layout::content(root);
                if frame == 0 { ctx.memory_mut(|m| m.request_focus(id)); }
                let area = egui::ScrollArea::vertical().id_salt("playlist");
                android_layout::playlist_scroll(area, &ctx, "first").show(&mut ui, |ui| {
                    ui.add_space(y);
                    if frame != 0 { ui.allocate_space(vec2(1., 1.)); }
                    let editor = egui::TextEdit::singleline(&mut query).id(id).show(ui);
                    let edit = editor.response;
                    let field = edit.rect.expand2(vec2(0., 6.));
                    android_layout::reveal_playlist_filter(ui, field, &edit);
                    assert_eq!(android_layout::playlist_editing(&ctx), frame < 7);
                    if (3..7).contains(&frame) {
                        let clip = ui.clip_rect().intersect(ctx.content_rect());
                        assert!(field.bottom() <= clip.bottom() - 9., "{field:?} in {clip:?}");
                        assert!(field.top() >= clip.top(), "{field:?} in {clip:?}");
                    }
                    ui.add_space(800.);
                });
            });
            out.textures_delta.clear();
            if frame == 4 {
                copied = out.platform_output.commands.iter()
                    .any(|c| matches!(c, egui::OutputCommand::CopyText(text) if text == "Música 🎵"));
            }
        }
        assert!(copied);
        assert_eq!(query, "Álbum");
    }
}

#[test]
fn playlist_long_press_copies_unicode_and_focus_never_leaks_to_next_page() {
    use egui::text::{CCursor, CCursorRange};
    let ctx = Context::default();
    let id = android_layout::playlist_id("A");
    assert_ne!(id, android_layout::playlist_id("B"));
    let mut out = ctx.run_ui(RawInput::default(), |ui| {
        let mut query = "A 🎧 Ñ".to_owned();
        ctx.memory_mut(|m| m.request_focus(id));
        let edit = ui.add(egui::TextEdit::singleline(&mut query).id(id));
        android_layout::reveal_playlist_filter(ui, edit.rect, &edit);
        assert!(android_layout::playlist_editing(&ctx));
        android_layout::copy_playlist_text(&ctx, &query, None);
        android_layout::copy_playlist_text(&ctx, &query, Some(CCursorRange::two(CCursor::new(2), CCursor::new(3))));
    });
    out.textures_delta.clear();
    let copied: Vec<_> = out.platform_output.commands.iter().filter_map(|cmd| match cmd {
        egui::OutputCommand::CopyText(text) => Some(text.as_str()),
        _ => None,
    }).collect();
    assert_eq!(copied, ["A 🎧 Ñ", "🎧"]);
    ctx.run_ui(RawInput::default(), |_| assert!(!android_layout::playlist_editing(&ctx))).textures_delta.clear();
}

#[path = "../../../src/android/video_cache.rs"]
mod video_cache;

#[test]
fn playlist_search_has_room_for_copy_and_clear_on_phones_and_tablets() {
    for available in [192., 240., 280., 300., 360., 412., 600., 960.] {
        let width = android_layout::playlist_field_width(available);
        assert!(width <= available && width <= 440.);
        // Lens plus both touch targets, with an additional count on wider fields.
        let text = width - 34. - 76. - if width >= 290. { 80. } else { 0. };
        assert!(text >= 80.);
    }
    let ctx = Context::default();
    let mut output = ctx.run_ui(input(720., 1600., 2., [0.;4]), |ui| {
        android_layout::copy_playlist_text(ui.ctx(), "Álbum: 新曲 🎵", None);
    });
    output.textures_delta.clear();
    assert!(output.platform_output.commands.iter().any(|c|
        matches!(c, egui::OutputCommand::CopyText(s) if s == "Álbum: 新曲 🎵")));
}

#[test]
fn native_playlist_target_takes_taps_and_keeps_focus_after_resize() {
    use egui::{Event, Modifiers, PointerButton};
    for width in [320., 360., 768.] {
        let ctx = Context::default();
        let point = egui::pos2(78., 19.);
        for frame in 0..6 {
            let h = if frame < 3 { 720. } else { 290. };
            let mut raw = input(width, h, 1., [0.; 4]);
            if frame == 1 || frame == 2 {
                raw.events = vec![Event::PointerMoved(point), Event::PointerButton {
                    pos: point, button: PointerButton::Primary, pressed: frame == 1, modifiers: Modifiers::NONE,
                }];
            }
            ctx.run_ui(raw, |ui| {
                let (field, _) = ui.allocate_exact_size(vec2(width - 40., 38.), Sense::click());
                let mut inner = field;
                inner.min.x += 34.;
                inner.max.x -= if frame < 3 { 12. } else { 76. };
                let edit = android_layout::playlist_target(ui, inner, "fav");
                android_layout::reveal_playlist_filter(ui, field, &edit);
                if frame >= 2 { assert!(android_layout::playlist_editing(&ctx)); }
            }).textures_delta.clear();
        }
    }
}

#[path = "../../../src/android/pcm.rs"]
mod pcm;

#[test]
fn focused_query_draws_actual_text_and_maps_android_offsets() {
    let text = "Música 🎵 Álbum canción 1234567890";
    assert_eq!(android_layout::query_cursor(text, 7), 7);
    assert_eq!(android_layout::query_cursor(text, 9), 8);
    assert_eq!(android_layout::query_cursor(text, usize::MAX), text.chars().count());
    for width in [78., 200., 440.] {
        let ctx = Context::default();
        for selection in [None, Some((7, 9)), Some((1, 1))] {
            let mut out = ctx.run_ui(RawInput::default(), |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(width, 36.), Sense::hover());
                android_layout::paint_query(ui, rect, text, "hint", selection,
                    egui::FontId::proportional(14.), egui::Color32::WHITE, egui::Color32::GRAY);
            });
            out.textures_delta.clear();
            assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t)
                if t.galley.text() == text && s.clip_rect.width() <= width && t.pos.x < s.clip_rect.right())));
        }
    }
}

#[test]
fn pcm_reserve_keeps_stereo_order_through_a_producer_pause() {
    use std::sync::mpsc::channel;
    use std::time::Duration;
    for rate in [44100u32, 48000] {
        let block = rate as usize / 100 * 2;
        let buffered = block * 12;
        let ramp = rate as usize / 500;
        let (tx, ready) = channel();
        let (resume, rx) = channel();
        let value = |i: usize| (1 + i % 64) as f32 / 128.0 * if i % 2 == 0 { 1.0 } else { -1.0 };
        let src = (0..buffered + block * 2).map(move |i| {
            if i == buffered { tx.send(()).unwrap(); rx.recv().unwrap(); }
            if i == buffered + block { tx.send(()).unwrap(); }
            value(i)
        });
        let mut output = pcm::Output::prepare(src, 2.try_into().unwrap(), rate.try_into().unwrap()).ok().unwrap();
        assert_eq!(output.rate.get(), rate);
        assert_eq!(pcm::RESERVE_MS, 120);
        ready.recv_timeout(Duration::from_secs(3)).unwrap();
        for i in 0..buffered { assert_eq!(output.next(), Some(value(i))); }
        for i in 0..ramp {
            let gain = (ramp - i - 1) as f32 / ramp as f32;
            for c in 0..2 { assert_eq!(output.next(), Some(value(buffered - 2 + c) * gain)); }
        }
        for _ in 0..(ramp * 2) { assert_eq!(output.next(), Some(0.)); }
        resume.send(()).unwrap();
        ready.recv_timeout(Duration::from_secs(3)).unwrap();
        for i in 0..block {
            let gain = ((i / 2 + 1) as f32 / ramp as f32).min(1.);
            assert_eq!(output.next(), Some(value(buffered + i) * gain));
        }
    }
}

#[path = "../../../src/audio/limiter.rs"]
mod limiter;

#[test]
fn cellular_limits_only_active_playback() {
    for hls in [false, true] {
        for mobile in [false, true] {
            assert_eq!(policy::playback_window(mobile, false, false, hls), None);
            assert_eq!(policy::playback_window(mobile, true, true, hls), None);
        }
        assert_eq!(policy::playback_window(false, true, false, hls), None);
        assert_eq!(policy::playback_window(true, true, false, hls), Some(if hls { 4 } else { 3 }));
    }
}

#[test]
fn cellular_reserve_follows_each_reader_and_skips_unused_ranges() {
    let mut readers = [(1, 0), (2, 11)];
    let wanted = |r: &[(u64, usize)]| (0..24).filter(|&i| policy::near_reader(i, r, 3)).collect::<Vec<_>>();
    assert_eq!(wanted(&readers), [0, 1, 2, 11, 12, 13]);
    readers[0].1 = 21;
    assert_eq!(wanted(&readers), [11, 12, 13, 21, 22, 23]);
    readers[0].1 = 10;
    assert_eq!(wanted(&readers), [10, 11, 12, 13]);
    assert_eq!(wanted(&readers[..1]), [10, 11, 12]);
    assert!(wanted(&[]).is_empty());
}

#[test]
fn cellular_full_listen_reuses_buffered_blocks() {
    for hls in [false, true] {
        let count = policy::playback_window(true, true, false, hls).unwrap();
        let mut cached = [false; 100];
        for at in 0..cached.len() {
            for (i, block) in cached.iter_mut().enumerate() {
                *block |= policy::near_reader(i, &[(1, at)], count);
            }
            assert!(cached[at]);
            assert_eq!(cached.iter().filter(|&&b| b).count(), (at + count).min(cached.len()));
        }
        assert!(cached.iter().all(|&b| b));
    }
}

#[test]
fn static_progress_pacing_adapts_to_width_length_and_playback_speed() {
    use std::time::Duration;
    let gap = |w, secs, speed| schedule::progress_gap(w, Some(Duration::from_secs(secs)), speed).as_millis();
    assert_eq!(gap(360., 180, 1.), 250);
    assert_eq!(gap(1200., 180, 1.), 150);
    assert_eq!(gap(1200., 180, 2.), 100);
    assert_eq!(gap(360., 20, 1.), 100);
    assert_eq!(schedule::progress_gap(360., None, 1.), Duration::from_millis(100));
}

#[test]
fn tv_scale_and_safe_area_follow_surface_not_panel_density() {
    for (w, h) in [(1280., 720.), (1920., 1080.), (3840., 2160.)] {
        for density in [1., 1.5, 2., 3.] {
            let mut raw = input(w, h, density, [0.; 4]);
            raw.events.push(egui::Event::PointerMoved(raw.screen_rect.unwrap().center()));
            let ppp = tv::display(&mut raw, 1.);
            tv::safe_area(&mut raw);
            let screen = raw.screen_rect.unwrap();
            assert!((screen.size() * ppp - vec2(w, h)).length() < 0.01);
            let egui::Event::PointerMoved(pos) = raw.events[0] else { panic!() };
            assert!(pos.distance(screen.center()) < 0.01);
            let safe = screen - raw.safe_area_insets.unwrap();
            assert!(!responsive::drawer(safe.width(), safe.height()));
            assert!(safe.width() > 1000. && safe.width() < 1200.);
            assert!(safe.left() >= screen.width() * 0.04);

            // Feed the scaled viewport through egui itself. Even the last
            // button near the safe edge must receive a real click on key-up.
            let ctx = Context::default();
            let mut remote = tv::Remote::default();
            let mut clicks = 0;
            let mut painted = false;
            for step in 0..4 {
                let mut frame = raw.clone();
                frame.events = match step {
                    1 => vec![remote_key(egui::Key::ArrowRight,true,false), remote_key(egui::Key::ArrowRight,false,false)],
                    2 => vec![remote_key(egui::Key::Enter,true,false)],
                    3 => vec![remote_key(egui::Key::Enter,false,false)],
                    _ => vec![],
                };
                remote.input(&ctx, &mut frame, egui::Id::unique("screen"), false, false);
                let mut output = ctx.run_ui(frame, |root| {
                    let ui = android_layout::content(root);
                    let bounds = ui.max_rect();
                    assert!(bounds.center().distance(safe.center()) < 1.);
                    let left = Rect::from_min_size(bounds.min, vec2(80., 40.));
                    let right = left.translate(vec2(bounds.width() - 80., 0.));
                    assert!(!ui.interact(left, egui::Id::unique("left"), Sense::click()).clicked());
                    if ui.interact(right, egui::Id::unique("right"), Sense::click()).clicked() {
                        clicks += 1;
                    }
                    remote.paint(&ctx, egui::Color32::RED);
                });
                assert!((output.pixels_per_point - ppp).abs() < 0.01);
                painted |= output.shapes.len() >= 2;
                output.textures_delta.clear();
            }
            assert!(painted);
            assert_eq!(clicks, 1);
            raw.safe_area_insets.as_mut().unwrap().0.top = 60.;
            tv::safe_area(&mut raw);
            assert_eq!(raw.safe_area_insets.unwrap().0.top, 60.);
        }
    }
}

fn remote_key(key: egui::Key, pressed: bool, repeat: bool) -> egui::Event {
    egui::Event::Key { key, physical_key: None, modifiers: egui::Modifiers::NONE, pressed, repeat }
}

fn tv_grid(ctx: &Context, remote: &mut tv::Remote, page: u8, events: Vec<egui::Event>) -> Vec<usize> {
    let mut raw = input(1000., 600., 1., [0.; 4]);
    raw.events = events;
    remote.input(ctx, &mut raw, egui::Id::unique(page), false, false);
    let mut clicks = Vec::new();
    let mut output = ctx.run_ui(raw, |ui| {
        for n in 0..6 {
            let min = egui::pos2(40. + (n % 3) as f32 * 120., 40. + (n / 3) as f32 * 90.);
            let rect = Rect::from_min_size(min, vec2(90., 50.));
            if ui.interact(rect, egui::Id::unique((page,n)), Sense::click()).clicked() {
                clicks.push(n);
            }
        }
        remote.paint(ctx, egui::Color32::RED);
    });
    output.textures_delta.clear();
    clicks
}

#[test]
fn tv_arrows_return_and_ok_click_once_even_with_auto_repeat() {
    use egui::Key::*;
    let ctx = Context::default();
    let mut remote = tv::Remote::default();
    tv_grid(&ctx, &mut remote, 0, vec![]);
    for k in [ArrowRight, ArrowRight, ArrowDown, ArrowLeft, ArrowUp, ArrowDown] {
        tv_grid(&ctx, &mut remote, 0, vec![remote_key(k,true,false),remote_key(k,false,false)]);
    }
    tv_grid(&ctx, &mut remote, 1, vec![]);
    tv_grid(&ctx, &mut remote, 1, vec![]);
    tv_grid(&ctx, &mut remote, 0, vec![]);
    assert!(tv_grid(&ctx, &mut remote, 0, vec![remote_key(Enter,true,false)]).is_empty());
    assert!(tv_grid(&ctx, &mut remote, 0, vec![remote_key(Enter,true,true)]).is_empty());
    assert_eq!(tv_grid(&ctx, &mut remote, 0, vec![remote_key(Enter,false,false)]), [4]);
    assert!(tv_grid(&ctx, &mut remote, 0, vec![remote_key(Enter,false,false)]).is_empty());
}

#[test]
fn tv_keeps_back_home_and_text_input_and_releases_held_selection() {
    use egui::{Event, Key::*};
    let ctx = Context::default();
    let mut remote = tv::Remote::default();
    tv_grid(&ctx, &mut remote, 0, vec![]);
    let page = egui::Id::unique(0u8);
    let mut raw = input(1000., 600., 1., [0.; 4]);
    raw.events = vec![remote_key(Escape,true,false), remote_key(Home,true,false)];
    let expected = raw.events.clone();
    remote.input(&ctx, &mut raw, page, false, false);
    assert_eq!(raw.events, expected);
    tv_grid(&ctx, &mut remote, 0, vec![remote_key(Enter,true,false)]);
    let edit = vec![remote_key(ArrowLeft,true,false),Event::Text("á".into()), remote_key(Enter,true,false)];
    raw.events = edit.clone();
    remote.input(&ctx, &mut raw, page, true, false);
    assert!(raw.events.starts_with(&edit));
    assert!(raw.events.iter().any(|e| matches!(e, Event::PointerButton {pressed:false,..})));
}

#[test]
fn tv_hold_ok_moves_a_slider_and_restores_directional_navigation() {
    use egui::{Event, Key::*};
    let ctx = Context::default();
    let mut remote = tv::Remote::default();
    tv_grid(&ctx, &mut remote, 0, vec![]);
    let mut raw = input(1000.,600.,1.,[0.;4]);
    raw.events = vec![remote_key(Enter,true,false),remote_key(ArrowRight,true,false),remote_key(Enter,false,false)];
    remote.input(&ctx, &mut raw, egui::Id::unique(0u8), false, false);
    let [_, Event::PointerButton{pos:a,pressed:true,..}, Event::PointerMoved(b), Event::PointerButton{pos:c,pressed:false,..}] = &raw.events[..] else { panic!("{:?}",raw.events) };
    assert_eq!(b,c);
    assert_eq!(*b - *a, vec2(12.,0.));
}

#[test]
fn tv_can_scroll_past_the_visible_items_on_both_axes() {
    for horizontal in [false,true] {
        let ctx = Context::default();
        let mut remote = tv::Remote::default();
        let key = if horizontal { egui::Key::ArrowRight } else { egui::Key::ArrowDown };
        let mut offset = 0.;
        for step in 0..24 {
            let mut raw = input(600.,360.,1.,[0.;4]);
            raw.time = Some(step as f64 * 0.12);
            if step > 0 { raw.events = vec![remote_key(key,true,false),remote_key(key,false,false)]; }
            remote.input(&ctx, &mut raw, egui::Id::unique("list"), false, false);
            let mut output = ctx.run_ui(raw, |ui| {
                let area = egui::ScrollArea::new([horizontal,!horizontal]).auto_shrink(false);
                let out = area.show(ui, |ui| {
                    let layout = if horizontal { egui::Layout::left_to_right(egui::Align::Min) }
                                 else { egui::Layout::top_down(egui::Align::Min) };
                    ui.with_layout(layout, |ui| {
                        for _ in 0..50 { ui.allocate_exact_size(vec2(96.,56.),Sense::click()); }
                    });
                });
                tv::pane(ui, &out, horizontal);
                offset = out.state.clamped_offset()[usize::from(!horizontal)];
            });
            output.textures_delta.clear();
        }
        assert!(offset > 100., "horizontal={horizontal}, offset={offset}");
    }
}

#[test]
fn tv_distinguishes_unmarked_key_repeats_from_individual_presses() {
    use egui::Key::*;
    let ctx = Context::default();
    let mut remote = tv::Remote::default();
    tv_grid(&ctx, &mut remote, 0, vec![]);
    let mut raw = input(1000.,600.,1.,[0.;4]);
    raw.time = Some(1.);
    raw.events = vec![
        remote_key(ArrowRight,true,false), remote_key(ArrowRight,true,false),
        remote_key(ArrowRight,false,false), remote_key(ArrowRight,true,false),
        remote_key(Escape,true,false), remote_key(Escape,true,false),
    ];
    remote.input(&ctx, &mut raw, egui::Id::unique(0u8), false, false);
    assert_eq!(raw.events.len(), 3);
    assert_eq!(raw.events[0], egui::Event::PointerMoved(egui::pos2(205.,65.)));
    assert_eq!(raw.events[1], egui::Event::PointerMoved(egui::pos2(325.,65.)));
    assert_eq!(raw.events[2], remote_key(Escape,true,false));
}

#[test]
fn tv_settings_excludes_obscured_and_disabled_controls() {
    use egui::{Event, Key, Id};
    let ctx = Context::default();
    let mut remote = tv::Remote::default();
    let mut output = ctx.run_ui(input(1000.,600.,1.,[0.;4]), |ui| {
        let button = |x| Rect::from_min_size(egui::pos2(x,20.), vec2(80.,40.));
        ui.interact(button(10.), Id::unique("behind"), Sense::click());
        ui.allocate_rect(ui.max_rect(), Sense::click());
        ui.add_enabled_ui(false, |ui| {
            ui.interact(button(120.), Id::unique("disabled"), Sense::click());
        });
        ui.interact(button(250.), Id::unique("visible"), Sense::click());
    });
    output.textures_delta.clear();
    let mut raw = input(1000.,600.,1.,[0.;4]);
    raw.events = vec![remote_key(Key::Enter,true,false)];
    remote.input(&ctx, &mut raw, Id::unique("settings"), false, true);
    assert_eq!(raw.events[0], Event::PointerMoved(egui::pos2(290.,40.)));
}

#[test]
fn tv_startup_handles_incomplete_surface_metrics() {
    let mut raw = egui::RawInput::default();
    raw.viewports.clear();
    raw.screen_rect = Some(egui::Rect::ZERO);
    assert_eq!(tv::display(&mut raw, f32::NAN), 1.);
    assert!(raw.screen_rect.is_none());
    raw.viewports.get_mut(&raw.viewport_id).unwrap().native_pixels_per_point = Some(0.);
    raw.screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 720.)));
    let scale = tv::display(&mut raw, 1.);
    assert!(scale.is_finite() && scale > 0.);
    assert!(raw.screen_rect.unwrap().is_positive());
}

#[test]
fn tv_launcher_keyboard_cannot_collapse_the_first_frame() {
    for (w, h) in [(1280., 720.), (1920., 1080.), (3840., 2160.)] {
        let mut raw = input(w, h, 1., [0.; 4]);
        let scale = tv::display(&mut raw, 1.);
        let screen = raw.screen_rect.unwrap();
        let mut ime = SafeAreaInsets::default();
        ime.0.bottom = h / scale;
        raw.safe_area_insets = Some(ime);
        tv::safe_area(&mut raw);
        let visible = screen - raw.safe_area_insets.unwrap();
        assert!(visible.is_positive() && visible.height() > screen.height() * 0.9);

        // A real keyboard occupying part of the screen still reserves space.
        ime.0.bottom = screen.height() * 0.4;
        raw.safe_area_insets = Some(ime);
        tv::safe_area(&mut raw);
        assert_eq!(raw.safe_area_insets.unwrap().0.bottom, ime.0.bottom);
    }
}
