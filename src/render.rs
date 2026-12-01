//! All drawing, in the mosaic-studio design described in docs/DESIGN.md. Everything is drawn
//! in code; the layout comes from `layout.rs` and is recomputed every frame.

use macroquad::prelude::*;

use crate::core::shape::GLAZES as GLAZE_COUNT;
use crate::core::{score, Game, Lines, Phase, Shape, SIZE, TRAY};
use crate::fx::{ease_out, Fx};
use crate::input::{snap, Held};
use crate::layout::{Button, Layout, MenuItem};
use crate::progress::{format_date, Mosaic, Studio};
use crate::theme::{self, Palette, THEMES};

// ---------- tokens ----------

/// A gilded tile's face, the same in every theme: brighter and warmer than any glaze.
const GOLD: Color = color_u8!(0xF2, 0xC4, 0x46, 0xFF);

/// Shadows under lifted tiles, the same in every theme.
const SHADOW: Color = color_u8!(0x2B, 0x2E, 0x31, 0xFF);

/// The palette to draw with: the theme the studio is in, or a blend while it changes.
fn pal() -> Palette {
    theme::current()
}

pub fn glaze(i: u8) -> Color {
    pal().glazes[i as usize % GLAZE_COUNT]
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

/// A glaze washed out towards grey: for tray pieces that fit nowhere.
fn faded(c: Color) -> Color {
    let l = c.r * 0.3 + c.g * 0.59 + c.b * 0.11;
    mix(c, Color::new(l, l, l, c.a), 0.7)
}

/// "48210" → "48 210"
pub fn group_digits(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

/// A fixed pseudo-random number in 0..1 for a spot, so every tile keeps its own small
/// irregularities from frame to frame.
fn hash(x: i32, y: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ salt.wrapping_mul(0xCB1A_B31F);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5BD1_E995);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65535.0
}

// ---------- text ----------

#[derive(Clone, Copy)]
pub enum Weight {
    Regular,
    Bold,
}

/// The bundled faces. macroquad's built-in font stands in for any that failed to load.
pub struct Fonts {
    pub bold: Option<Font>,
    pub regular: Option<Font>,
}

// ---------- the renderer ----------

pub struct Renderer {
    fonts: Fonts,
}

/// Type sizes, from the cell size: a modular scale of 12 / 18 / 24 / 36 / 48 at a 64 px cell.
struct Type {
    t12: f32,
    t18: f32,
    t24: f32,
    t36: f32,
}

impl Type {
    fn of(l: &Layout) -> Self {
        let u = l.cell / 64.0;
        Self {
            t12: 12.0 * u * 1.4,
            t18: 18.0 * u * 1.4,
            t24: 24.0 * u * 1.4,
            t36: 36.0 * u * 1.4,
        }
    }
}

impl Renderer {
    pub fn new(fonts: Fonts) -> Self {
        Self { fonts }
    }

    fn font(&self, w: Weight) -> Option<&Font> {
        match w {
            Weight::Regular => self.fonts.regular.as_ref(),
            Weight::Bold => self.fonts.bold.as_ref(),
        }
    }

    pub fn measure(&self, s: &str, size: f32, w: Weight) -> TextDimensions {
        measure_text(s, self.font(w), size.round().max(1.0) as u16, 1.0)
    }

    /// Draws `s` with its baseline at `y`. Returns its width.
    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, w: Weight, color: Color) -> f32 {
        draw_text_ex(
            s,
            x.round(),
            y.round(),
            TextParams {
                font: self.font(w),
                font_size: size.round().max(1.0) as u16,
                color,
                ..Default::default()
            },
        );
        self.measure(s, size, w).width
    }

    /// Like `text`, but shrunk if need be to fit `max_w`.
    #[allow(clippy::too_many_arguments)]
    pub fn text_fitted(
        &self,
        s: &str,
        x: f32,
        y: f32,
        size: f32,
        max_w: f32,
        w: Weight,
        color: Color,
    ) -> f32 {
        let width = self.measure(s, size, w).width;
        let size = if width > max_w {
            size * max_w / width
        } else {
            size
        };
        self.text(s, x, y, size, w, color)
    }

    pub fn text_centered(&self, s: &str, cx: f32, y: f32, size: f32, w: Weight, color: Color) {
        let width = self.measure(s, size, w).width;
        self.text(s, cx - width / 2.0, y, size, w, color);
    }

    pub fn draw(&self, game: &Game, fx: &Fx, l: &Layout, held: Option<&Held>, view: &View) {
        clear_background(pal().plaster);
        self.draw_frame(l);
        if let Some(m) = view.menu {
            self.draw_menu(m, l, view);
            return;
        }
        if let Some(t) = view.title {
            self.draw_title(game, l, t, view);
            return;
        }
        let landing = held.and_then(|h| {
            let s = game.shape(h.slot)?;
            let (x, y) = snap(l, &game.board, s, h.origin())?;
            Some((s, x, y, game.board.would_clear(s, x, y)?))
        });
        let clearing = landing.map_or(Lines::default(), |(.., lines)| lines);
        let tint = landing.map(|(s, ..)| glaze(s.glaze));
        self.draw_bed(game, fx, l, clearing, tint);
        self.draw_lifting(fx, l);
        if let Some((s, x, y, lines)) = landing {
            let at = l.cell_pos(x as f32, y as f32);
            self.draw_ghost(s, at, l.cell, lines.count() > 0);
        }
        self.draw_tray(game, fx, l, held.map(|h| h.slot));
        self.draw_popups(fx, l);
        self.draw_hud(game, fx, l, view);
        if !game.is_over() && !view.watching {
            self.draw_pause_button(l.pause, game.is_paused());
        }
        if let Some(h) = held {
            if let Some(s) = game.shape(h.slot) {
                self.draw_carried(s, game.gilt[h.slot], h.origin(), l.cell);
            }
        }
        match game.phase {
            Phase::Paused => self.draw_pause(l, view),
            Phase::Over(t) => self.draw_results(game, l, t, view),
            Phase::Playing => {}
        }
    }

    /// The panel's frame: a border of small tesserae around the bed, then the bed itself.
    fn draw_frame(&self, l: &Layout) {
        let b = l.board;
        let pad = l.cell * 0.12;
        let t = l.cell * 0.24;
        let outer = Rect::new(
            b.x - pad - t,
            b.y - pad - t,
            b.w + 2.0 * (pad + t),
            b.h + 2.0 * (pad + t),
        );
        // How many small tiles along each side.
        let n = (outer.w / t).round().max(1.0) as i32;
        let step = outer.w / n as f32;
        let g = step * 0.1;
        for i in 0..n {
            for (side, (x, y)) in [
                (0, (outer.x + i as f32 * step, outer.y)),
                (1, (outer.x + i as f32 * step, outer.bottom() - step)),
                (2, (outer.x, outer.y + i as f32 * step)),
                (3, (outer.right() - step, outer.y + i as f32 * step)),
            ] {
                let k = (i + side) as usize % 2;
                let tone = 0.92 + 0.08 * hash(i, side, 7);
                let c = pal().border[k];
                let c = Color::new(c.r * tone, c.g * tone, c.b * tone, 1.0);
                draw_rectangle(x + g, y + g, step - 2.0 * g, step - 2.0 * g, c);
            }
        }
        draw_rectangle(
            b.x - pad,
            b.y - pad,
            b.w + 2.0 * pad,
            b.h + 2.0 * pad,
            pal().bed,
        );
    }

    /// The bed's tiles and sockets. The tiles in lines the carried piece would complete
    /// take on its glaze (`tint`), so the whole payoff shows before it's let go.
    fn draw_bed(&self, game: &Game, fx: &Fx, l: &Layout, clearing: Lines, tint: Option<Color>) {
        let lit = clearing.mask();
        for y in 0..SIZE {
            for x in 0..SIZE {
                let p = l.cell_pos(x as f32, y as f32);
                let on = lit >> (y * SIZE + x) & 1 == 1;
                match game.board.glaze(x, y) {
                    Some(g) => {
                        let gold = game.board.gilded(x, y);
                        let c = match (on, tint) {
                            _ if gold => GOLD,
                            (true, Some(t)) => mix(t, pal().chalk, 0.2),
                            (true, None) => mix(glaze(g), pal().chalk, 0.35),
                            _ => glaze(g),
                        };
                        let k = fx.settle_scale(x, y);
                        let grow = l.cell * (k - 1.0) / 2.0;
                        let at = p - Vec2::splat(grow);
                        tessera(at, l.cell * k, c, (x as i32, y as i32), 1.0);
                        if gold {
                            sparkle(at, l.cell * k, 1.0);
                        }
                    }
                    None => self.socket(p, l.cell, on),
                }
            }
        }
    }

    /// An empty socket: a slightly lighter square of grout with the mosaicist's chalk
    /// guide ticks at its corners.
    fn socket(&self, p: Vec2, cell: f32, lit: bool) {
        let g = cell * 0.07;
        let fill = if lit {
            mix(pal().socket, pal().chalk, 0.22)
        } else {
            pal().socket
        };
        draw_rectangle(p.x + g, p.y + g, cell - 2.0 * g, cell - 2.0 * g, fill);
        let tick = cell * 0.12;
        let w = (cell * 0.025).max(1.0);
        let c = alpha(pal().chalk, if lit { 0.5 } else { 0.12 });
        for (cx, cy, dx, dy) in [
            (p.x + g, p.y + g, 1.0, 1.0),
            (p.x + cell - g, p.y + g, -1.0, 1.0),
            (p.x + g, p.y + cell - g, 1.0, -1.0),
            (p.x + cell - g, p.y + cell - g, -1.0, -1.0),
        ] {
            draw_line(cx, cy, cx + tick * dx, cy, w, c);
            draw_line(cx, cy, cx, cy + tick * dy, w, c);
        }
    }

    /// Where the carried piece would land: chalk outlines in the sockets.
    /// When it would clear lines, the outlined cells are filled with its glaze too, to
    /// match the lines lit in that glaze.
    fn draw_ghost(&self, s: &Shape, origin: Vec2, cell: f32, clears: bool) {
        let g = cell * 0.1;
        let w = (cell * 0.045).max(1.5);
        for (dx, dy) in s.offsets() {
            let p = origin + vec2(dx as f32, dy as f32) * cell;
            if clears {
                let c = mix(glaze(s.glaze), pal().chalk, 0.2);
                tessera(p, cell, c, (dx as i32 + 50, dy as i32 + 50), 0.85);
            }
            draw_rectangle(
                p.x + g,
                p.y + g,
                cell - 2.0 * g,
                cell - 2.0 * g,
                alpha(glaze(s.glaze), 0.35),
            );
            draw_rectangle_lines(
                p.x + g,
                p.y + g,
                cell - 2.0 * g,
                cell - 2.0 * g,
                w,
                alpha(pal().chalk, 0.8),
            );
        }
    }

    fn draw_tray(&self, game: &Game, fx: &Fx, l: &Layout, carried: Option<usize>) {
        for slot in 0..TRAY {
            let r = l.slots[slot];
            // Where loose tesserae wait: marked out on the plaster with guide ticks.
            let inset = r.w.min(r.h) * 0.1;
            let well = Rect::new(
                r.x + inset,
                r.y + inset,
                r.w - 2.0 * inset,
                r.h - 2.0 * inset,
            );
            corner_ticks(
                well,
                r.w.min(r.h) * 0.12,
                (l.cell * 0.03).max(1.0),
                alpha(pal().ink, 0.35),
            );
            if carried == Some(slot) {
                continue;
            }
            let Some(s) = game.shape(slot) else { continue };
            let mut o = l.tray_origin(slot, s.width, s.height);
            let mut cell = l.tray_cell;
            // Gliding back from where it was dropped, shrinking to tray size.
            if let Some(g) = fx.glide_to(slot) {
                let t = g.progress();
                o = g.from.lerp(o, t);
                cell = l.cell + (l.tray_cell - l.cell) * t;
            }
            let fits = game.playable(slot);
            let opacity = if fits { 1.0 } else { 0.55 };
            for (i, (dx, dy)) in s.offsets().enumerate() {
                let p = o + vec2(dx as f32, dy as f32) * cell;
                let gold = game.gilt[slot] == Some(i as u8);
                let base = if gold { GOLD } else { glaze(s.glaze) };
                let c = if fits { base } else { faded(base) };
                tessera(
                    p,
                    cell,
                    c,
                    (dx as i32 + 40, dy as i32 + slot as i32 * 7),
                    opacity,
                );
                if gold {
                    sparkle(p, cell, opacity);
                }
            }
        }
    }

    /// The piece in hand, at board size, with a soft shadow under it as if lifted.
    fn draw_carried(&self, s: &Shape, gilt: Option<u8>, origin: Vec2, cell: f32) {
        let off = cell * 0.08;
        for (dx, dy) in s.offsets() {
            let p = origin + vec2(dx as f32, dy as f32) * cell + vec2(off, off * 1.5);
            draw_rectangle(
                p.x + cell * 0.06,
                p.y + cell * 0.06,
                cell * 0.88,
                cell * 0.88,
                alpha(SHADOW, 0.18),
            );
        }
        for (i, (dx, dy)) in s.offsets().enumerate() {
            let p = origin + vec2(dx as f32, dy as f32) * cell;
            let gold = gilt == Some(i as u8);
            let c = if gold { GOLD } else { glaze(s.glaze) };
            tessera(p, cell, c, (dx as i32 + 40, dy as i32 + 40), 1.0);
            if gold {
                sparkle(p, cell, 1.0);
            }
        }
    }

    /// Cleared tiles: a chalk flash, then each rises, grows a little and fades.
    fn draw_lifting(&self, fx: &Fx, l: &Layout) {
        for t in &fx.lifting {
            let p = l.cell_pos(t.x as f32, t.y as f32);
            let k = t.progress();
            let rise = ease_out(k) * l.cell * 0.7;
            let grow = 1.0 + 0.15 * k;
            let flash = if t.age < 0.0 {
                0.45
            } else {
                0.45 * (1.0 - k * 3.0).max(0.0)
            };
            let c = mix(
                if t.gold { GOLD } else { glaze(t.glaze) },
                pal().chalk,
                flash,
            );
            let size = l.cell * grow;
            let at = p - vec2((size - l.cell) / 2.0, rise + (size - l.cell) / 2.0);
            tessera(at, size, c, (t.x as i32, t.y as i32), 1.0 - k * k);
        }
    }

    fn draw_popups(&self, fx: &Fx, l: &Layout) {
        let ty = Type::of(l);
        for p in &fx.popups {
            let mut at = l.cell_pos(p.at.x, p.at.y - p.rise(fx.reduced));
            let base = if p.big { ty.t36 } else { ty.t24 };
            // Hotter combos are bigger and warmer: chalk, then ochre, then terracotta.
            let mut size = base * (1.0 + 0.6 * p.heat) * p.pop(fx.reduced);
            // Kept on the bed: shrunk if wider than it, and moved in from its edges.
            let room = l.board.w - l.cell * 0.3;
            let mut w = self.measure(&p.text, size, Weight::Bold).width;
            if w > room {
                size *= room / w;
                w = room;
            }
            let (lo, hi) = (
                l.board.x + (l.board.w - room) / 2.0,
                l.board.right() - (l.board.w - room) / 2.0,
            );
            at.x = at.x.clamp(lo + w / 2.0, hi - w / 2.0);
            let warm = if p.heat < 0.5 {
                mix(pal().chalk, pal().glazes[3], p.heat * 2.0)
            } else {
                mix(pal().glazes[3], pal().glazes[0], (p.heat - 0.5) * 2.0)
            };
            let a = p.opacity();
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                let o = size * 0.05;
                self.text_centered(
                    &p.text,
                    at.x + dx * o,
                    at.y + dy * o,
                    size,
                    Weight::Bold,
                    alpha(pal().bed, 0.8 * a),
                );
            }
            self.text_centered(&p.text, at.x, at.y, size, Weight::Bold, alpha(warm, a));
        }
    }

    fn draw_hud(&self, game: &Game, fx: &Fx, l: &Layout, view: &View) {
        let ty = Type::of(l);
        let h = l.hud;
        let score = group_digits(fx.score());
        let best = if view.watching {
            "Replay: tap to stop".to_owned()
        } else {
            format!("Best {}", group_digits(game.best))
        };
        if l.tall {
            // A bar over the board: score on the left, best under it, combo beside.
            let y = h.y + h.h * 0.5;
            let w = self.text(&score, h.x, y, ty.t36, Weight::Bold, pal().ink);
            self.text(
                &best,
                h.x,
                y + ty.t18 * 1.1,
                ty.t18,
                Weight::Regular,
                pal().ink,
            );
            if game.combo.streak > 1 {
                let x = h.x + w + ty.t24;
                let w = self.text(&combo_label(game), x, y, ty.t24, Weight::Bold, pal().ink);
                self.draw_grace(game, x + w + ty.t12 * 0.8, y, ty.t24);
            }
        } else {
            let fit = |text: &str, y: f32, size: f32, w: Weight, c: Color| {
                self.text_fitted(text, h.x, y, size, h.w, w, c);
            };
            let mut y = h.y + ty.t36;
            fit("Tessera", y, ty.t36, Weight::Bold, pal().ink);
            y += ty.t24 * 2.0;
            fit("Score", y, ty.t18, Weight::Regular, pal().ink);
            y += ty.t36 * 1.05;
            fit(&score, y, ty.t36, Weight::Bold, pal().ink);
            y += ty.t18 * 1.4;
            fit(&best, y, ty.t18, Weight::Regular, pal().ink);
            if game.combo.streak > 1 {
                y += ty.t24 * 2.0;
                let label = combo_label(game);
                let w = self.text_fitted(&label, h.x, y, ty.t24, h.w, Weight::Bold, pal().ink);
                self.draw_grace(game, h.x + w + ty.t12 * 0.8, y, ty.t24);
            }
            let soft = alpha(pal().ink, 0.7);
            let mut y = l.pause.y - ty.t12 * 3.6;
            let lines: &[&str] = if view.touch {
                &["Drag pieces onto the bed"]
            } else {
                &["Drag pieces onto the bed", "Esc  Pause", "M  Sound"]
            };
            for line in lines {
                fit(line, y, ty.t12, Weight::Regular, soft);
                y += ty.t12 * 1.3;
            }
        }
    }

    /// A dot for each miss the combo can still take, hollow once used: the streak ends
    /// when a placement clears nothing with none left. `y` is the text baseline.
    fn draw_grace(&self, game: &Game, x: f32, y: f32, size: f32) {
        let r = size * 0.13;
        let cy = y - size * 0.3;
        let left = game.combo.grace_left();
        for i in 0..score::GRACE {
            let cx = x + r + i as f32 * r * 3.0;
            if i < left {
                draw_circle(cx, cy, r, pal().ink);
            } else {
                draw_circle_lines(cx, cy, r, r * 0.4, alpha(pal().ink, 0.5));
            }
        }
    }

    /// A tile-shaped button with two ink bars (or a play mark while paused).
    fn draw_pause_button(&self, r: Rect, paused: bool) {
        let g = r.w * 0.08;
        draw_rectangle(
            r.x + g,
            r.y + g,
            r.w - 2.0 * g,
            r.h - 2.0 * g,
            pal().plaster_shade,
        );
        draw_rectangle_lines(
            r.x + g,
            r.y + g,
            r.w - 2.0 * g,
            r.h - 2.0 * g,
            (r.w * 0.03).max(1.0),
            alpha(pal().ink, 0.5),
        );
        let c = r.center();
        let s = r.w * 0.16;
        if paused {
            draw_triangle(
                c + vec2(-s * 0.8, -s * 1.2),
                c + vec2(-s * 0.8, s * 1.2),
                c + vec2(s * 1.2, 0.0),
                pal().ink,
            );
        } else {
            draw_rectangle(c.x - s * 1.1, c.y - s * 1.2, s * 0.7, s * 2.4, pal().ink);
            draw_rectangle(c.x + s * 0.4, c.y - s * 1.2, s * 0.7, s * 2.4, pal().ink);
        }
    }

    /// Covers the bed with grout, `a` of the way.
    fn cover_bed(&self, l: &Layout, a: f32) {
        let b = l.board;
        let pad = l.cell * 0.12;
        draw_rectangle(
            b.x - pad,
            b.y - pad,
            b.w + 2.0 * pad,
            b.h + 2.0 * pad,
            alpha(pal().bed, 0.9 * a),
        );
    }

    /// A button: the primary one is an ochre-glazed tile with ink text, the others chalk
    /// outlines on the bed, so there's one obvious way on.
    fn button(&self, r: Rect, label: &str, primary: bool, a: f32, l: &Layout) {
        let ty = Type::of(l);
        let size = (r.h * 0.42).min(ty.t24);
        if primary {
            let g = r.h * 0.07;
            draw_rectangle(r.x, r.y, r.w, r.h, alpha(mix(glaze(3), pal().bed, 0.3), a));
            draw_rectangle(
                r.x,
                r.y,
                r.w - g,
                r.h - g,
                alpha(mix(glaze(3), pal().chalk, 0.25), a),
            );
            draw_rectangle(
                r.x + g,
                r.y + g,
                r.w - 2.0 * g,
                r.h - 2.0 * g,
                alpha(glaze(3), a),
            );
            let w = self.measure(label, size, Weight::Bold).width.min(r.w * 0.9);
            self.text_fitted(
                label,
                r.center().x - w / 2.0,
                r.center().y + size * 0.33,
                size,
                r.w * 0.9,
                Weight::Bold,
                alpha(pal().on_glaze, a),
            );
        } else {
            let lw = (r.h * 0.04).max(1.5);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, lw, alpha(pal().chalk, 0.75 * a));
            let w = self
                .measure(label, size, Weight::Regular)
                .width
                .min(r.w * 0.86);
            self.text_fitted(
                label,
                r.center().x - w / 2.0,
                r.center().y + size * 0.33,
                size,
                r.w * 0.86,
                Weight::Regular,
                alpha(pal().chalk, a),
            );
        }
    }

    fn draw_pause(&self, l: &Layout, view: &View) {
        let ty = Type::of(l);
        self.cover_bed(l, 1.0);
        let cx = l.board.center().x;
        self.text_centered(
            "Paused",
            cx,
            l.pause_heading_y(view.button_h, view.touch),
            ty.t36,
            Weight::Bold,
            pal().chalk,
        );
        let on_off = |name: &str, on: bool| format!("{name} {}", if on { "on" } else { "off" });
        for (b, r) in l.pause_buttons(view.button_h, view.touch) {
            let (label, primary) = match b {
                Button::Resume => ("Carry on".to_owned(), true),
                Button::Restart => ("New panel".to_owned(), false),
                Button::Sound => (on_off("Sound", !view.muted), false),
                Button::Music => (on_off("Music", view.music), false),
                Button::Motion => (on_off("Motion", !view.reduced), false),
                Button::Vibrate => (on_off("Vibrate", view.vibrate), false),
            };
            self.button(r, &label, primary, 1.0, l);
        }
        if !view.touch {
            let y = l.board.bottom() - l.cell * 0.35;
            self.text_centered(
                "Esc carry on   R new panel   M sound   N music   F motion",
                cx,
                y,
                ty.t12,
                Weight::Regular,
                alpha(pal().chalk, 0.6),
            );
        }
    }

    /// Rows of `label ...... value` on the bed, the first larger, from baseline `y` down to
    /// above `bottom`, at opacity `k`.
    fn leader_rows(&self, rows: &[(&str, String)], l: &Layout, mut y: f32, bottom: f32, k: f32) {
        let ty = Type::of(l);
        let b = l.board;
        let x0 = b.x + b.w * 0.14;
        let x1 = b.right() - b.w * 0.14;
        let step = ((bottom - l.cell * 0.4 - y) / rows.len() as f32).min(ty.t18 * 1.9);
        for (i, (label, value)) in rows.iter().enumerate() {
            let size = if i == 0 { ty.t24 } else { ty.t18 };
            let w = if i == 0 {
                Weight::Bold
            } else {
                Weight::Regular
            };
            let lw = self.text(label, x0, y, size, w, alpha(pal().chalk, k));
            let vw = self.measure(value, size, w).width;
            self.text(value, x1 - vw, y, size, w, alpha(pal().chalk, k));
            // Dotted leaders between label and value.
            let dot = size * 0.32;
            let mut x = x0 + lw + dot;
            while x < x1 - vw - dot {
                draw_circle(
                    x,
                    y - size * 0.12,
                    (size * 0.035).max(0.8),
                    alpha(pal().chalk, 0.35 * k),
                );
                x += dot;
            }
            y += step;
        }
    }

    /// A menu screen over the bed: its heading, its contents and a Back button.
    fn draw_menu(&self, m: Menu, l: &Layout, view: &View) {
        let ty = Type::of(l);
        for y in 0..SIZE {
            for x in 0..SIZE {
                self.socket(l.cell_pos(x as f32, y as f32), l.cell, false);
            }
        }
        self.cover_bed(l, 1.0);
        let heading = match m {
            Menu::Gallery => "Gallery",
            Menu::Themes => "Themes",
            Menu::Stats => "Stats",
        };
        let cx = l.board.center().x;
        let y = l.board.y + l.cell * 0.95;
        self.text_centered(heading, cx, y, ty.t36, Weight::Bold, pal().chalk);
        match m {
            Menu::Gallery => self.draw_gallery(l, view),
            Menu::Themes => self.draw_themes(l, view),
            Menu::Stats => self.draw_stats(l, view),
        }
        let back = if view.touch { "Back" } else { "Back (Esc)" };
        self.button(l.menu_back(view.button_h), back, false, 1.0, l);
        // The plaster stays quiet: the name in the score area on a wide screen.
        if !l.tall {
            let h = l.hud;
            self.text_fitted(
                "Tessera",
                h.x,
                h.y + ty.t36,
                ty.t36,
                h.w,
                Weight::Bold,
                pal().ink,
            );
        }
    }

    /// The best finished panels, each in the theme it ended in, with its score and date.
    fn draw_gallery(&self, l: &Layout, view: &View) {
        let ty = Type::of(l);
        let frames = l.gallery_frames(view.button_h);
        let mosaics = &view.studio.gallery.0;
        if mosaics.is_empty() {
            let r = Rect::new(
                l.board.x,
                frames[0].y,
                l.board.w,
                frames[frames.len() - 1].bottom() - frames[0].y,
            );
            let c = r.center();
            for (i, line) in [
                "Finish a panel and it hangs here,",
                "in the colours it ended in.",
            ]
            .iter()
            .enumerate()
            {
                let y = c.y + (i as f32 - 0.5) * ty.t18 * 1.5;
                self.text_centered(
                    line,
                    c.x,
                    y,
                    ty.t18,
                    Weight::Regular,
                    alpha(pal().chalk, 0.75),
                );
            }
            return;
        }
        let label = ty.t12 * 2.9;
        for (f, m) in frames.iter().zip(mosaics) {
            let side = f.w.min(f.h - label);
            let r = Rect::new(f.center().x - side / 2.0, f.y, side, side);
            mosaic(m, r);
            let cx = f.center().x;
            let y = r.bottom() + ty.t12 * 1.35;
            let score = group_digits(m.score);
            self.text_centered(&score, cx, y, ty.t12 * 1.2, Weight::Bold, pal().chalk);
            let date = format_date(m.when);
            let dy = y + ty.t12 * 1.2;
            self.text_centered(
                &date,
                cx,
                dy,
                ty.t12,
                Weight::Regular,
                alpha(pal().chalk, 0.7),
            );
        }
        for f in frames.iter().skip(mosaics.len()) {
            let side = f.w.min(f.h - label);
            let r = Rect::new(f.center().x - side / 2.0, f.y, side, side);
            let lw = (l.cell * 0.02).max(1.0);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, lw, alpha(pal().chalk, 0.15));
        }
    }

    /// The themes as swatches: each in its own colours, the locked ones dimmed with the
    /// score that opens them, the one games start in outlined.
    fn draw_themes(&self, l: &Layout, view: &View) {
        let ty = Type::of(l);
        let progress = &view.studio.progress;
        for (i, r) in l.theme_swatches(view.button_h).into_iter().enumerate() {
            let t = &THEMES[i];
            let p = &t.palette;
            draw_rectangle(r.x, r.y, r.w, r.h, p.plaster);
            // A strip of its bed, framed, with three of its tiles on it.
            let pad = r.h * 0.1;
            let bed = Rect::new(r.x + pad, r.y + pad, r.w - 2.0 * pad, r.h * 0.5);
            draw_rectangle(bed.x, bed.y, bed.w, bed.h, p.border[0]);
            let f = bed.h * 0.08;
            draw_rectangle(
                bed.x + f,
                bed.y + f,
                bed.w - 2.0 * f,
                bed.h - 2.0 * f,
                p.bed,
            );
            let cell = (bed.h - 2.0 * f) * 0.8;
            let y = bed.center().y - cell / 2.0;
            for (k, g) in [0usize, 3, 2, 4, 5].iter().enumerate() {
                let x = bed.center().x + (k as f32 - 2.5) * cell * 1.05;
                if x >= bed.x + f && x + cell <= bed.right() - f {
                    tessera(vec2(x, y), cell, p.glazes[*g], (k as i32, i as i32), 1.0);
                }
            }
            let name_y = bed.bottom() + (r.bottom() - bed.bottom()) * 0.62;
            let size = ty.t18;
            if !progress.unlocked(i) {
                // Dimmed under the bed's grout: its name, and the score that opens it.
                draw_rectangle(r.x, r.y, r.w, r.h, alpha(pal().bed, 0.82));
                let c = r.center();
                let chalk = pal().chalk;
                let name_y = c.y - size * 0.15;
                self.text_centered(t.name, c.x, name_y, size, Weight::Bold, alpha(chalk, 0.8));
                let note = format!("from {}", group_digits(t.from));
                let note_y = c.y + size * 1.05;
                let note_size = ty.t12 * 1.2;
                self.text_centered(
                    &note,
                    c.x,
                    note_y,
                    note_size,
                    Weight::Regular,
                    alpha(chalk, 0.65),
                );
                continue;
            }
            self.text_centered(t.name, r.center().x, name_y, size, Weight::Bold, p.ink);
            if progress.home == i {
                let w = (l.cell * 0.06).max(2.0);
                draw_rectangle_lines(
                    r.x - w,
                    r.y - w,
                    r.w + 2.0 * w,
                    r.h + 2.0 * w,
                    w * 2.0,
                    pal().chalk,
                );
            }
        }
        let hint = if progress.reached + 1 < THEMES.len() {
            "Reach a theme in a game to unlock it. Tap one to start there."
        } else {
            "Every theme is open. Tap one to start there."
        };
        let y = l.menu_back(view.button_h).y - l.cell * 0.12;
        let w = self
            .measure(hint, ty.t12, Weight::Regular)
            .width
            .min(l.board.w * 0.92);
        self.text_fitted(
            hint,
            l.board.center().x - w / 2.0,
            y,
            ty.t12,
            l.board.w * 0.92,
            Weight::Regular,
            alpha(pal().chalk, 0.7),
        );
    }

    /// Totals and records across every finished panel.
    fn draw_stats(&self, l: &Layout, view: &View) {
        let p = &view.studio.progress;
        let rows = [
            ("Best score", group_digits(p.best_score)),
            ("Panels finished", group_digits(p.games)),
            ("Average score", group_digits(p.average())),
            ("Lines set", p.lines.to_string()),
            ("Pieces laid", p.pieces.to_string()),
            ("Longest combo", p.best_streak.to_string()),
            ("Biggest clear", p.biggest_clear.to_string()),
            ("Gilded tiles", p.gilded.to_string()),
            ("Clean beds", p.clean_beds.to_string()),
            (
                "Themes unlocked",
                format!("{} of {}", p.reached + 1, THEMES.len()),
            ),
            ("Time played", format_duration(p.time)),
        ];
        let y = l.board.y + l.cell * 1.85;
        self.leader_rows(&rows, l, y, l.menu_back(view.button_h).y, 1.0);
    }

    /// The results card: what this panel came to, row by row with dotted leaders, laid over
    /// the bed after a moment.
    fn draw_results(&self, game: &Game, l: &Layout, t: f32, view: &View) {
        let ty = Type::of(l);
        let k = if view.reduced {
            1.0
        } else {
            ease_out((t - RESULTS_DELAY) / 0.4)
        };
        if t < RESULTS_DELAY && !view.reduced {
            return;
        }
        self.cover_bed(l, k);
        let b = l.board;
        let rise = (1.0 - k) * l.cell * 0.6;
        let cx = b.center().x;
        let mut y = b.y + l.cell * 1.05 + rise;
        let new_best = game.score > 0 && game.score >= game.best && view.best_before < game.score;
        let heading = if view.watching {
            "Your best game"
        } else if new_best {
            "A new best"
        } else {
            "No room left"
        };
        self.text_centered(heading, cx, y, ty.t36, Weight::Bold, alpha(pal().chalk, k));
        let s = &game.stats;
        let rows = [
            ("Score", group_digits(game.score)),
            ("Best", group_digits(game.best)),
            ("Lines set", s.lines.to_string()),
            ("Pieces laid", s.pieces.to_string()),
            ("Biggest clear", s.biggest_clear.to_string()),
            ("Longest combo", s.best_streak.to_string()),
            ("Time", format_time(s.time)),
        ];
        y += l.cell * 0.95;
        self.leader_rows(&rows, l, y, l.results_button(view.button_h).y, k);
        if t >= RESULTS_DELAY + 0.2 || view.reduced {
            let label = match (view.watching, view.touch) {
                (true, _) => "Back",
                (false, true) => "New panel",
                (false, false) => "New panel (R)",
            };
            self.button(l.results_button(view.button_h), label, true, k, l);
        }
    }

    /// The title: the name laid in tiles across the empty bed, one tile at a time.
    fn draw_title(&self, game: &Game, l: &Layout, t: f32, view: &View) {
        let ty = Type::of(l);
        for y in 0..SIZE {
            for x in 0..SIZE {
                self.socket(l.cell_pos(x as f32, y as f32), l.cell, false);
            }
        }
        let letters = ['T', 'E', 'S', 'S', 'E', 'R', 'A'];
        let glazes = [0u8, 3, 2, 1, 4, 5, 6];
        for (i, ch) in letters.iter().enumerate() {
            let start = i as f32 * TITLE_STEP;
            let k = if view.reduced {
                1.0
            } else {
                ((t - start) / 0.25).clamp(0.0, 1.0)
            };
            if k <= 0.0 {
                continue;
            }
            let scale = 1.0 + 0.25 * (1.0 - ease_out(k));
            let size = l.cell * scale;
            let p = l.cell_pos(0.5 + i as f32, 2.5) - Vec2::splat((size - l.cell) / 2.0);
            tessera(p, size, glaze(glazes[i]), (i as i32, 99), k);
            let s = ch.to_string();
            let fs = ty.t36 * scale;
            self.text_centered(
                &s,
                p.x + size / 2.0,
                p.y + size * 0.68,
                fs,
                Weight::Bold,
                alpha(pal().on_glaze, k * 0.85),
            );
        }
        let shown = view.reduced || t > TITLE_LAND;
        let a = if view.reduced {
            1.0
        } else {
            ((t - TITLE_LAND) / 0.5).clamp(0.0, 1.0)
        };
        if shown {
            let cx = l.board.center().x;
            if game.best > 0 {
                self.text_centered(
                    &format!("Best {}", group_digits(game.best)),
                    cx,
                    l.cell_pos(0.0, 0.85).y,
                    ty.t18,
                    Weight::Regular,
                    alpha(pal().chalk, 0.8 * a),
                );
            }
            let help = "Drag pieces onto the bed. Fill a row or a column to set it.";
            let w = self
                .measure(help, ty.t12 * 1.2, Weight::Regular)
                .width
                .min(l.board.w * 0.9);
            self.text_fitted(
                help,
                cx - w / 2.0,
                l.cell_pos(0.0, 1.75).y,
                ty.t12 * 1.2,
                l.board.w * 0.9,
                Weight::Regular,
                alpha(pal().chalk, 0.7 * a),
            );
            for (item, r) in l.title_buttons(view.button_h) {
                let (label, primary, on) = match item {
                    MenuItem::Play if view.touch => ("Play", true, true),
                    MenuItem::Play => ("Play (Enter)", true, true),
                    MenuItem::Gallery => ("Gallery", false, true),
                    MenuItem::Themes => ("Themes", false, true),
                    MenuItem::Stats => ("Stats", false, true),
                    MenuItem::Watch => ("Watch best", false, view.studio.replay.is_some()),
                };
                self.button(r, label, primary, if on { a } else { a * 0.35 }, l);
            }
        }
        // The plaster around stays quiet: just the name in the score area on a wide screen.
        if !l.tall {
            let h = l.hud;
            self.text_fitted(
                "Tessera",
                h.x,
                h.y + ty.t36,
                ty.t36,
                h.w,
                Weight::Bold,
                pal().ink,
            );
            let soft = alpha(pal().ink, 0.7);
            let mut y = h.y + ty.t36 + ty.t24 * 1.6;
            for line in [
                "A mosaic puzzle",
                "",
                "Esc  Pause",
                "M  Sound",
                "N  Music",
                "F  Motion",
                "Q  Quit",
            ] {
                self.text_fitted(line, h.x, y, ty.t12 * 1.1, h.w, Weight::Regular, soft);
                y += ty.t12 * 1.5;
            }
        }
    }
}

