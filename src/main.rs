//! Occupational Hazard runtime entry point.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use occupational_hazard::game::Game;

fn window_conf() -> Conf {
    let mut config =
        capture::capture_window_conf("OCCUPATIONAL_HAZARD", "Occupational Hazard", 1920, 1080);
    // Start windowed so GameSettings can apply the saved native preference.
    // Captures stay deterministic and windowed.
    config.fullscreen = false;
    config.window_resizable = true;
    config
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;

    // The capture manifest selects deterministic title and gameplay scenes.
    if let Some(configs) = capture::CaptureConfig::all_from_env("OCCUPATIONAL_HAZARD") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| {
                game.update(dt);
                let action = game.draw();
                game.queue_action(action);
            })
            .await;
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
        let dt = get_frame_time().min(0.1);
        game.update(dt);
        let action = game.draw();
        game.queue_action(action);
        performance.draw(&[]);
        analytics.update(!game.in_title && !game.settings_open && !game.victory);
        #[cfg(target_os = "windows")]
        if game.exit_requested {
            return;
        }
        next_frame().await;
    }
}
