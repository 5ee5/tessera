//! Procedurally synthesized background music: an original 16-bar piece in D major, an
//! unhurried 4/4 at 128 bpm with a Mediterranean lilt. It's rendered as four stems that loop
//! in sync, and the game fades them in and out as the panel fills with tiles. Pure code: no
//! macroquad, unit-testable.
//!
//! The band:
//! - **Base:** a plucked nylon-string guitar (Karplus–Strong) picking the chords, with a
//!   soft bass under the thumb.
//! - **Marimba:** light dyads on the off-beats and a run every fourth bar.
//! - **Clay:** pot percussion. An udu's hollow bloops, a seed shaker and little clay taps.
//! - **Lead:** an ocarina with breath and a slow vibrato, carrying the tune.

use crate::synth::RATE;

/// An eighth note at 128 bpm, a bar of eight of them, and 16 bars: 30 s.
pub const EIGHTH: f32 = 60.0 / 128.0 / 2.0;
pub const BAR: f32 = EIGHTH * 8.0;
pub const BARS: usize = 16;
pub const LOOP_SECONDS: f32 = BAR * BARS as f32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stem {
    Base,
    Marimba,
    Clay,
    Lead,
}

impl Stem {
    pub const ALL: [Stem; 4] = [Stem::Base, Stem::Marimba, Stem::Clay, Stem::Lead];
}

/// The score at which the marimba joins in full.
pub const MARIMBA_SCORE: u32 = 2500;
/// The score at which the ocarina takes up the tune.
pub const LEAD_SCORE: u32 = 8000;

/// Target stem volumes (in `Stem::ALL` order) for the game's state. The guitar always
/// plays. The marimba comes in softly and fills out with the score. The clay percussion
/// lifts while a combo is going, and the ocarina comes in once the score passes
/// `LEAD_SCORE`. Paused, it all drops back; at the end, it fades away.
pub fn target_mix(score: u32, streak: u32, paused: bool, over: bool) -> [f32; 4] {
    if over {
        return [0.0; 4];
    }
    let marimba = if score >= MARIMBA_SCORE { 1.0 } else { 0.5 };
    let clay = if streak > 0 { 1.0 } else { 0.45 };
    let lead = if score >= LEAD_SCORE { 1.0 } else { 0.0 };
    let mut mix = [1.0, marimba, clay, lead];
    if paused {
        for v in &mut mix {
            *v *= 0.3;
        }
    }
    mix
}

/// The title screen's mix: the guitar and marimba alone.
pub const TITLE_MIX: [f32; 4] = [1.0, 1.0, 0.0, 0.0];

// ---------- harmony and melody ----------

/// A chord: its root as a pitch in semitones from A4, its intervals, and the bass note's
/// pitch class if it isn't the root.
#[derive(Clone, Copy)]
struct Chord {
    root: i32,
    intervals: [i32; 4],
    bass: Option<i32>,
}

const fn chord(root: i32, intervals: [i32; 4]) -> Chord {
    Chord {
        root,
        intervals,
        bass: None,
    }
}

const MAJ7: [i32; 4] = [0, 4, 7, 11];
const MIN7: [i32; 4] = [0, 3, 7, 10];
const DOM7: [i32; 4] = [0, 4, 7, 10];
const SUS7: [i32; 4] = [0, 5, 7, 10];

// Pitch classes, as semitones from A.
const A: i32 = 0;
const B: i32 = 2;
const D: i32 = 5;
const E: i32 = 7;
const FS: i32 = 9;
const G: i32 = 10;

#[rustfmt::skip]
const PROGRESSION: [Chord; BARS] = [
    chord(D, MAJ7), chord(B, MIN7), chord(G, MAJ7), chord(A, SUS7),
    chord(D, MAJ7), chord(FS, MIN7), chord(G, MAJ7), chord(A, SUS7),
    chord(E, MIN7), chord(FS, MIN7), chord(G, MAJ7),
    Chord { root: D, intervals: MAJ7, bass: Some(FS) },
    chord(E, MIN7), chord(G, MAJ7), chord(A, SUS7), chord(A, DOM7),
];

/// `v` moved by octaves into `lo..lo + 12`.
fn into_octave(v: i32, lo: i32) -> i32 {
    lo + (v - lo).rem_euclid(12)
}

impl Chord {
    /// The bass note, between D2 and C#3.
    fn bass(self) -> i32 {
        into_octave(self.bass.unwrap_or(self.root), -31)
    }

    /// The four chord tones between A3 and G#4, low to high, for the guitar.
    fn voicing(self) -> [i32; 4] {
        let mut v = self.intervals.map(|i| into_octave(self.root + i, -12));
        v.sort();
        v
    }
}

