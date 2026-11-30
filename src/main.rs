//! Tessera: a mosaic-studio block-placement puzzle game.

mod audio;
mod core;
mod dev;
mod fx;
mod input;
mod layout;
mod music;
// Touch, Android's density and its Back button come in Stage 13.
#[allow(dead_code)]
mod platform;
mod render;
mod save;
mod synth;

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

/// Saves the best score if this game has beaten the saved one.
fn save_best(save: &mut Save, game: &Game) {
    if game.best > save.best {
        save.best = game.best;
        let _ = save.store();
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let renderer = render::Renderer::new(render::Fonts {
        bold: load_ttf_font_from_bytes(BOLD_FONT).ok(),
        regular: load_ttf_font_from_bytes(REGULAR_FONT).ok(),
    });
    let mut save = Save::load(Save::new(platform::reduced_motion_default()));
    let mut shot = dev::Shot::from_env();
    // TESSERA_REDUCED_MOTION=1 or 0 overrides the saved setting for this run.
    let reduced = match std::env::var_os("TESSERA_REDUCED_MOTION") {
        Some(v) => v != "0",
        None => save.reduced_motion,
    };
    let mut fx = fx::Fx::new(reduced);
    let mut audio = audio::Audio::load(save.muted, save.music).await;
    let mut game = Game::new(dev::Shot::seed().unwrap_or_else(time_seed), save.best);
    let mut controls = Controls::new();

    // Let us save when the window is closed.
    prevent_quit();

    loop {
        let dt = get_frame_time().min(0.05);
        let layout = Layout::new(screen_width(), screen_height());
        controls.poll();
        let keys = controls.keys();
        if keys.quit || is_quit_requested() {
            save_best(&mut save, &game);
            break;
        }

        if keys.mute {
            audio.muted = !audio.muted;
            save.muted = audio.muted;
            let _ = save.store();
        }
        if keys.music {
            audio.music_on = !audio.music_on;
            save.music = audio.music_on;
            let _ = save.store();
        }
        if keys.motion {
            save.reduced_motion = !save.reduced_motion;
            fx.set_reduced(save.reduced_motion);
            let _ = save.store();
        }

        let live = !game.is_paused() && !game.is_over();
        let (actions, hand) = controls.drag(&layout, &game, live);
        for a in actions {
            game.apply(a);
        }
        for h in hand {
            audio.hand(&h);
            if let input::Hand::Returned { slot, from } = h {
                fx.glide(slot, from);
            }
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
                save_best(&mut save, &game);
            }
            fx.handle(&e);
            audio.handle(&e);
        }
        fx.update(dt, &game);
        audio.update_music(dt, audio::Audio::game_mix(&game));

        if let Some(s) = shot.as_mut() {
            s.play(&mut game);
        }
        renderer.draw(&game, &fx, &layout, controls.held());
        if shot.as_mut().is_some_and(|s| s.after_frame()) {
            break;
        }
        next_frame().await;
    }
}