/// Seconds after the end before the results card comes in.
pub const RESULTS_DELAY: f32 = 0.6;
/// Seconds between title tiles being laid.
const TITLE_STEP: f32 = 0.14;
/// Seconds until the title is fully laid and the prompt comes in.
pub const TITLE_LAND: f32 = TITLE_STEP * 6.0 + 0.3;

fn format_time(seconds: f32) -> String {
    let s = seconds.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// A long stretch of time: `3 h 05 min`, or `12 min` under an hour.
fn format_duration(seconds: f64) -> String {
    let m = (seconds.max(0.0) / 60.0) as u64;
    if m < 60 {
        format!("{m} min")
    } else {
        format!("{} h {:02} min", m / 60, m % 60)
    }
}

/// The title screen's other screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    Gallery,
    Themes,
    Stats,
}

/// What the screens need to know besides the game.
pub struct View<'a> {
    /// The menu screen showing over the title, if any.
    pub menu: Option<Menu>,
    /// Watching the best game's replay.
    pub watching: bool,
    /// The stats, gallery, themes and replay kept across games.
    pub studio: &'a Studio,
    /// Seconds into the title screen, while it shows.
    pub title: Option<f32>,
    pub muted: bool,
    pub music: bool,
    pub reduced: bool,
    pub vibrate: bool,
    /// Playing with a finger: no key hints, taps instead of clicks.
    pub touch: bool,
    /// The smallest a button may be, in pixels (48 dp on a phone).
    pub button_h: f32,
    /// The saved best when this game began, to tell when it was beaten.
    pub best_before: u32,
}