// Pitches relative to A4.
const D5: i32 = 5;
const E5: i32 = 7;
const FS5: i32 = 9;
const G5: i32 = 10;
const A5: i32 = 12;
const B5: i32 = 14;
const CS6: i32 = 16;
const D6: i32 = 17;

/// The ocarina's tune: (bar, start eighth 0..8, length in eighths, pitch).
#[rustfmt::skip]
const MELODY: &[(usize, usize, usize, i32)] = &[
    (0, 0, 2, FS5), (0, 2, 2, A5), (0, 4, 3, CS6),
    (1, 0, 3, B5), (1, 3, 1, A5), (1, 4, 4, FS5),
    (2, 0, 2, G5), (2, 2, 2, B5), (2, 4, 2, D6), (2, 6, 2, B5),
    (3, 0, 6, A5),
    (4, 0, 2, FS5), (4, 2, 1, E5), (4, 3, 1, FS5), (4, 4, 4, A5),
    (5, 0, 3, CS6), (5, 3, 1, B5), (5, 4, 2, A5), (5, 6, 2, FS5),
    (6, 0, 2, G5), (6, 2, 2, FS5), (6, 4, 2, E5), (6, 6, 2, D5),
    (7, 0, 6, E5),
    (8, 0, 2, G5), (8, 2, 2, B5), (8, 4, 3, D6),
    (9, 0, 2, CS6), (9, 2, 2, A5), (9, 4, 4, FS5),
    (10, 0, 3, B5), (10, 3, 1, A5), (10, 4, 2, G5), (10, 6, 2, FS5),
    (11, 0, 4, A5), (11, 4, 4, FS5),
    (12, 0, 2, E5), (12, 2, 2, G5), (12, 4, 2, B5), (12, 6, 2, D6),
    (13, 0, 3, D6), (13, 3, 1, B5), (13, 4, 4, G5),
    (14, 0, 2, A5), (14, 2, 2, B5), (14, 4, 2, A5), (14, 6, 2, E5),
    (15, 0, 4, CS6), (15, 4, 2, B5), (15, 6, 2, A5),
];

fn freq(semitones_from_a4: i32) -> f32 {
    440.0 * 2f32.powf(semitones_from_a4 as f32 / 12.0)
}

fn at(bar: usize, eighth: usize) -> f32 {
    bar as f32 * BAR + eighth as f32 * EIGHTH
}

fn loop_len() -> usize {
    (LOOP_SECONDS * RATE as f32).round() as usize
}

// ---------- instruments ----------

fn lp_alpha(hz: f32) -> f32 {
    let rc = 1.0 / (std::f32::consts::TAU * hz);
    let dt = 1.0 / RATE as f32;
    dt / (rc + dt)
}

struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// Adds `n` samples from `sample(i)` at `start` seconds, wrapping round the loop so tails
/// carry over the seam.
fn add(buf: &mut [f32], start: f32, n: usize, mut sample: impl FnMut(usize) -> f32) {
    let len = buf.len();
    let s = (start * RATE as f32) as usize;
    for i in 0..n {
        buf[(s + i) % len] += sample(i);
    }
}

/// A plucked nylon string: Karplus–Strong, a delay line of filtered noise that averages
/// itself down, which gives a string's bright attack and mellow decay.
fn pluck(buf: &mut [f32], start: f32, f: f32, vol: f32, dur: f32, noise: &mut Noise) {
    let period = (RATE as f32 / f).round().max(2.0) as usize;
    // Soft noise for the excitation: a nylon string and a fingertip, not a pick.
    let a = lp_alpha(f * 6.0);
    let mut lp = 0.0;
    let mut line: Vec<f32> = (0..period)
        .map(|_| {
            lp += a * (noise.next() - lp);
            lp
        })
        .collect();
    // Decay per pass so it's down about 60 dB by `dur`.
    let passes = dur * f;
    let damp = (0.001f32).powf(1.0 / passes.max(1.0));
    let n = (dur * RATE as f32) as usize;
    let mut idx = 0;
    add(buf, start, n, |i| {
        let next = (idx + 1) % period;
        let out = line[idx];
        line[idx] = 0.5 * (line[idx] + line[next]) * damp;
        idx = next;
        let fade = (1.0 - i as f32 / n as f32).min(1.0);
        out * vol * fade
    });
}

