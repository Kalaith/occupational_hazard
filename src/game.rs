//! Runtime ownership and coordination between input, state, and presentation.

mod actions;
mod capture;
mod input;

use crate::{
    contracts::{self, Contract},
    simulation::Guild,
    ui::{self, UiAction},
};
use macroquad::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use macroquad::window::set_fullscreen;
use macroquad_toolkit::{
    assets::AssetManager,
    persistence,
    settings::{GameSettings, SETTINGS_KEY},
};

const GAME_NAME: &str = "occupational_hazard";

fn load_preferences() -> ((bool, bool), Option<String>) {
    if !persistence::slot_exists("occupational_hazard", "preferences") {
        return ((false, false), None);
    }
    match persistence::load_from_slot::<(bool, bool)>("occupational_hazard", "preferences") {
        Ok(preferences) => (preferences, None),
        Err(error) => {
            eprintln!("Preferences could not be loaded: {error}");
            (
                (false, false),
                Some(format!("Preferences could not be loaded: {error}")),
            )
        }
    }
}

fn load_window_settings(capture: bool) -> (GameSettings, Option<String>) {
    let defaults = GameSettings {
        fullscreen: !capture && !cfg!(target_arch = "wasm32"),
        ..Default::default()
    };
    if capture {
        return (defaults, None);
    }
    if !persistence::slot_exists(GAME_NAME, SETTINGS_KEY) {
        return (defaults, None);
    }
    match GameSettings::load_with_defaults(GAME_NAME, &defaults) {
        Ok(settings) => (settings, None),
        Err(error) => {
            eprintln!("Display settings could not be loaded: {error}");
            (
                defaults,
                Some(format!("Display settings could not be loaded: {error}")),
            )
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedbackSeverity {
    Info,
    Error,
}

pub struct Feedback {
    pub message: String,
    pub severity: FeedbackSeverity,
    remaining: Option<f32>,
}

impl Default for Feedback {
    fn default() -> Self {
        Self {
            message: String::new(),
            severity: FeedbackSeverity::Info,
            remaining: None,
        }
    }
}

impl Feedback {
    pub fn info(&mut self, message: impl Into<String>) {
        self.message = message.into();
        self.severity = FeedbackSeverity::Info;
        self.remaining = Some(4.0);
    }

    pub fn error(&mut self, message: impl Into<String>) {
        self.message = message.into();
        self.severity = FeedbackSeverity::Error;
        self.remaining = None;
    }

    pub fn clear_info(&mut self) {
        if self.severity == FeedbackSeverity::Info {
            self.dismiss();
        }
    }

    pub fn dismiss(&mut self) {
        self.message.clear();
        self.remaining = None;
    }

    pub fn is_error(&self) -> bool {
        !self.message.is_empty() && self.severity == FeedbackSeverity::Error
    }

    pub fn tick(&mut self, dt: f32) {
        if let Some(remaining) = &mut self.remaining {
            *remaining -= dt;
            if *remaining <= 0.0 {
                self.dismiss();
            }
        }
    }
}

pub struct Game {
    pub hq: crate::headquarters::Headquarters,
    #[cfg(target_os = "windows")]
    pub exit_requested: bool,
    pub in_title: bool,
    pub settings_open: bool,
    pub guild: Guild,
    pub contracts: Vec<Contract>,
    pub assets: AssetManager,
    pub selected: usize,
    pub party: Vec<usize>,
    pub tab: usize,
    pub dossier: usize,
    pub report: usize,
    pub report_detail: bool,
    pub report_page: usize,
    pub board_page: usize,
    pub feedback: Feedback,
    pub window_settings: GameSettings,
    pub fullscreen_active: bool,
    pub has_save: bool,
    pub confirm_new: bool,
    pub victory: bool,
    pub month_open: bool,
    pub review_details: bool,
    pub confirm_day: bool,
    pub help_page: Option<usize>,
    capture: bool,
    pending: Option<UiAction>,
}

impl Game {
    pub async fn new() -> Self {
        let mut assets = AssetManager::new();
        assets.set_default_filter(FilterMode::Linear);
        let manifest =
            crate::data::TextureManifest::load().expect("Required texture manifest must be valid");
        for entry in &manifest.entries {
            let result = if let Some(chroma) = &entry.chroma_key {
                assets
                    .load_texture_keyed(
                        &entry.key,
                        &entry.path,
                        chroma.color,
                        chroma.tolerance,
                        chroma.feather,
                    )
                    .await
            } else {
                assets.load_texture(&entry.key, &entry.path).await
            };
            result.unwrap_or_else(|error| {
                panic!(
                    "Required texture '{}' from '{}': {error}",
                    entry.key, entry.path
                )
            });
        }
        let (preferences, preference_notice) = load_preferences();
        let capture_mode = macroquad_toolkit::capture::capture_requested("OCCUPATIONAL_HAZARD");
        let (window_settings, settings_notice) = load_window_settings(capture_mode);
        let fullscreen_active =
            !capture_mode && !cfg!(target_arch = "wasm32") && window_settings.fullscreen;
        #[cfg(not(target_arch = "wasm32"))]
        if !capture_mode {
            set_fullscreen(fullscreen_active);
        }
        macroquad_toolkit::ui::set_ui_text_scale(if preferences.1 { 1.15 } else { 1.0 });
        Self {
            hq: crate::headquarters::Headquarters {
                reduced_motion: preferences.0,
                large_text: preferences.1,
                ..Default::default()
            },
            #[cfg(target_os = "windows")]
            exit_requested: false,
            in_title: true,
            settings_open: false,
            guild: Guild::new(),
            contracts: contracts::load().expect("Required guild contracts"),
            assets,
            selected: 0,
            party: vec![],
            tab: 0,
            dossier: 0,
            report: 0,
            report_detail: false,
            report_page: 0,
            board_page: 0,
            feedback: {
                let mut feedback = Feedback::default();
                if let Some(notice) = preference_notice.or(settings_notice) {
                    feedback.error(notice);
                }
                feedback
            },
            window_settings,
            fullscreen_active,
            has_save: persistence::slot_exists("occupational_hazard", "guild"),
            confirm_new: false,
            victory: false,
            month_open: false,
            review_details: false,
            confirm_day: false,
            help_page: None,
            capture: capture_mode,
            pending: None,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.feedback.tick(dt);
        input::capture(self);
        actions::update(self, dt);
    }

    pub fn draw(&self) -> Option<UiAction> {
        let action = ui::draw(self);
        if self.hq.dragged {
            None
        } else {
            action
        }
    }

    pub fn queue_action(&mut self, action: Option<UiAction>) {
        self.pending = action;
    }

    pub fn lesson(&self) -> Option<crate::tutorial::Lesson> {
        self.guild.lesson(!self.party.is_empty())
    }

    pub fn begin_capture_scene(&mut self, scene_name: &str) {
        capture::begin(self, scene_name);
    }
}
