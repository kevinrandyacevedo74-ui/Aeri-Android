//! Logical points, after Android density and Aeri's own zoom have been applied.
//! Keep the desktop layout whenever the corresponding panel has room.
pub fn drawer(width: f32, height: f32) -> bool {
    cfg!(any(test, target_os = "android")) && (width < 720.0 || height < 560.0)
}

/// Keep a theme's smaller text, cap desktop display sizes by the page width.
pub fn page_title(width: f32, preferred: f32) -> f32 {
    if cfg!(any(test, target_os = "android")) { preferred.min((width * 0.074).clamp(23.0, 32.0)) } else { preferred }
}

pub fn section_title(width: f32, preferred: f32) -> f32 {
    if cfg!(any(test, target_os = "android")) { preferred.min((width * 0.056).clamp(18.0, 23.0)) } else { preferred }
}

pub fn queue_width(window: f32, preferred: f32) -> f32 {
    preferred.min((window - 12.0).max(0.0))
}

/// Share one measurement between rendering and paging. Reserve a point for
/// pixel rounding at fractional zoom so the last column never wraps on its own.
pub fn cards(width: f32) -> (f32, f32) {
    let gap = if width < 600.0 { 12.0 } else { 16.0 };
    let columns = if width < 248.0 { 1.0 } else { ((width + gap) / (156.0 + gap)).round().max(2.0) };
    (((width - 1.0 + gap) / columns - gap).clamp(1.0, 208.0), gap)
}

#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub height: f32,
    pub song_y: f32,
    pub transport_x: f32,
    pub transport_y: f32,
    pub tools_y: f32,
    pub tools_right: f32,
    pub button_step: f32,
    pub phone: bool,
    pub pitch: f32,
    pub play: f32,
}

impl Player {
    pub fn fit(width: f32, height: f32, tempo: bool, loaded: bool) -> Option<Self> {
        // The short side also identifies a phone held sideways. Reserve a full
        // row for each group until all buttons fit next to each other.
        if width.min(height) < 600.0 {
            let count = if tempo { 7.0 } else { 6.0 };
            let together = width >= 268.0 + count * 44.0;
            let tools = if together { width - 268.0 } else { width - 8.0 };
            let step = (tools / count).clamp(1.0, 58.0);
            let span = if together { 260.0 } else { (width - 8.0).min(330.0) };
            let pitch = (span / 5.0).max(1.0);
            let short = height < 480.0;
            let offset = if loaded { 0.0 } else { 48.0 };
            let transport = if short { 79.0 } else { 82.0 };
            let play = (if short { 48.0_f32 } else { 54.0 }).min(pitch);
            let tools_y = if together { transport } else { transport + play * 0.5 + 25.0 };
            return Some(Self {
                height: if together { transport + 30.0 } else { tools_y + 26.0 } - offset,
                song_y: 29.0,
                transport_x: if together { 134.0 } else { width * 0.5 },
                transport_y: transport - offset,
                tools_y: tools_y - offset,
                tools_right: if together { (width + 260.0 + count * step) * 0.5 } else { (width + count * step) * 0.5 },
                button_step: step,
                phone: true, pitch, play,
            });
        }
        if width >= 760.0 {
            return None;
        }
        let buttons = if tempo { 7.0 } else { 6.0 };
        // Reserve two touch groups only when both fit alongside each other.
        let together = width >= 244.0 + buttons * 38.0;
        let available = width - if together { 244.0 } else { 12.0 };
        let step = (available / buttons).clamp(24.0, 42.0);
        let offset = if loaded { 0.0 } else { 48.0 };
        let height = if together { 104.0 } else { 144.0 };
        Some(Self {
            height: height - offset,
            song_y: 29.0,
            transport_x: if together { 118.0 } else { width / 2.0 },
            transport_y: 77.0 - offset,
            tools_y: if together { 77.0 } else { 122.0 } - offset,
            tools_right: if together { width - 6.0 } else { (width + buttons * step) / 2.0 },
            button_step: step,
            phone: false, pitch: 0.0, play: 0.0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_columns_fit() {
        for w in 248..1600 {
            let w = w as f32;
            let (side, gap) = cards(w);
            let count = ((w + gap) / (side + gap)).floor();
            assert!(count >= 2.0 && side >= 117.0);
            let spare = w - (count * (side + gap) - gap);
            assert!((0.0..=1.01).contains(&spare), "width {w}: {spare} unused");
        }
    }

    #[test]
    fn rotate_without_leaving_a_sidebar_in_the_way() {
        assert!(drawer(360.0, 800.0));
        assert!(drawer(800.0, 360.0));
        assert!(!drawer(800.0, 1280.0));
        assert!(!drawer(1280.0, 800.0));
        assert!(drawer(640.0, 900.0));
    }

    #[test]
    fn controls_fit_every_width_including_floating_bar_margins() {
        for width in 232..=1024 {
            for h in [320., 580., 820.] {
                for tempo in [true, false] {
                    let w = width as f32;
                    let Some(bar) = Player::fit(w, h, tempo, true) else {
                        assert!(w >= 760. && h >= 600.);
                        continue;
                    };
                    let empty = Player::fit(w, h, tempo, false).unwrap();
                    assert!((empty.height - bar.height + 48.0).abs() < 0.001);
                    assert!(empty.transport_y >= 23.0 && empty.tools_y + 21.0 <= empty.height);
                    let count = if tempo { 7. } else { 6. };
                    let left = bar.tools_right - bar.button_step * count;
                    assert!(left >= 0.0 && bar.tools_right <= w);
                    assert!(bar.transport_y - bar.song_y >= 48.0);
                    assert!(bar.tools_y + 21.0 <= bar.height);
                    let half = if bar.phone { bar.pitch * 2.5 } else { 114.0 };
                    assert!(bar.transport_x >= half && bar.transport_x + half <= w + 0.001);
                    assert!(bar.tools_y - bar.transport_y >= 44.0 || left >= bar.transport_x + half);
                    if bar.phone {
                        assert!(bar.play <= bar.pitch && bar.button_step * count <= w);
                        assert!(bar.tools_y + 24.0 <= bar.height);
                        assert!(bar.transport_y + bar.play / 2.0 <= bar.tools_y - 24.0 || left >= bar.transport_x + half);
                    }
                    assert!(queue_width(w, 340.0) < w);
                }
            }
        }
        let phone = Player::fit(360., 800., false, true).unwrap();
        assert!(phone.button_step >= 48. && phone.play >= 52. && phone.pitch >= 60.);
        assert!(Player::fit(800., 360., true, true).unwrap().height <= 110.);
        assert!(Player::fit(760., 1024., true, true).is_none());
    }
}