/// A soft sine bass note.
fn bass(buf: &mut [f32], start: f32, f: f32, vol: f32, dur: f32) {
    let n = (dur * RATE as f32) as usize;
    add(buf, start, n, |i| {
        let t = i as f32 / RATE as f32;
        let p = t * f * std::f32::consts::TAU;
        let env = (t / 0.01).min(1.0) * (-t * 3.0).exp() * (1.0 - i as f32 / n as f32);
        (p.sin() + 0.2 * (2.0 * p).sin()) * env * vol
    });
}

/// A marimba bar: a sine with the bar's strong 4× partial, both dying away quickly.
fn marimba(buf: &mut [f32], start: f32, f: f32, vol: f32) {
    let dur = 0.7;
    let n = (dur * RATE as f32) as usize;
    add(buf, start, n, |i| {
        let t = i as f32 / RATE as f32;
        let p = t * f * std::f32::consts::TAU;
        let body = p.sin() * (-t * 6.0).exp();
        let partial = (p * 3.93).sin() * 0.3 * (-t * 30.0).exp();
        let attack = (t / 0.002).min(1.0);
        (body + partial) * attack * vol * (1.0 - i as f32 / n as f32)
    });
}

/// An udu's bloop: a hollow low tone that bends up, from air pushed through the pot's mouth.
fn udu(buf: &mut [f32], start: f32, f: f32, vol: f32) {
    let dur = 0.4;
    let n = (dur * RATE as f32) as usize;
    let mut phase = 0.0f32;
    add(buf, start, n, |i| {
        let t = i as f32 / RATE as f32;
        let bend = f * (0.75 + 0.25 * (1.0 - (-t * 18.0).exp()));
        phase = (phase + bend / RATE as f32).fract();
        let env = (t / 0.006).min(1.0) * (-t * 9.0).exp() * (1.0 - i as f32 / n as f32);
        (phase * std::f32::consts::TAU).sin() * env * vol
    });
}

/// A tap on the pot's shoulder: short, dry and a little ringing.
fn tap(buf: &mut [f32], start: f32, f: f32, vol: f32, noise: &mut Noise) {
    let n = (0.12 * RATE as f32) as usize;
    let a = lp_alpha(3000.0);
    let mut lp = 0.0f32;
    add(buf, start, n, |i| {
        let t = i as f32 / RATE as f32;
        lp += a * (noise.next() - lp);
        let ring = (t * f * std::f32::consts::TAU).sin() * 0.5;
        (ring + lp) * (-t * 40.0).exp() * vol * (1.0 - i as f32 / n as f32)
    });
}

/// A seed shaker: high-passed noise with a quick swell and fall.
fn shaker(buf: &mut [f32], start: f32, vol: f32, noise: &mut Noise) {
    let n = (0.09 * RATE as f32) as usize;
    let a = lp_alpha(5000.0);
    let mut lp = 0.0f32;
    add(buf, start, n, |i| {
        let t = i as f32 / RATE as f32;
        let x = noise.next();
        lp += a * (x - lp);
        let env = (t / 0.015).min(1.0) * (-t * 45.0).exp();
        (x - lp) * env * vol
    });
}

/// An ocarina note: a nearly pure tone with breath noise and a vibrato that grows in.
fn ocarina(buf: &mut [f32], start: f32, f: f32, gate: f32, vol: f32, noise: &mut Noise) {
    let release = 0.08;
    let n = ((gate + release) * RATE as f32) as usize;
    let breath_a = lp_alpha(2500.0);
    let tone_a = lp_alpha(2200.0);
    let (mut phase, mut breath, mut lp) = (0.0f32, 0.0f32, 0.0f32);
    add(buf, start, n, |i| {
        let t = i as f32 / RATE as f32;
        let depth = 0.12 * ((t - 0.15).max(0.0) * 4.0).min(1.0);
        let vib = 2f32.powf(depth * (t * std::f32::consts::TAU * 5.2).sin() / 12.0);
        phase = (phase + f * vib / RATE as f32).fract();
        let p = phase * std::f32::consts::TAU;
        breath += breath_a * (noise.next() - breath);
        let s = p.sin() + 0.06 * (2.0 * p).sin() + breath * 0.25;
        lp += tone_a * (s - lp);
        let env = if t < gate {
            (t / 0.04).min(1.0) * (1.0 - 0.15 * (t / gate))
        } else {
            0.85 * (1.0 - (t - gate) / release).max(0.0)
        };
        lp * env * vol
    });
}

/// A feedback echo, wrapped round the loop.
fn echo(buf: &mut [f32], delay: f32, feedback: f32, mix: f32) {
    let len = buf.len();
    let d = (delay * RATE as f32) as usize;
    let dry = buf.to_vec();
    let mut wet = dry.clone();
    for _ in 0..3 {
        for i in 0..len {
            let j = (i + len - d) % len;
            wet[i] = dry[i] + wet[j] * feedback;
        }
    }
    for i in 0..len {
        buf[i] = dry[i] + (wet[i] - dry[i]) * mix;
    }
}

