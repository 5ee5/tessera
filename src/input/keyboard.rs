//! Keyboard shortcuts. The game itself is played with the mouse (or a finger); the keys only
//! work the screens and settings.

use macroquad::prelude::{is_key_pressed, KeyCode};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub pause: bool,
    pub restart: bool,
    pub mute: bool,
    pub music: bool,
    pub motion: bool,
    pub start: bool,
    pub quit: bool,
    /// Android's Back button.
    pub back: bool,
}

pub fn poll() -> Keys {
    let any = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_pressed(k));
    Keys {
        pause: any(&[KeyCode::Escape, KeyCode::P]),
        restart: any(&[KeyCode::R]),
        mute: any(&[KeyCode::M]),
        music: any(&[KeyCode::N]),
        motion: any(&[KeyCode::F]),
        start: any(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]),
        quit: any(&[KeyCode::Q]),
        back: any(&[KeyCode::Back]),
    }
}
