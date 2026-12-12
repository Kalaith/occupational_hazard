//! Occupational Hazard preferences embedded in the toolkit's shared Settings page.

use super::Game;
use macroquad_toolkit::{
    menu,
    settings::{SettingsChoice, SettingsExtension, SettingsSection},
};

const REDUCED_MOTION: &str = "accessibility_reduced_motion";
const LARGE_TEXT: &str = "accessibility_large_text";

impl Game {
    /// Keep the shared editor aligned with the accessibility preferences in effect.
    pub(super) fn publish_settings(&self) {
        let text = |key: &str| self.guild.text.get(key).to_owned();
        menu::set_settings_extension(SettingsExtension {
            general: vec![SettingsSection {
                title: text("menu.heading"),
                choices: vec![
                    SettingsChoice {
                        key: REDUCED_MOTION.to_owned(),
                        label: text("menu.motion"),
                        options: vec![text("menu.motion_full"), text("menu.motion_reduced")],
                        value: usize::from(self.hq.reduced_motion),
                        default: 0,
                    },
                    SettingsChoice {
                        key: LARGE_TEXT.to_owned(),
                        label: text("menu.text_size"),
                        options: vec![text("menu.text_standard"), text("menu.text_large")],
                        value: usize::from(self.hq.large_text),
                        default: 0,
                    },
                ],
            }],
            ..Default::default()
        });
    }

    /// Adopt game-specific choices only after the common settings transaction succeeds.
    pub(super) fn adopt_settings(&mut self) {
        if let Some(value) = menu::settings_choice(REDUCED_MOTION) {
            let reduced_motion = value == 1;
            if reduced_motion != self.hq.reduced_motion {
                self.hq.reduced_motion = reduced_motion;
                self.hq.transition = None;
            }
        }
        if let Some(value) = menu::settings_choice(LARGE_TEXT) {
            self.hq.large_text = value == 1;
        }

        macroquad_toolkit::ui::set_ui_text_scale(if self.hq.large_text { 1.15 } else { 1.0 });
        self.save_preferences();
        self.publish_settings();
    }
}
