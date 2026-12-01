//! The studio's themes: eight palettes the panel moves through as the score climbs, each
//! from a score milestone. A theme is unlocked once a game has reached it, and a game can
//! start in any unlocked one (its "home"): it still moves on from there as the score
//! passes later milestones.
//!
//! The palette being drawn with is kept here for `render.rs` to read. While the studio
//! moves to a new theme the two are blended, so the change washes over in a moment.

use std::cell::Cell;

use macroquad::color::Color;
use macroquad::prelude::color_u8;

use crate::core::shape::GLAZES;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The studio wall.
    pub plaster: Color,
    /// Recesses in the plaster: the tray wells, the pause button.
    pub plaster_shade: Color,
    /// The setting bed, grout.
    pub bed: Color,
    /// An empty socket in the bed, a shade off it.
    pub socket: Color,
    /// Text and marks on the plaster.
    pub ink: Color,
    /// Text and marks on the bed.
    pub chalk: Color,
    /// Text on a glazed tile: the primary button and the title's letters.
    pub on_glaze: Color,
    /// The frame of small tiles around the bed, two tones alternating.
    pub border: [Color; 2],
    /// The tile glazes, in `core::shape` order.
    pub glazes: [Color; GLAZES],
}

pub struct Theme {
    pub name: &'static str,
    /// The score from which the studio is in this theme.
    pub from: u32,
    pub palette: Palette,
}

