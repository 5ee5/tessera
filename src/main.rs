//! Tessera: a mosaic-studio block-placement puzzle game.

mod audio;
mod core;
mod dev;
mod fx;
mod haptics;
mod input;
mod layout;
mod music;
mod platform;
mod render;
mod save;
mod synth;
mod theme;

use macroquad::miniquad::conf::{LinuxBackend, Platform};
use macroquad::prelude::*;

use crate::core::{Action, Event, Game, Phase};
use crate::input::Controls;
use crate::layout::{Button, Layout};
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
    let mut haptics = haptics::Haptics::new(save.vibrate);
    let touch = platform::is_touch_device();
    let mut game = Game::new(dev::Shot::seed().unwrap_or_else(time_seed), save.best);
    let mut controls = Controls::new();
    // The title screen's clock; `None` once a game is under way.
    let mut title: Option<f32> = Some(0.0);
    // The best when this game began, so the results can say when it was beaten.
    let mut best_before = save.best;
    let button_h = 48.0 * platform::touch_px_per_dp();

    // Let us save when the window is closed.
    prevent_quit();

    loop {
        let dt = get_frame_time().min(0.05);
        let layout = Layout::new(screen_width(), screen_height());
        controls.poll();
        let mut keys = controls.keys();
        // Android's Back leaves from the title screen; in a game it does what Esc does.
        let back_out = title.is_some() && keys.back && platform::leave();
        keys.pause |= keys.back;
        if keys.quit || is_quit_requested() || back_out {
            save_best(&mut save, &game);
            break;
        }

        if let Some(t) = title.as_mut() {
            *t += dt;
            // The click that starts is consumed here; play begins next frame.
            controls.drag(&layout, &game, false);
            if *t > 0.3 && (keys.start || controls.clicked()) {
                title = None;
                audio.play(synth::Sfx::Start, 0.6);
            }
            audio.update_music(dt, music::TITLE_MIX);
        } else {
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
            let paused = game.is_paused();
            let clicked = |b: Button| {
                layout
                    .pause_buttons(button_h, touch)
                    .iter()
                    .any(|&(x, r)| x == b && controls.clicked_in(r))
            };
            // Switched away from mid-game: be paused on the way back.
            let away = controls.went_away() && !paused && !game.is_over();
            if !game.is_over() && (keys.pause || controls.clicked_in(layout.pause))
                || paused && clicked(Button::Resume)
                || away
            {
                game.apply(Action::TogglePause);
            }
            if paused && (keys.restart || clicked(Button::Restart)) {
                game.apply(Action::Restart);
            }
            if let Phase::Over(t) = game.phase {
                let again = (t >= render::RESULTS_DELAY
                    && controls.clicked_in(layout.results_button(button_h)))
                    || keys.restart
                    || keys.start;
                if again {
                    game.apply(Action::Restart);
                } else if keys.pause {
                    // Esc from the results goes back to the title, with a fresh game.
                    game.apply(Action::Restart);
                    title = Some(render::TITLE_LAND);
                }
            }
            game.update(dt);
            audio.update_music(dt, audio::Audio::game_mix(&game));
        }
        // Settings, from keys anywhere or the pause screen's buttons. After `drag`, which
        // is what turns this frame's press and release into a click.
        let tapped = |b: Button| {
            game.is_paused()
                && layout
                    .pause_buttons(button_h, touch)
                    .iter()
                    .any(|&(x, r)| x == b && controls.clicked_in(r))
        };
        let (sound, music, motion, vibrate) = (
            keys.mute || tapped(Button::Sound),
            keys.music || tapped(Button::Music),
            keys.motion || tapped(Button::Motion),
            tapped(Button::Vibrate),
        );
        if sound {
            audio.muted = !audio.muted;
            save.muted = audio.muted;
        }
        if music {
            audio.music_on = !audio.music_on;
            save.music = audio.music_on;
        }
        if motion {
            save.reduced_motion = !save.reduced_motion;
            fx.set_reduced(save.reduced_motion);
        }
        if vibrate {
            haptics.on = !haptics.on;
            save.vibrate = haptics.on;
            // A buzz to show it's on.
            haptics.queue(haptics::Buzz::Click);
        }
        if sound || music || motion || vibrate {
            let _ = save.store();
        }

        for e in game.take_events() {
            if matches!(e, Event::GameOver | Event::Restarted) {
                save_best(&mut save, &game);
            }
            if e == Event::Restarted {
                best_before = save.best;
            }
            fx.handle(&e);
            audio.handle(&e);
            haptics.handle(&e);
        }
        haptics.flush();
        fx.update(dt, &game);
        if fx.take_theme_change() {
            audio.play(synth::Sfx::Theme, 0.75);
        }

        if let Some(s) = shot.as_mut() {
            if s.play(&mut game) {
                title = None;
            }
        }
        let view = render::View {
            title,
            muted: audio.muted,
            music: audio.music_on,
            reduced: fx.reduced,
            vibrate: haptics.on,
            touch,
            button_h,
            best_before,
        };
        theme::set(fx.palette());
        renderer.draw(&game, &fx, &layout, controls.held(), &view);
        if shot.as_mut().is_some_and(|s| s.after_frame()) {
            break;
        }
        next_frame().await;
    }
}
