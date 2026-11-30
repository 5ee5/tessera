//! Plays the synthesized sound effects in response to game events and the piece in hand.

use std::collections::HashMap;

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};

use crate::core::Event;
use crate::input::Hand;
use crate::synth::{self, Sfx, COMBO_STEPS};

pub struct Audio {
    sounds: HashMap<Sfx, Sound>,
    combo: Vec<Sound>,
    pub muted: bool,
}

impl Audio {
    /// Synthesizes and uploads every effect. A sound that fails is skipped, never fatal.
    pub async fn load(muted: bool) -> Self {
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
        Self {
            sounds,
            combo,
            muted,
        }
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

    pub fn handle(&self, event: &Event) {
        match *event {
            Event::Placed { .. } => self.play(Sfx::Place, 0.8),
            Event::Rejected { .. } => self.play(Sfx::Reject, 0.7),
            Event::Cleared { lines, streak, .. } => {
                self.play(Sfx::clear(lines.count()), 0.85);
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