/// In order of their milestones.
pub const THEMES: [Theme; 8] = [
    Theme {
        name: "Studio",
        from: 0,
        palette: Palette {
            plaster: color_u8!(0xCB, 0xC7, 0xBB, 0xFF),
            plaster_shade: color_u8!(0xBC, 0xB7, 0xA9, 0xFF),
            bed: color_u8!(0x3A, 0x3F, 0x44, 0xFF),
            socket: color_u8!(0x44, 0x4A, 0x50, 0xFF),
            ink: color_u8!(0x2B, 0x2E, 0x31, 0xFF),
            chalk: color_u8!(0xEE, 0xEB, 0xE2, 0xFF),
            on_glaze: color_u8!(0x2B, 0x2E, 0x31, 0xFF),
            border: [
                color_u8!(0xA9, 0x8F, 0x76, 0xFF),
                color_u8!(0x8E, 0x93, 0x8A, 0xFF),
            ],
            // Terracotta, sage, teal, ochre, lavender, slate blue, rose.
            glazes: [
                color_u8!(0xC8, 0x7A, 0x5E, 0xFF),
                color_u8!(0x93, 0xAD, 0x8C, 0xFF),
                color_u8!(0x67, 0xA3, 0xA0, 0xFF),
                color_u8!(0xCF, 0xA8, 0x55, 0xFF),
                color_u8!(0xA7, 0x95, 0xC0, 0xFF),
                color_u8!(0x86, 0x9C, 0xC0, 0xFF),
                color_u8!(0xCD, 0x94, 0x92, 0xFF),
            ],
        },
    },
    Theme {
        name: "Garden",
        from: 5_000,
        palette: Palette {
            plaster: color_u8!(0xDA, 0xCC, 0xB0, 0xFF),
            plaster_shade: color_u8!(0xCB, 0xBB, 0x9B, 0xFF),
            bed: color_u8!(0x2F, 0x35, 0x28, 0xFF),
            socket: color_u8!(0x3A, 0x41, 0x32, 0xFF),
            ink: color_u8!(0x2A, 0x26, 0x1F, 0xFF),
            chalk: color_u8!(0xF1, 0xEC, 0xDF, 0xFF),
            on_glaze: color_u8!(0x2A, 0x26, 0x1F, 0xFF),
            border: [
                color_u8!(0xB0, 0x6E, 0x4F, 0xFF),
                color_u8!(0x7B, 0x88, 0x5B, 0xFF),
            ],
            // Clay pot, leaf, pond, marigold, lilac, sky, rosehip.
            glazes: [
                color_u8!(0xD2, 0x84, 0x5E, 0xFF),
                color_u8!(0x8F, 0xB8, 0x6E, 0xFF),
                color_u8!(0x6C, 0xB0, 0x9C, 0xFF),
                color_u8!(0xE2, 0xB2, 0x4A, 0xFF),
                color_u8!(0xB7, 0x9C, 0xCB, 0xFF),
                color_u8!(0x90, 0xB2, 0xD8, 0xFF),
                color_u8!(0xDE, 0x9B, 0x93, 0xFF),
            ],
        },
    },
    Theme {
        name: "Terrazzo",
        from: 10_000,
        palette: Palette {
            plaster: color_u8!(0xE6, 0xDE, 0xD0, 0xFF),
            plaster_shade: color_u8!(0xD8, 0xCE, 0xBC, 0xFF),
            bed: color_u8!(0x3B, 0x35, 0x30, 0xFF),
            socket: color_u8!(0x47, 0x40, 0x3A, 0xFF),
            ink: color_u8!(0x2B, 0x26, 0x22, 0xFF),
            chalk: color_u8!(0xF3, 0xEE, 0xE6, 0xFF),
            on_glaze: color_u8!(0x2B, 0x26, 0x22, 0xFF),
            border: [
                color_u8!(0xC9, 0xA9, 0x8C, 0xFF),
                color_u8!(0x8D, 0x8A, 0x80, 0xFF),
            ],
            // Coral, pistachio, aqua, butter, lilac, powder blue, blush.
            glazes: [
                color_u8!(0xE3, 0x9A, 0x7E, 0xFF),
                color_u8!(0xA9, 0xC9, 0x8A, 0xFF),
                color_u8!(0x7C, 0xC2, 0xB6, 0xFF),
                color_u8!(0xEA, 0xC8, 0x6A, 0xFF),
                color_u8!(0xC2, 0xA9, 0xD6, 0xFF),
                color_u8!(0x9D, 0xB8, 0xDE, 0xFF),
                color_u8!(0xE8, 0xA9, 0xA8, 0xFF),
            ],
        },
    },
    Theme {
        name: "Azulejo",
        from: 15_000,
        palette: Palette {
            plaster: color_u8!(0xE3, 0xE7, 0xEC, 0xFF),
            plaster_shade: color_u8!(0xD1, 0xD8, 0xE1, 0xFF),
            bed: color_u8!(0x1C, 0x29, 0x45, 0xFF),
            socket: color_u8!(0x26, 0x35, 0x56, 0xFF),
            ink: color_u8!(0x1A, 0x24, 0x33, 0xFF),
            chalk: color_u8!(0xF2, 0xF4, 0xF8, 0xFF),
            on_glaze: color_u8!(0x1A, 0x24, 0x33, 0xFF),
            border: [
                color_u8!(0x2F, 0x5C, 0xA8, 0xFF),
                color_u8!(0xC6, 0xD1, 0xE2, 0xFF),
            ],
            // Coral, mint, sea, saffron, violet, cobalt, pink.
            glazes: [
                color_u8!(0xE6, 0x8D, 0x6B, 0xFF),
                color_u8!(0x86, 0xC9, 0xA9, 0xFF),
                color_u8!(0x6C, 0xBC, 0xD0, 0xFF),
                color_u8!(0xE9, 0xC2, 0x5C, 0xFF),
                color_u8!(0xB8, 0xA3, 0xE4, 0xFF),
                color_u8!(0x70, 0x9C, 0xEB, 0xFF),
                color_u8!(0xF0, 0xA4, 0xB6, 0xFF),
            ],
        },
    },
    Theme {
        name: "Seaglass",
        from: 25_000,
        palette: Palette {
            plaster: color_u8!(0xD6, 0xE2, 0xDE, 0xFF),
            plaster_shade: color_u8!(0xC5, 0xD4, 0xCF, 0xFF),
            bed: color_u8!(0x1E, 0x3A, 0x3A, 0xFF),
            socket: color_u8!(0x28, 0x47, 0x47, 0xFF),
            ink: color_u8!(0x1C, 0x2B, 0x2A, 0xFF),
            chalk: color_u8!(0xEE, 0xF5, 0xF2, 0xFF),
            on_glaze: color_u8!(0x1C, 0x2B, 0x2A, 0xFF),
            border: [
                color_u8!(0x7F, 0xB3, 0xA6, 0xFF),
                color_u8!(0xB9, 0xCF, 0xC9, 0xFF),
            ],
            // Sea coral, bottle green, aqua, sand, lavender, cobalt glass, shell.
            glazes: [
                color_u8!(0xE5, 0x9A, 0x84, 0xFF),
                color_u8!(0x9C, 0xD3, 0xA8, 0xFF),
                color_u8!(0x7E, 0xD0, 0xD0, 0xFF),
                color_u8!(0xE5, 0xCB, 0x86, 0xFF),
                color_u8!(0xBB, 0xA8, 0xDE, 0xFF),
                color_u8!(0x86, 0xAE, 0xE6, 0xFF),
                color_u8!(0xEB, 0xB0, 0xBC, 0xFF),
            ],
        },
    },
    Theme {
        name: "Byzantine",
        from: 35_000,
        palette: Palette {
            plaster: color_u8!(0xD8, 0xC6, 0x98, 0xFF),
            plaster_shade: color_u8!(0xC9, 0xB5, 0x82, 0xFF),
            bed: color_u8!(0x2A, 0x1A, 0x1E, 0xFF),
            socket: color_u8!(0x38, 0x25, 0x2A, 0xFF),
            ink: color_u8!(0x29, 0x20, 0x16, 0xFF),
            chalk: color_u8!(0xF4, 0xE9, 0xCF, 0xFF),
            on_glaze: color_u8!(0x29, 0x20, 0x16, 0xFF),
            border: [
                color_u8!(0xC6, 0xA0, 0x42, 0xFF),
                color_u8!(0x3D, 0x5B, 0x9B, 0xFF),
            ],
            // Garnet, emerald, turquoise, gold, porphyry, lapis, ivory rose.
            glazes: [
                color_u8!(0xD2, 0x6C, 0x6A, 0xFF),
                color_u8!(0x5D, 0xB2, 0x8B, 0xFF),
                color_u8!(0x5F, 0xBF, 0xC0, 0xFF),
                color_u8!(0xE4, 0xBA, 0x4C, 0xFF),
                color_u8!(0xB4, 0x87, 0xC8, 0xFF),
                color_u8!(0x72, 0x92, 0xD8, 0xFF),
                color_u8!(0xE8, 0xC2, 0xB0, 0xFF),
            ],
        },
    },
    Theme {
        name: "Night Kiln",
        from: 75_000,
        palette: Palette {
            plaster: color_u8!(0x2A, 0x25, 0x22, 0xFF),
            plaster_shade: color_u8!(0x36, 0x30, 0x2C, 0xFF),
            bed: color_u8!(0x13, 0x12, 0x11, 0xFF),
            socket: color_u8!(0x1F, 0x1D, 0x1B, 0xFF),
            ink: color_u8!(0xEE, 0xE3, 0xD2, 0xFF),
            chalk: color_u8!(0xF3, 0xE6, 0xD2, 0xFF),
            on_glaze: color_u8!(0x1E, 0x18, 0x14, 0xFF),
            border: [
                color_u8!(0x8C, 0x4B, 0x2E, 0xFF),
                color_u8!(0x4B, 0x46, 0x42, 0xFF),
            ],
            // Ember, glow teal, verdigris, amber, ash violet, ash blue, kiln rose.
            glazes: [
                color_u8!(0xE2, 0x72, 0x40, 0xFF),
                color_u8!(0x9C, 0xB8, 0x6A, 0xFF),
                color_u8!(0x5E, 0xB8, 0xA9, 0xFF),
                color_u8!(0xEA, 0xA2, 0x4A, 0xFF),
                color_u8!(0xB1, 0x8E, 0xC4, 0xFF),
                color_u8!(0x7F, 0x9D, 0xC5, 0xFF),
                color_u8!(0xE2, 0x90, 0xA0, 0xFF),
            ],
        },
    },
    Theme {
        name: "Aurora",
        from: 150_000,
        palette: Palette {
            plaster: color_u8!(0x1B, 0x20, 0x30, 0xFF),
            plaster_shade: color_u8!(0x25, 0x2B, 0x3D, 0xFF),
            bed: color_u8!(0x0D, 0x10, 0x18, 0xFF),
            socket: color_u8!(0x17, 0x1B, 0x27, 0xFF),
            ink: color_u8!(0xE6, 0xEA, 0xF5, 0xFF),
            chalk: color_u8!(0xEE, 0xF1, 0xFA, 0xFF),
            on_glaze: color_u8!(0x12, 0x15, 0x1E, 0xFF),
            border: [
                color_u8!(0x3B, 0x6D, 0x8C, 0xFF),
                color_u8!(0x5A, 0x3D, 0x7A, 0xFF),
            ],
            // Magenta, aurora green, cyan, lime gold, violet, blue, pink.
            glazes: [
                color_u8!(0xE0, 0x7A, 0xB8, 0xFF),
                color_u8!(0x6F, 0xDB, 0xA0, 0xFF),
                color_u8!(0x5C, 0xCF, 0xE0, 0xFF),
                color_u8!(0xD9, 0xE0, 0x70, 0xFF),
                color_u8!(0xA8, 0x8B, 0xF0, 0xFF),
                color_u8!(0x6F, 0x9B, 0xF2, 0xFF),
                color_u8!(0xF2, 0x9A, 0xA8, 0xFF),
            ],
        },
    },
];