fn finish(buf: &mut [f32]) {
    for s in buf.iter_mut() {
        *s = s.tanh();
    }
}

// ---------- stems ----------

/// The guitar picks: thumb on the bass at 1 and 3, fingers rolling through the chord.
const FINGERS: [usize; 6] = [1, 2, 3, 2, 1, 3];

fn render_base() -> Vec<f32> {
    let mut buf = vec![0.0; loop_len()];
    let mut noise = Noise(0x6017_A5ED);
    for (bar, &c) in PROGRESSION.iter().enumerate() {
        let v = c.voicing();
        let root = c.bass();
        pluck(&mut buf, at(bar, 0), freq(root + 12), 0.32, 1.6, &mut noise);
        pluck(&mut buf, at(bar, 4), freq(root + 19), 0.26, 1.4, &mut noise);
        for (k, eighth) in [1usize, 2, 3, 5, 6, 7].into_iter().enumerate() {
            let accent = if eighth == 2 || eighth == 6 {
                0.22
            } else {
                0.17
            };
            pluck(
                &mut buf,
                at(bar, eighth),
                freq(v[FINGERS[k]]),
                accent,
                1.1,
                &mut noise,
            );
        }
        bass(&mut buf, at(bar, 0), freq(root), 0.4, EIGHTH * 3.0);
        bass(&mut buf, at(bar, 3), freq(root + 7), 0.22, EIGHTH * 1.5);
        bass(&mut buf, at(bar, 4), freq(root), 0.3, EIGHTH * 3.5);
    }
    echo(&mut buf, EIGHTH * 3.0, 0.18, 0.25);
    finish(&mut buf);
    buf
}

fn render_marimba() -> Vec<f32> {
    let mut buf = vec![0.0; loop_len()];
    for (bar, &c) in PROGRESSION.iter().enumerate() {
        let v = c.voicing().map(|t| t + 12);
        // Dyads on the off-beats: the top two tones, then the middle two.
        for (eighth, pair) in [(3usize, [2, 3]), (7, [1, 2])] {
            for i in pair {
                marimba(&mut buf, at(bar, eighth), freq(v[i]), 0.16);
            }
        }
        // Every fourth bar, a run up the chord into the next phrase.
        if bar % 4 == 3 {
            for (k, eighth) in [4usize, 5, 6].into_iter().enumerate() {
                marimba(&mut buf, at(bar, eighth), freq(v[k + 1]), 0.17);
            }
        }
    }
    echo(&mut buf, EIGHTH * 3.0, 0.25, 0.35);
    finish(&mut buf);
    buf
}

fn render_clay() -> Vec<f32> {
    let mut buf = vec![0.0; loop_len()];
    let mut noise = Noise(0xC1A7_9077);
    for bar in 0..BARS {
        udu(&mut buf, at(bar, 0), 95.0, 0.52);
        udu(&mut buf, at(bar, 3), 150.0, 0.3);
        udu(&mut buf, at(bar, 5), 95.0, 0.34);
        tap(&mut buf, at(bar, 2), 820.0, 0.16, &mut noise);
        tap(&mut buf, at(bar, 6), 760.0, 0.2, &mut noise);
        for eighth in 0..8 {
            let accent = if eighth % 2 == 1 { 0.3 } else { 0.16 };
            shaker(&mut buf, at(bar, eighth), accent, &mut noise);
        }
        // A little roll of taps into each new phrase.
        if bar % 4 == 3 {
            for (k, eighth) in [6usize, 7].into_iter().enumerate() {
                tap(
                    &mut buf,
                    at(bar, eighth) + EIGHTH * 0.5,
                    900.0 + k as f32 * 120.0,
                    0.18,
                    &mut noise,
                );
            }
        }
    }
    finish(&mut buf);
    buf
}

fn render_lead() -> Vec<f32> {
    let mut buf = vec![0.0; loop_len()];
    let mut noise = Noise(0x0CA2_1A40);
    for &(bar, start, len, semis) in MELODY {
        let gate = len as f32 * EIGHTH * 0.92;
        ocarina(&mut buf, at(bar, start), freq(semis), gate, 0.2, &mut noise);
    }
    echo(&mut buf, EIGHTH * 2.0, 0.25, 0.3);
    finish(&mut buf);
    buf
}