/// One glazed tessera, its corners nudged a little by `seed` so no two are quite alike: a
/// glaze-coloured face with a lighter upper-left edge, a darker lower-right edge and a
/// soft sheen.
pub fn tessera(p: Vec2, cell: f32, color: Color, seed: (i32, i32), opacity: f32) {
    let (sx, sy) = seed;
    let g = cell * 0.07;
    let j = cell * 0.035;
    let corner = |i: u32, x: f32, y: f32| {
        vec2(
            x + (hash(sx, sy, i * 2) - 0.5) * 2.0 * j,
            y + (hash(sx, sy, i * 2 + 1) - 0.5) * 2.0 * j,
        )
    };
    let a = corner(0, p.x + g, p.y + g);
    let b = corner(1, p.x + cell - g, p.y + g);
    let c = corner(2, p.x + cell - g, p.y + cell - g);
    let d = corner(3, p.x + g, p.y + cell - g);
    // Each tile's glaze varies a touch, as fired tiles do.
    let tone = 0.94 + 0.08 * hash(sx, sy, 11);
    let face = Color::new(
        (color.r * tone).min(1.0),
        (color.g * tone).min(1.0),
        (color.b * tone).min(1.0),
        opacity,
    );
    let dark = alpha(mix(face, pal().bed, 0.35), opacity);
    let light = alpha(mix(face, pal().chalk, 0.3), opacity);
    // The bevel: the whole tile dark, a light upper-left, then the face inset.
    quad(a, b, c, d, dark);
    let e = cell * 0.06;
    let inset = |v: Vec2, dx: f32, dy: f32| v + vec2(dx, dy) * e;
    quad(a, b, inset(b, -1.0, 1.0), inset(d, 1.0, -1.0), light);
    quad(a, inset(b, -1.0, 1.0), inset(d, 1.0, -1.0), d, light);
    quad(
        inset(a, 1.0, 1.0),
        inset(b, -1.0, 1.0),
        inset(c, -1.0, -1.0),
        inset(d, 1.0, -1.0),
        face,
    );
    // Sheen: a pale sliver near the top-left.
    let s0 = inset(a, 1.6, 1.6);
    let sheen = alpha(pal().chalk, 0.22 * opacity);
    draw_triangle(
        s0,
        s0 + vec2(cell * 0.32, 0.0),
        s0 + vec2(0.0, cell * 0.32),
        sheen,
    );
}

