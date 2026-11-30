//! Tessera: a mosaic-studio block-placement puzzle game.

mod core;
mod dev;
mod input;
mod layout;
// Touch, Android's density and its Back button come in Stage 13.
#[allow(dead_code)]
mod platform;
mod render;
mod save;

use macroquad::miniquad::conf::{LinuxBackend, Platform};
use macroquad::prelude::*;

use crate::core::{Action, Event, Game};
use crate::input::Controls;
use crate::layout::Layout;
use crate::save::Save;

/// Alegreya Sans, under the SIL Open Font License (see assets/fonts/README.md).
const BOLD_FONT: &[u8] = include_bytes!("../assets/fonts/AlegreyaSans-Bold.ttf");
const REGULAR_FONT: &[u8] = include_bytes!("../assets/fonts/AlegreyaSans-Regular.ttf");

fn window_conf() -> Conf {
    let (window_width, window_height) = dev::Shot::window().unwrap_or((1000, 760));
    Conf {
        window_title: "Tessera".to_owned(),
        window_width,
        window_height,
        high_dpi: true,
        sample_count: 4,
        window_resizable: true,
        platform: Platform {
            linux_backend: LinuxBackend::X11WithWaylandFallback,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn time_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5eed)
}

#[macroquad::main(window_conf)]
async fn main() {
    let renderer = render::Renderer::new(render::Fonts {
        bold: load_ttf_font_from_bytes(BOLD_FONT).ok(),
        regular: load_ttf_font_from_bytes(REGULAR_FONT).ok(),
    });
    let mut save = Save::load(Save::new(platform::reduced_motion_default()));
    let mut shot = dev::Shot::from_env();
    let mut game = Game::new(dev::Shot::seed().unwrap_or_else(time_seed), save.best);
    let mut controls = Controls::new();

    // Let us save when the window is closed.
    prevent_quit();
    let mut save_best = |game: &Game| {
        if game.best > save.best {
            save.best = game.best;
            let _ = save.store();
        }
    };

    loop {
        let dt = get_frame_time().min(0.05);
        let layout = Layout::new(screen_width(), screen_height());
        controls.poll();
        let keys = controls.keys();
        if keys.quit || is_quit_requested() {
            save_best(&game);
            break;
        }

        let live = !game.is_paused() && !game.is_over();
        let (actions, _drops) = controls.drag(&layout, &game, live);
        for a in actions {
            game.apply(a);
        }
        if keys.pause || controls.clicked_in(layout.pause) {
            game.apply(Action::TogglePause);
        }
        if keys.restart && (game.is_paused() || game.is_over()) {
            game.apply(Action::Restart);
        }
        game.update(dt);
        for e in game.take_events() {
            if matches!(e, Event::GameOver | Event::Restarted) {
                save_best(&game);
            }
        }

        if let Some(s) = shot.as_mut() {
            s.play(&mut game);
        }
        renderer.draw(&game, &layout, controls.held());
        if shot.as_mut().is_some_and(|s| s.after_frame()) {
            break;
        }
        next_frame().await;
    }
}