pub fn render(stem: Stem) -> Vec<f32> {
    match stem {
        Stem::Base => render_base(),
        Stem::Marimba => render_marimba(),
        Stem::Clay => render_clay(),
        Stem::Lead => render_lead(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loop_is_about_thirty_seconds() {
        assert!((LOOP_SECONDS - 30.0).abs() < 0.01, "{LOOP_SECONDS}");
    }

    #[test]
    fn stems_are_exactly_one_loop_long_and_clean() {
        for stem in Stem::ALL {
            let s = render(stem);
            assert_eq!(s.len(), loop_len(), "{stem:?}");
            assert!(s.iter().all(|x| x.is_finite()), "{stem:?}");
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(peak > 0.05 && peak <= 1.0, "{stem:?} peak {peak}");
        }
    }

    #[test]
    fn loop_seam_is_continuous() {
        // Tails wrap into the start, so the jump across the seam is no bigger than
        // ordinary sample-to-sample movement inside the loop.
        for stem in Stem::ALL {
            let s = render(stem);
            let seam = (s[s.len() - 1] - s[0]).abs();
            let typical = s
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0f32, f32::max);
            assert!(
                seam <= typical,
                "{stem:?} seam {seam} vs max step {typical}"
            );
        }
    }

    #[test]
    fn melody_fits_its_bars_and_never_overlaps() {
        let mut last_end = 0.0f32;
        for &(bar, start, len, _) in MELODY {
            assert!(bar < BARS);
            assert!(start + len <= 8, "note overruns bar {bar}");
            let s = at(bar, start);
            assert!(s >= last_end - 1e-4, "overlapping notes in bar {bar}");
            last_end = s + len as f32 * EIGHTH;
        }
    }

    #[test]
    fn every_melody_note_is_in_d_major() {
        // D major's pitch classes, as semitones from A: A B C# D E F# G.
        let scale = [0, 2, 4, 5, 7, 9, 10];
        for &(bar, _, _, p) in MELODY {
            assert!(scale.contains(&p.rem_euclid(12)), "bar {bar}: {p}");
        }
    }

    #[test]
    fn voicings_stay_in_range() {
        for c in PROGRESSION {
            assert!((-31..-19).contains(&c.bass()));
            let v = c.voicing();
            assert!(v.iter().all(|t| (-12..0).contains(t)), "{v:?}");
            assert!(v.windows(2).all(|w| w[0] < w[1]));
        }
    }

    #[test]
    fn mix_builds_with_the_score_and_the_combo() {
        assert_eq!(target_mix(0, 0, false, false), [1.0, 0.5, 0.45, 0.0]);
        assert_eq!(
            target_mix(MARIMBA_SCORE, 0, false, false),
            [1.0, 1.0, 0.45, 0.0]
        );
        assert_eq!(target_mix(0, 2, false, false)[2], 1.0);
        assert_eq!(target_mix(LEAD_SCORE, 1, false, false), [1.0; 4]);
        assert_eq!(target_mix(LEAD_SCORE, 1, false, true), [0.0; 4]);
        let paused = target_mix(LEAD_SCORE, 1, true, false);
        assert!(paused.iter().all(|&v| (v - 0.3).abs() < 1e-6));
    }

    /// `SFX_DUMP_DIR=/some/dir cargo test --release dump_music -- --ignored` writes each stem
    /// and a full mix as .wav files to audition.
    #[test]
    #[ignore]
    fn dump_music() {
        let dir = std::env::var("SFX_DUMP_DIR").expect("set SFX_DUMP_DIR");
        std::fs::create_dir_all(&dir).unwrap();
        let t = std::time::Instant::now();
        let stems: Vec<Vec<f32>> = Stem::ALL.iter().map(|&s| render(s)).collect();
        println!("rendered {} stems in {:?}", stems.len(), t.elapsed());
        for (stem, samples) in Stem::ALL.iter().zip(&stems) {
            let peak = samples.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
            println!("{stem:?}: peak {peak:.2} rms {rms:.3}");
            let path = format!("{dir}/music_{stem:?}.wav");
            std::fs::write(path, crate::synth::to_wav(samples)).unwrap();
        }
        let mut mix = vec![0.0f32; loop_len()];
        for samples in &stems {
            for (m, x) in mix.iter_mut().zip(samples) {
                *m += x * 0.55;
            }
        }
        let peak = mix.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        println!("full mix peak {peak:.2}");
        let mix: Vec<f32> = mix.iter().map(|x| x.tanh()).collect();
        std::fs::write(
            format!("{dir}/music_full_mix.wav"),
            crate::synth::to_wav(&mix),
        )
        .unwrap();
    }
}
