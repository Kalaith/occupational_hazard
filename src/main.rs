//! Occupational Hazard runtime entry point.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::menu::{self, PauseAction};
use macroquad_toolkit::settings::{GameSettings, SettingsFeatures};
use occupational_hazard::game::Game;

fn window_conf() -> Conf {
    let mut config =
        capture::capture_window_conf("OCCUPATIONAL_HAZARD", "Occupational Hazard", 1920, 1080);
    // Start windowed so the shared settings apply the saved preference.
    config.fullscreen = false;
    config.window_resizable = true;
    config
}

#[macroquad::main(window_conf)]
async fn main() {
    let capture_mode = capture::capture_requested("OCCUPATIONAL_HAZARD");
    menu::install_with_defaults(
        "occupational_hazard",
        SettingsFeatures {
            fullscreen: true,
            ..Default::default()
        },
        GameSettings {
            fullscreen: !cfg!(target_arch = "wasm32"),
            ..Default::default()
        },
    );
    if capture_mode {
        set_fullscreen(false);
    }
    menu::set_settings_page(PauseAction {
        id: "options",
        label: "Accessibility",
    });
    menu::set_pause_actions(&[
        PauseAction {
            id: "save",
            label: "Save Guild",
        },
        PauseAction {
            id: "help",
            label: "Help",
        },
    ]);
    let mut game = Game::new().await;

    // The capture manifest selects deterministic title and gameplay scenes.
    if let Some(configs) = capture::CaptureConfig::all_from_env("OCCUPATIONAL_HAZARD") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| frame(&mut game, dt)).await;
        }
        return;
    }

    let mut performance = macroquad_toolkit::debug::DebugOverlay::new();
    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        // Developer-only measurement; no gameplay action depends on this key.
        performance.record_frame(get_frame_time());
        if is_key_pressed(KeyCode::F3) {
            performance.toggle();
        }
        frame(&mut game, get_frame_time().min(0.1));
        performance.draw(&[]);
        analytics.update(!game.in_title && !game.options_open && !game.victory && !menu::is_open());
        next_frame().await;
    }
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game, dt: f32) {
    menu::set_in_game(!game.in_title);
    if menu::begin_frame() {
        game.update(dt);
        let action = game.draw();
        game.queue_action(action);
        menu::end_frame();
    }
    while let Some(event) = menu::take_event() {
        game.handle_menu(event);
    }
}
