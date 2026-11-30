//! Tessera: a mosaic-studio block-placement puzzle game.

// The window starts using the core in Stage 6.
#[allow(dead_code, unused_imports)]
mod core;
#[allow(dead_code)]
mod platform;
#[allow(dead_code)]
mod save;

use macroquad::miniquad::conf::{LinuxBackend, Platform};
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Tessera".to_owned(),
        window_width: 1000,
        window_height: 760,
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

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        if is_key_pressed(KeyCode::Q) {
            break;
        }
        clear_background(Color::from_rgba(0xC9, 0xC6, 0xBC, 0xFF));
        next_frame().await;
    }
}
