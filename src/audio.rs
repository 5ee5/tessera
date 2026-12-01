//! Plays the synthesized sound effects in response to game events and the piece in hand,
//! and mixes the music's stems for the state of the game.

use std::collections::HashMap;

use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};

use crate::core::{Event, Game};
use crate::input::Hand;
use crate::music::{self, Stem};
use crate::synth::{self, Sfx, COMBO_STEPS};

/// Music sits under the effects.
const MUSIC_VOLUME: f32 = 0.5;
/// How fast stems fade toward their target volume, per second.
const FADE_RATE: f32 = 1.2;

pub struct Audio {
    sounds: HashMap<Sfx, Sound>,
    combo: Vec<Sound>,
    stems: Vec<Sound>,
    stem_volume: [f32; 4],
    music_started: bool,
    pub muted: bool,
    pub music_on: bool,
}

impl Audio {
    /// Synthesizes and uploads every effect. A sound that fails is skipped, never fatal.
    pub async fn load(muted: bool, music_on: bool) -> Self {
        let mut sounds = HashMap::new();
        for sfx in Sfx::ALL {
            if let Ok(s) = load_sound_from_bytes(&synth::to_wav(&synth::render(sfx))).await {
                sounds.insert(sfx, s);
            }
        }
        let mut combo = Vec::new();
        for step in 0..COMBO_STEPS {
            if let Ok(s) = load_sound_from_bytes(&synth::to_wav(&synth::combo_ping(step))).await {
                combo.push(s);
            }
        }
        let mut stems = Vec::new();
        for stem in Stem::ALL {
            match load_sound_from_bytes(&synth::to_wav(&music::render(stem))).await {
                Ok(s) => stems.push(s),
                Err(_) => {
                    // The stems must stay in step, so a missing one drops the music.
                    stems.clear();
                    break;
                }
            }
        }
        Self {
            sounds,
            combo,
            stems,
            stem_volume: [0.0; 4],
            music_started: false,
            muted,
            music_on,
        }
    }

    /// Starts every stem on the same frame, silent, from the top.
    fn start_music(&mut self) {
        for s in &self.stems {
            stop_sound(s);
        }
        for (s, v) in self.stems.iter().zip(&mut self.stem_volume) {
            *v = 0.0;
            play_sound(
                s,
                PlaySoundParams {
                    looped: true,
                    volume: 0.0,
                },
            );
        }
        self.music_started = true;
    }

    /// Fades each stem toward `target` (in `Stem::ALL` order). Call every frame.
    pub fn update_music(&mut self, dt: f32, mut target: [f32; 4]) {
        if self.stems.is_empty() {
            return;
        }
        if !self.music_started {
            self.start_music();
        }
        if self.muted || !self.music_on {
            target = [0.0; 4];
        }
        let step = FADE_RATE * dt;
        for (i, s) in self.stems.iter().enumerate() {
            let cur = self.stem_volume[i];
            let next = if cur < target[i] {
                (cur + step).min(target[i])
            } else {
                (cur - step).max(target[i])
            };
            if next != cur {
                self.stem_volume[i] = next;
                set_sound_volume(s, next * MUSIC_VOLUME);
            }
        }
    }

    /// The mix for a game under way.
    pub fn game_mix(game: &Game) -> [f32; 4] {
        music::target_mix(
            game.score,
            game.combo.streak,
            game.is_paused(),
            game.is_over(),
        )
    }

    fn play_sound(&self, s: &Sound, volume: f32) {
        if !self.muted {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }

    pub fn play(&self, sfx: Sfx, volume: f32) {
        if let Some(s) = self.sounds.get(&sfx) {
            self.play_sound(s, volume);
        }
    }

    /// The piece in hand: picked up, or sent back.
    pub fn hand(&self, hand: &Hand) {
        match hand {
            Hand::Picked { .. } => self.play(Sfx::Pick, 0.7),
            Hand::Returned { .. } => self.play(Sfx::Reject, 0.7),
            // The game's Placed event has the sound.
            Hand::Placed => {}
        }
    }

    pub fn handle(&mut self, event: &Event) {
        if *event == Event::Restarted && !self.stems.is_empty() {
            // A new panel, the song from the top.
            self.start_music();
        }
        match *event {
            Event::Placed { .. } => self.play(Sfx::Place, 0.8),
            Event::Rejected { .. } => self.play(Sfx::Reject, 0.7),
            Event::Cleared {
                lines,
                streak,
                clean,
                gilt,
                ..
            } => {
                // A clean bed rings the biggest chime, whatever the lines.
                let chime = if clean {
                    Sfx::ClearBig
                } else {
                    Sfx::clear(lines.count())
                };
                self.play(chime, 0.85);
                if gilt != 0 {
                    self.play(Sfx::Gild, 0.7);
                }
                if streak > 1 {
                    let i = (streak as usize - 2).min(self.combo.len().saturating_sub(1));
                    if let Some(s) = self.combo.get(i) {
                        self.play_sound(s, 0.8);
                    }
                }
            }
            Event::NewBest => self.play(Sfx::NewBest, 0.7),
            Event::GameOver => self.play(Sfx::GameOver, 0.9),
            Event::Paused(true) => self.play(Sfx::Pause, 0.6),
            Event::Paused(false) => self.play(Sfx::Resume, 0.6),
            Event::Restarted => self.play(Sfx::Start, 0.6),
            Event::Dealt(_) | Event::StreakEnded(_) => {}
        }
    }
}