/// The glint on a gilded tile: a four-pointed chalk-white star at its centre.
fn sparkle(p: Vec2, cell: f32, opacity: f32) {
    let c = p + Vec2::splat(cell / 2.0);
    let (long, short) = (cell * 0.26, cell * 0.06);
    let white = Color::new(1.0, 0.98, 0.9, 0.9 * opacity);
    for d in [vec2(1.0, 0.0), vec2(0.0, 1.0)] {
        let n = vec2(-d.y, d.x);
        draw_triangle(c - d * long, c + n * short, c + d * long, white);
        draw_triangle(c - d * long, c - n * short, c + d * long, white);
    }
}

/// A finished panel in `r`: its bed and frame in the theme it ended in, and its tiles.
fn mosaic(m: &Mosaic, r: Rect) {
    let p = &THEMES[m.theme].palette;
    draw_rectangle(r.x, r.y, r.w, r.h, p.border[0]);
    let f = r.w * 0.05;
    draw_rectangle(r.x + f, r.y + f, r.w - 2.0 * f, r.h - 2.0 * f, p.bed);
    let cell = (r.w - 2.0 * f) / SIZE as f32;
    for (i, c) in m.cells.iter().enumerate() {
        let Some(g) = c else { continue };
        let (x, y) = ((i % SIZE) as f32, (i / SIZE) as f32);
        let at = vec2(r.x + f + x * cell, r.y + f + y * cell);
        let gold = m.gilt >> i & 1 == 1;
        let color = if gold {
            GOLD
        } else {
            p.glazes[*g as usize % GLAZE_COUNT]
        };
        tessera(at, cell, color, (x as i32, y as i32 + 17), 1.0);
    }
}

