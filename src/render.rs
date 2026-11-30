//! Drawing. Plain shapes for now: the mortar bed, the tiles, the tray and the score.

use macroquad::prelude::*;

use crate::core::shape::GLAZES as GLAZE_COUNT;
use crate::core::{Game, Lines, Phase, Shape, SIZE, TRAY};
use crate::input::{snap, Held};
use crate::layout::Layout;

const MORTAR: Color = color_u8!(0xC9, 0xC6, 0xBC, 0xFF);
const BED: Color = color_u8!(0x3A, 0x3F, 0x44, 0xFF);
const SOCKET: Color = color_u8!(0x46, 0x4C, 0x52, 0xFF);
const INK: Color = color_u8!(0x2B, 0x2E, 0x31, 0xFF);

const GLAZES: [Color; GLAZE_COUNT] = [
    color_u8!(0xC0, 0x74, 0x5A, 0xFF),
    color_u8!(0x8F, 0xA8, 0x8A, 0xFF),
    color_u8!(0x5E, 0x9A, 0x98, 0xFF),
    color_u8!(0xC9, 0xA2, 0x4E, 0xFF),
    color_u8!(0x9A, 0x88, 0xB0, 0xFF),
    color_u8!(0x7A, 0x90, 0xB4, 0xFF),
    color_u8!(0xC4, 0x8A, 0x8A, 0xFF),
];

fn glaze(i: u8) -> Color {
    GLAZES[i as usize % GLAZES.len()]
}

fn tile(x: f32, y: f32, size: f32, color: Color) {
    let gap = size * 0.06;
    draw_rectangle(x + gap, y + gap, size - 2.0 * gap, size - 2.0 * gap, color);
}

fn shape_at(shape: &Shape, origin: Vec2, cell: f32, color: Color) {
    for (dx, dy) in shape.offsets() {
        tile(
            origin.x + dx as f32 * cell,
            origin.y + dy as f32 * cell,
            cell,
            color,
        );
    }
}

/// The bundled faces. macroquad's built-in font stands in for any that failed to load.
pub struct Fonts {
    pub bold: Option<Font>,
    pub regular: Option<Font>,
}

fn text(font: Option<&Font>, s: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font,
            font_size: size.round().max(1.0) as u16,
            color,
            ..Default::default()
        },
    );
}

fn width(font: Option<&Font>, s: &str, size: f32) -> f32 {
    measure_text(s, font, size.round().max(1.0) as u16, 1.0).width
}

pub fn draw(fonts: &Fonts, game: &Game, layout: &Layout, held: Option<&Held>) {
    let bold = fonts.bold.as_ref();
    let regular = fonts.regular.as_ref();
    clear_background(MORTAR);
    let l = layout;
    let b = l.board;
    draw_rectangle(
        b.x - l.cell * 0.1,
        b.y - l.cell * 0.1,
        b.w + l.cell * 0.2,
        b.h + l.cell * 0.2,
        BED,
    );

    // Where the carried piece would land, and the lines it would clear.
    let landing = held.and_then(|h| {
        let s = game.shape(h.slot)?;
        let (x, y) = snap(l, &game.board, s, h.origin())?;
        Some((s, x, y, game.board.would_clear(s, x, y)?))
    });
    let clearing = landing.map_or(Lines::default(), |(.., lines)| lines);
    let lit = clearing.mask();

    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = l.cell_pos(x as f32, y as f32);
            let on = lit >> (y * SIZE + x) & 1 == 1;
            match game.board.glaze(x, y) {
                Some(g) => {
                    let c = glaze(g);
                    tile(p.x, p.y, l.cell, if on { Color { a: 0.6, ..c } } else { c });
                }
                None => tile(
                    p.x,
                    p.y,
                    l.cell,
                    if on {
                        color_u8!(0x5A, 0x62, 0x68, 0xFF)
                    } else {
                        SOCKET
                    },
                ),
            }
        }
    }
    if let Some((s, x, y, _)) = landing {
        shape_at(
            s,
            l.cell_pos(x as f32, y as f32),
            l.cell,
            Color {
                a: 0.45,
                ..glaze(s.glaze)
            },
        );
    }

    // The tray.
    for slot in 0..TRAY {
        if held.is_some_and(|h| h.slot == slot) {
            continue;
        }
        let Some(s) = game.shape(slot) else { continue };
        let c = if game.playable(slot) {
            glaze(s.glaze)
        } else {
            Color {
                a: 0.35,
                ..glaze(s.glaze)
            }
        };
        shape_at(s, l.tray_origin(slot, s.width, s.height), l.tray_cell, c);
    }

    // The score.
    let h = l.hud;
    let big = l.cell * 0.7;
    let small = l.cell * 0.38;
    text(bold, &game.score.to_string(), h.x, h.y + big, big, INK);
    text(
        regular,
        &format!("Best {}", game.best),
        h.x,
        h.y + big + small * 1.3,
        small,
        INK,
    );
    if game.streak > 1 {
        text(
            regular,
            &format!("Combo x{}", game.streak),
            h.x,
            h.y + big + small * 2.6,
            small,
            INK,
        );
    }
    draw_rectangle_lines(l.pause.x, l.pause.y, l.pause.w, l.pause.h, 2.0, INK);
    text(
        bold,
        "II",
        l.pause.x + l.pause.w * 0.3,
        l.pause.y + l.pause.h * 0.7,
        l.pause.h * 0.6,
        INK,
    );

    // The carried piece, on top of everything.
    if let Some(h) = held {
        if let Some(s) = game.shape(h.slot) {
            shape_at(s, h.origin(), l.cell, glaze(s.glaze));
        }
    }

    let banner = match game.phase {
        Phase::Paused => Some("Paused"),
        Phase::Over(_) => Some("No room left. R to play again"),
        Phase::Playing => None,
    };
    if let Some(msg) = banner {
        draw_rectangle(0.0, 0.0, l.width, l.height, Color::new(0.0, 0.0, 0.0, 0.35));
        let size = l.cell * 0.5;
        let w = width(bold, msg, size);
        text(bold, msg, (l.width - w) / 2.0, l.height / 2.0, size, WHITE);
    }
}
