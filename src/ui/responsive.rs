//! Logical points, after Android density and Aeri's own zoom have been applied.
//! Keep the desktop layout whenever the corresponding panel has room.
pub fn drawer(width: f32, height: f32) -> bool {
    cfg!(any(test, target_os = "android")) && (width < 720.0 || height < 560.0)
}

pub fn queue_width(window: f32, preferred: f32) -> f32 {
    preferred.min((window - 12.0).max(0.0))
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
}

impl Player {
    pub fn fit(width: f32, tempo: bool) -> Option<Self> {
        if width >= 760.0 {
            return None;
        }
        let buttons = if tempo { 7.0 } else { 6.0 };
        let together = width >= 560.0;
        let step = ((width - 12.0) / buttons).clamp(32.0, 42.0);
        let height = if together { 118.0 } else { 162.0 };
        Some(Self {
            height,
            song_y: 34.0,
            transport_x: if together { 132.0 } else { width / 2.0 },
            transport_y: 88.0,
            tools_y: if together { 88.0 } else { 137.0 },
            tools_right: if together { width - 6.0 } else { (width + buttons * step) / 2.0 },
            button_step: step,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        for w in 268..760 {
            for tempo in [true, false] {
                let w = w as f32;
                let bar = Player::fit(w, tempo).unwrap();
                let left = bar.tools_right - bar.button_step * if tempo { 7.0 } else { 6.0 };
                assert!(left >= 0.0 && bar.tools_right <= w);
                assert!(bar.transport_y - bar.song_y >= 50.0);
                assert!(bar.tools_y + 21.0 <= bar.height);
                assert!(bar.transport_x >= 128.0 && bar.transport_x + 128.0 <= w);
                assert!(bar.tools_y - bar.transport_y >= 44.0 || left >= bar.transport_x + 128.0);
                assert!(queue_width(w, 340.0) < w);
            }
        }
        assert!(Player::fit(760.0, true).is_none());
    }
}