/// The theme the studio is in at `score`, starting from the Studio.
pub fn for_score(score: u32) -> usize {
    THEMES.iter().rposition(|t| score >= t.from).unwrap_or(0)
}

/// The theme the studio is in at `score` for a game started in `home`: the later of the two.
pub fn in_play(home: usize, score: u32) -> usize {
    for_score(score).max(home.min(THEMES.len() - 1))
}

fn lerp(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

impl Palette {
    /// `t` of the way from `self` to `other`.
    pub fn blend(&self, other: &Palette, t: f32) -> Palette {
        if t <= 0.0 {
            return *self;
        }
        if t >= 1.0 {
            return *other;
        }
        Palette {
            plaster: lerp(self.plaster, other.plaster, t),
            plaster_shade: lerp(self.plaster_shade, other.plaster_shade, t),
            bed: lerp(self.bed, other.bed, t),
            socket: lerp(self.socket, other.socket, t),
            ink: lerp(self.ink, other.ink, t),
            chalk: lerp(self.chalk, other.chalk, t),
            on_glaze: lerp(self.on_glaze, other.on_glaze, t),
            border: std::array::from_fn(|i| lerp(self.border[i], other.border[i], t)),
            glazes: std::array::from_fn(|i| lerp(self.glazes[i], other.glazes[i], t)),
        }
    }
}

thread_local! {
    static CURRENT: Cell<Palette> = const { Cell::new(THEMES[0].palette) };
}

/// The palette to draw with.
pub fn current() -> Palette {
    CURRENT.with(Cell::get)
}

/// Sets the palette to draw with, once a frame before drawing.
pub fn set(p: Palette) {
    CURRENT.with(|c| c.set(p));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(c: Color) -> f32 {
        let lin = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let (x, y) = (luminance(a), luminance(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    #[test]
    fn every_glaze_stands_out_on_its_bed() {
        for t in &THEMES {
            for (i, &g) in t.palette.glazes.iter().enumerate() {
                let c = contrast(g, t.palette.bed);
                assert!(
                    c >= 3.0,
                    "{}: glaze {i} is only {c:.2}:1 on the bed",
                    t.name
                );
            }
        }
    }

    #[test]
    fn text_reads_on_its_ground() {
        for t in &THEMES {
            let p = &t.palette;
            let ink = contrast(p.ink, p.plaster);
            assert!(ink >= 7.0, "{}: ink {ink:.2}:1 on plaster", t.name);
            let shade = contrast(p.ink, p.plaster_shade);
            assert!(shade >= 4.5, "{}: ink {shade:.2}:1 on the shade", t.name);
            let chalk = contrast(p.chalk, p.bed);
            assert!(chalk >= 7.0, "{}: chalk {chalk:.2}:1 on the bed", t.name);
            // The primary button's label is on ochre (glaze 3).
            let button = contrast(p.on_glaze, p.glazes[3]);
            assert!(button >= 4.5, "{}: button text {button:.2}:1", t.name);
            // The title's big bold letters sit on every glaze: WCAG's 3:1 for large text.
            for (i, &g) in p.glazes.iter().enumerate() {
                let c = contrast(p.on_glaze, g);
                assert!(c >= 3.0, "{}: title letter {c:.2}:1 on glaze {i}", t.name);
            }
        }
    }

    #[test]
    fn the_studio_moves_through_the_themes_as_the_score_climbs() {
        assert_eq!(for_score(0), 0);
        assert_eq!(for_score(4_999), 0);
        assert_eq!(for_score(5_000), 1);
        assert_eq!(for_score(u32::MAX), THEMES.len() - 1);
        assert!(THEMES.windows(2).all(|w| w[0].from < w[1].from));
    }

    #[test]
    fn a_game_from_home_moves_on_only_past_it() {
        assert_eq!(in_play(3, 0), 3);
        assert_eq!(in_play(3, THEMES[2].from), 3);
        assert_eq!(in_play(3, THEMES[4].from), 4);
        assert_eq!(in_play(99, 0), THEMES.len() - 1);
    }

    #[test]
    fn a_blend_runs_from_one_palette_to_the_other() {
        let (a, b) = (&THEMES[0].palette, &THEMES[4].palette);
        assert_eq!(a.blend(b, 0.0), *a);
        assert_eq!(a.blend(b, 1.0), *b);
        let mid = a.blend(b, 0.5).bed;
        assert!(mid.r < a.bed.r && mid.r > b.bed.r);
    }
}