/// Guide ticks at the four corners of `r`, `len` long.
fn corner_ticks(r: Rect, len: f32, w: f32, c: Color) {
    for (x, y, dx, dy) in [
        (r.x, r.y, 1.0, 1.0),
        (r.right(), r.y, -1.0, 1.0),
        (r.x, r.bottom(), 1.0, -1.0),
        (r.right(), r.bottom(), -1.0, -1.0),
    ] {
        draw_line(x, y, x + len * dx, y, w, c);
        draw_line(x, y, x, y + len * dy, w, c);
    }
}

fn quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, color: Color) {
    draw_triangle(a, b, c, color);
    draw_triangle(a, c, d, color);
}

/// The HUD's combo text, with the multiplier the last clear got (capped).
fn combo_label(game: &Game) -> String {
    format!("Combo ×{}", score::multiplier(game.combo.streak))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_are_grouped_in_threes() {
        assert_eq!(group_digits(0), "0");
        assert_eq!(group_digits(999), "999");
        assert_eq!(group_digits(1240), "1 240");
        assert_eq!(group_digits(1_234_567), "1 234 567");
    }

    #[test]
    fn hash_is_stable_and_in_range() {
        for i in 0..200 {
            let v = hash(i, i * 3 - 7, 5);
            assert!((0.0..=1.0).contains(&v));
            assert_eq!(v, hash(i, i * 3 - 7, 5));
        }
    }
}
