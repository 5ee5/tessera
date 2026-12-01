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
mod progress;
mod render;
mod save;
mod synth;
mod theme;

use macroquad::miniquad::conf::{LinuxBackend, Platform};
use macroquad::prelude::*;

use crate::core::game::Move;
use crate::core::{Action, Event, Game, Phase};
use crate::input::Controls;
use crate::layout::{Button, Layout, MenuItem};
use crate::progress::Studio;
use crate::render::Menu;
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

/// Seconds since 1970, for dating the gallery's mosaics.
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// About how long watching a replay takes, in seconds.
const WATCH_TIME: f32 = 40.0;
/// Seconds between a replay's moves: at most the slowest, and never under the fastest.
const WATCH_SLOWEST: f32 = 0.45;
const WATCH_FASTEST: f32 = 0.25;

/// Seconds between moves for a replay of `moves` moves: short games at an easy pace, long
/// ones quicker, so watching takes about `WATCH_TIME` but stays easy to follow.
fn watch_step(moves: usize) -> f32 {
    (WATCH_TIME / moves.max(1) as f32).clamp(WATCH_FASTEST, WATCH_SLOWEST)
}

/// The best game, being played back move by move.
struct Watch {
    game: Game,
    moves: Vec<Move>,
    next: usize,
    clock: f32,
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
    let mut studio = Studio::load();
    studio.adopt_best(save.best);
    fx.set_home(studio.progress.home, 0);
    let mut game = Game::new(dev::Shot::seed().unwrap_or_else(time_seed), save.best);
    // The title's menu screen, if one is open, and the replay being watched, if any.
    let mut menu: Option<Menu> = None;
    let mut watch: Option<Watch> = None;
    let mut controls = Controls::new();
    // The title screen's clock; `None` once a game is under way.
    let mut title: Option<f32> = Some(0.0);
    // The best when this game began, so the results can say when it was beaten.
    let mut best_before = save.best;
    let button_h = 48.0 * platform::touch_px_per_dp();
    match dev::Shot::menu().as_deref() {
        Some("gallery") => menu = Some(Menu::Gallery),
        Some("themes") => menu = Some(Menu::Themes),
        Some("stats") => menu = Some(Menu::Stats),
        Some("watch") => {
            if let Some(r) = &studio.replay {
                watch = Some(Watch {
                    game: Game::new(r.seed, 0),
                    moves: r.moves.clone(),
                    next: 0,
                    clock: 0.0,
                });
                title = None;
            }
        }
        _ => {}
    }

    // Let us save when the window is closed.
    prevent_quit();

    loop {
        let dt = get_frame_time().min(0.05);
        let layout = Layout::new(screen_width(), screen_height());
        controls.poll();
        let mut keys = controls.keys();
        // Android's Back leaves from the title screen; elsewhere it does what Esc does.
        let back_out = title.is_some() && menu.is_none() && keys.back && platform::leave();
        keys.pause |= keys.back;
        if keys.quit || is_quit_requested() || back_out {
            save_best(&mut save, &game);
            break;
        }

        if let Some(w) = watch.as_mut() {
            // Watching: a tap, Esc or Back stops it, and back to the title.
            controls.drag(&layout, &w.game, false);
            if keys.pause || keys.start || controls.clicked() {
                watch = None;
                fx.handle(&Event::Restarted);
                title = Some(render::TITLE_LAND);
                audio.play(synth::Sfx::Pause, 0.6);
            } else {
                w.clock += dt;
                let step = watch_step(w.moves.len());
                while w.clock >= step && w.next < w.moves.len() && !w.game.is_over() {
                    let m = w.moves[w.next];
                    w.game
                        .try_place(m.slot as usize, i32::from(m.x), i32::from(m.y));
                    w.next += 1;
                    w.clock -= step;
                }
                w.game.update(dt);
                audio.update_music(dt, audio::Audio::game_mix(&w.game));
            }
        } else if let Some(t) = title.as_mut() {
            *t += dt;
            // The click that starts is consumed here; play begins next frame.
            controls.drag(&layout, &game, false);
            if let Some(m) = menu {
                if keys.pause || controls.clicked_in(layout.menu_back(button_h)) {
                    menu = None;
                    audio.play(synth::Sfx::Pause, 0.6);
                } else if m == Menu::Themes {
                    let swatches = layout.theme_swatches(button_h);
                    let tapped = swatches.iter().position(|&r| controls.clicked_in(r));
                    if let Some(i) = tapped.filter(|&i| studio.progress.unlocked(i)) {
                        studio.set_home(i);
                        fx.set_home(i, 0);
                        audio.play(synth::Sfx::Resume, 0.6);
                    }
                }
            } else if *t > 0.3 {
                let hit = |item: MenuItem| {
                    layout
                        .title_buttons(button_h)
                        .iter()
                        .any(|&(i, r)| i == item && controls.clicked_in(r))
                };
                if keys.start || hit(MenuItem::Play) {
                    title = None;
                    audio.play(synth::Sfx::Start, 0.6);
                } else if hit(MenuItem::Watch) {
                    if let Some(r) = &studio.replay {
                        watch = Some(Watch {
                            game: Game::new(r.seed, 0),
                            moves: r.moves.clone(),
                            next: 0,
                            clock: 0.0,
                        });
                        fx.handle(&Event::Restarted);
                        title = None;
                        audio.play(synth::Sfx::Start, 0.6);
                    }
                } else {
                    let opened = [
                        (MenuItem::Gallery, Menu::Gallery),
                        (MenuItem::Themes, Menu::Themes),
                        (MenuItem::Stats, Menu::Stats),
                    ]
                    .into_iter()
                    .find(|&(item, _)| hit(item));
                    if let Some((_, m)) = opened {
                        menu = Some(m);
                        audio.play(synth::Sfx::Resume, 0.6);
                    }
                }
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

        let watching = watch.is_some();
        let events = match watch.as_mut() {
            Some(w) => w.game.take_events(),
            None => game.take_events(),
        };
        for e in events {
            // A replay is only watched: it counts for nothing.
            if !watching {
                if matches!(e, Event::GameOver | Event::Restarted) {
                    save_best(&mut save, &game);
                }
                if e == Event::GameOver {
                    let reached = theme::in_play(studio.progress.home, game.score);
                    studio.finish(&game, reached, now());
                }
                if e == Event::Restarted {
                    best_before = save.best;
                }
            }
            fx.handle(&e);
            audio.handle(&e);
            haptics.handle(&e);
        }
        haptics.flush();
        let shown = watch.as_ref().map_or(&game, |w| &w.game);
        fx.update(dt, shown);
        if fx.take_theme_change() {
            audio.play(synth::Sfx::Theme, 0.75);
        }

        if let Some(s) = shot.as_mut() {
            if s.play(&mut game) {
                title = None;
            }
        }
        let view = render::View {
            menu: menu.filter(|_| title.is_some()),
            watching: watch.is_some(),
            studio: &studio,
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
        let shown = watch.as_ref().map_or(&game, |w| &w.game);
        renderer.draw(shown, &fx, &layout, controls.held(), &view);
        if shot.as_mut().is_some_and(|s| s.after_frame()) {
            break;
        }
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_replays_play_quicker_within_limits() {
        assert_eq!(watch_step(10), WATCH_SLOWEST);
        assert_eq!(watch_step(0), WATCH_SLOWEST);
        let mid = watch_step(120);
        assert!(mid < WATCH_SLOWEST && mid > WATCH_FASTEST);
        assert!((mid * 120.0 - WATCH_TIME).abs() < 0.01);
        assert_eq!(watch_step(1000), WATCH_FASTEST);
    }
}
