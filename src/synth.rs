//! Procedural sound effects for the mosaic studio. Every sound is synthesized at startup
//! into a mono 16-bit WAV in memory, so the game ships with no audio files. Pure code: no
//! macroquad, unit-testable.
//!
//! The studio's sounds: ceramic clinks as a piece is picked up, a soft press into the
//! mortar as it's laid, a wooden tock when it won't go, kiln chimes when a line sets,
//! marimba pings for a combo, and a hollow clay-pot note when the panel is full.

pub const RATE: u32 = 44_100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    Pick,
    Place,
    Reject,
    Clear1,
    Clear2,
    Clear3,
    /// Four or more lines at once.
    ClearBig,
    NewBest,
    GameOver,
    Pause,
    Resume,
    Start,
    /// The studio moves into a new theme.
    Theme,
    /// A gilded tile lifted: a high glittering shimmer.
    Gild,
}

impl Sfx {
    pub const ALL: [Sfx; 14] = [
        Sfx::Pick,
        Sfx::Place,
        Sfx::Reject,
        Sfx::Clear1,
        Sfx::Clear2,
        Sfx::Clear3,
        Sfx::ClearBig,
        Sfx::NewBest,
        Sfx::GameOver,
        Sfx::Pause,
        Sfx::Resume,
        Sfx::Start,
        Sfx::Theme,
        Sfx::Gild,
    ];

    /// The chime for clearing `lines` lines at once.
    pub fn clear(lines: u32) -> Sfx {
        match lines {
            0 | 1 => Sfx::Clear1,
            2 => Sfx::Clear2,
            3 => Sfx::Clear3,
            _ => Sfx::ClearBig,
        }
    }
}

/// Number of pre-rendered combo pings (each one a step higher in pitch).
pub const COMBO_STEPS: usize = 10;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Wave {
    Sine,
    Triangle,
    Noise,
    /// Sine plus inharmonic partials that decay faster, for a bell or chime.
    Bell,
    /// Partials at a fired tile's ratios, very short: a ceramic clink.
    Ceramic,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Tone {
    pub start: f32,
    pub dur: f32,
    pub f0: f32,
    pub f1: f32,
    wave: Wave,
    vol: f32,
    attack: f32,
    /// One-pole low-pass cutoff in Hz.
    lowpass: Option<f32>,
}

impl Tone {
    pub fn new(start: f32, dur: f32, f0: f32, f1: f32, wave: Wave, vol: f32) -> Self {
        Self {
            start,
            dur,
            f0,
            f1,
            wave,
            vol,
            attack: 0.002,
            lowpass: None,
        }
    }

    pub fn lp(mut self, hz: f32) -> Self {
        self.lowpass = Some(hz);
        self
    }

    pub fn attack(mut self, s: f32) -> Self {
        self.attack = s;
        self
    }
}

/// Frequency of a note, in semitones relative to A4 (440 Hz).
pub fn note(semitones: i32) -> f32 {
    440.0 * 2f32.powf(semitones as f32 / 12.0)
}

/// D major pentatonic from D5, the chimes' scale: D E F# A B.
const PENTATONIC: [i32; 5] = [5, 7, 9, 12, 14];

/// The `step`th note up the pentatonic scale, in semitones from A4.
fn pentatonic(step: usize) -> i32 {
    PENTATONIC[step % 5] + 12 * (step / 5) as i32
}

pub(crate) fn render_tones(tones: &[Tone]) -> Vec<f32> {
    let total = tones.iter().map(|t| t.start + t.dur).fold(0.0f32, f32::max);
    let len = (total * RATE as f32).ceil() as usize + 1;
    let mut out = vec![0.0f32; len];
    let mut noise_state: u32 = 0x1234_5678;

    for t in tones {
        let start = (t.start * RATE as f32) as usize;
        let n = (t.dur * RATE as f32) as usize;
        let decay_k = 6.9 / t.dur; // ~-60 dB by the end
        let fade = (0.004 * RATE as f32) as usize;
        let mut phase = 0.0f32;
        let mut lp_state = 0.0f32;
        let lp_alpha = t.lowpass.map(|hz| {
            let rc = 1.0 / (std::f32::consts::TAU * hz);
            let dt = 1.0 / RATE as f32;
            dt / (rc + dt)
        });

        for i in 0..n {
            let time = i as f32 / RATE as f32;
            let progress = i as f32 / n as f32;
            let freq = t.f0 * (t.f1 / t.f0).powf(progress);
            phase = (phase + freq / RATE as f32).fract();
            let p = phase * std::f32::consts::TAU;

            let mut s = match t.wave {
                Wave::Sine => p.sin(),
                Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
                Wave::Noise => {
                    noise_state ^= noise_state << 13;
                    noise_state ^= noise_state >> 17;
                    noise_state ^= noise_state << 5;
                    (noise_state as f32 / u32::MAX as f32) * 2.0 - 1.0
                }
                Wave::Ceramic => {
                    let fast = (-time * decay_k * 1.8).exp();
                    p.sin() * 0.6 + (p * 2.71).sin() * 0.35 * fast + (p * 5.13).sin() * 0.2 * fast
                }
                Wave::Bell => {
                    let fast = (-time * decay_k * 2.5).exp();
                    p.sin() * 0.7
                        + (p * 2.76).sin() * 0.25 * fast
                        + (p * 5.40).sin() * 0.12 * fast
                        + (p * 2.0).sin() * 0.15
                }
            };

            if let Some(a) = lp_alpha {
                lp_state += a * (s - lp_state);
                s = lp_state;
            }

            let attack = if t.attack > 0.0 {
                (time / t.attack).min(1.0)
            } else {
                1.0
            };
            let release = if i + fade > n {
                (n - i) as f32 / fade as f32
            } else {
                1.0
            };
            let body = (-time * decay_k).exp();
            let env = attack * body * release;

            if let Some(o) = out.get_mut(start + i) {
                *o += s * env * t.vol;
            }
        }
    }

    // Gentle soft clip so layered sounds never hard-clip.
    for s in &mut out {
        *s = s.tanh();
    }
    out
}

/// A kiln chime: `n` bell notes rising up the pentatonic scale from `from`.
fn chimes(from: usize, n: usize, gap: f32, vol: f32) -> Vec<Tone> {
    (0..n)
        .map(|i| {
            let f = note(pentatonic(from + i));
            Tone::new(i as f32 * gap, 0.9, f, f, Wave::Bell, vol)
        })
        .collect()
}

/// A hollow clay-pot note (an udu): a low tone that bends up as the air settles.
fn pot(start: f32, f: f32, vol: f32) -> Vec<Tone> {
    vec![
        Tone::new(start, 0.45, f * 0.8, f, Wave::Sine, vol).attack(0.01),
        Tone::new(start, 0.3, f * 1.6, f * 2.0, Wave::Sine, vol * 0.25).attack(0.01),
        Tone::new(start, 0.03, 1.0, 1.0, Wave::Noise, vol * 0.25).lp(1500.0),
    ]
}

/// A soft marimba-like blip.
fn blip(start: f32, semis: i32, vol: f32) -> Vec<Tone> {
    let f = note(semis);
    vec![
        Tone::new(start, 0.22, f, f, Wave::Sine, vol),
        Tone::new(start, 0.06, f * 4.0, f * 4.0, Wave::Sine, vol * 0.25),
    ]
}

pub fn render(sfx: Sfx) -> Vec<f32> {
    use Wave::*;
    let tones: Vec<Tone> = match sfx {
        // Picking tesserae out of the tray: two quick ceramic clinks.
        Sfx::Pick => vec![
            Tone::new(0.0, 0.09, 2350.0, 2300.0, Ceramic, 0.3),
            Tone::new(0.035, 0.07, 2900.0, 2850.0, Ceramic, 0.2),
            Tone::new(0.0, 0.01, 1.0, 1.0, Noise, 0.06).lp(8000.0),
        ],
        // Pressed into the mortar: a soft, damped thud with a faint clink.
        Sfx::Place => vec![
            Tone::new(0.0, 0.12, 240.0, 130.0, Sine, 0.45),
            Tone::new(0.0, 0.06, 1.0, 1.0, Noise, 0.22).lp(900.0),
            Tone::new(0.005, 0.07, 1800.0, 1780.0, Ceramic, 0.07),
        ],
        // It won't go: a dull wooden tock-tock, falling.
        Sfx::Reject => vec![
            Tone::new(0.0, 0.07, 420.0, 380.0, Triangle, 0.25).lp(1400.0),
            Tone::new(0.09, 0.09, 330.0, 290.0, Triangle, 0.25).lp(1200.0),
        ],
        Sfx::Clear1 => chimes(0, 2, 0.07, 0.24),
        Sfx::Clear2 => chimes(0, 3, 0.07, 0.24),
        Sfx::Clear3 => chimes(0, 4, 0.065, 0.23),
        // A big clear: the whole chime run, and a low pot note under it.
        Sfx::ClearBig => {
            let mut t = chimes(0, 6, 0.06, 0.22);
            t.extend(pot(0.0, 110.0, 0.4));
            t
        }
        // A new best: a bright run up, an octave above.
        Sfx::NewBest => chimes(5, 5, 0.09, 0.2),
        // The panel is full: two hollow pot notes falling, then a low chime.
        Sfx::GameOver => {
            let mut t = pot(0.0, 147.0, 0.55);
            t.extend(pot(0.35, 110.0, 0.55));
            let f = note(pentatonic(0) - 12);
            t.push(Tone::new(0.7, 1.6, f, f, Bell, 0.2));
            t
        }
        Sfx::Pause => {
            let mut t = blip(0.0, pentatonic(3), 0.25);
            t.extend(blip(0.09, pentatonic(1), 0.25));
            t
        }
        Sfx::Resume => {
            let mut t = blip(0.0, pentatonic(1), 0.25);
            t.extend(blip(0.09, pentatonic(3), 0.25));
            t
        }
        // A new panel: three chimes.
        Sfx::Start => chimes(0, 3, 0.12, 0.2),
        // Gold: quick high bells tumbling up and back, an octave over the clear chimes.
        Sfx::Gild => [10, 12, 14, 12, 15]
            .iter()
            .enumerate()
            .map(|(i, &step)| {
                let f = note(pentatonic(step));
                Tone::new(0.04 + i as f32 * 0.045, 0.5, f, f, Bell, 0.11)
            })
            .collect(),
        // A new room in the studio: a slow run of bells over two octaves, wider and
        // more unhurried than any clear's, on a soft swelling chord and a low pot note.
        Sfx::Theme => {
            let mut t = chimes(0, 10, 0.11, 0.16);
            for (i, semis) in [pentatonic(0) - 12, pentatonic(3) - 12, pentatonic(5) - 12]
                .into_iter()
                .enumerate()
            {
                let f = note(semis);
                t.push(
                    Tone::new(0.0, 1.8, f, f, Triangle, 0.09 - i as f32 * 0.02)
                        .attack(0.35)
                        .lp(1800.0),
                );
            }
            t.extend(pot(0.0, 98.0, 0.3));
            t
        }
    };
    render_tones(&tones)
}

/// A marimba-like ping for combo chains, one pentatonic step higher per link.
pub fn combo_ping(step: usize) -> Vec<f32> {
    let f = note(pentatonic(step + 3));
    render_tones(&[
        Tone::new(0.15, 0.35, f, f, Wave::Sine, 0.22),
        Tone::new(0.15, 0.08, f * 4.0, f * 4.0, Wave::Sine, 0.05),
        Tone::new(0.15, 0.25, f * 2.0, f * 2.0, Wave::Bell, 0.06),
    ])
}

/// Encode mono f32 samples (-1..1) as a 16-bit PCM WAV file.
pub fn to_wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // fmt chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &str, samples: &[f32]) {
        assert!(samples.len() > 100, "{name} too short");
        assert!(samples.iter().all(|s| s.is_finite()), "{name} has NaN/inf");
        let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(peak > 0.05, "{name} is silent (peak {peak})");
        assert!(peak <= 1.0, "{name} clips (peak {peak})");
        // Ends quietly, so there's no click.
        assert!(samples.last().unwrap().abs() < 0.01, "{name} ends abruptly");
    }

    #[test]
    fn every_sound_renders_cleanly() {
        for sfx in Sfx::ALL {
            check(&format!("{sfx:?}"), &render(sfx));
        }
        for step in 0..COMBO_STEPS {
            check(&format!("combo {step}"), &combo_ping(step));
        }
    }

    #[test]
    fn wav_round_trips_through_a_real_decoder() {
        let samples = render(Sfx::ClearBig);
        let wav = to_wav(&samples);
        let reader = hound::WavReader::new(std::io::Cursor::new(wav)).expect("valid wav");
        let spec = reader.spec();
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.sample_rate, RATE);
        assert_eq!(spec.bits_per_sample, 16);
        assert_eq!(reader.len() as usize, samples.len());
    }

    #[test]
    fn combo_pings_rise_in_pitch() {
        for s in 1..COMBO_STEPS {
            assert!(pentatonic(s) > pentatonic(s - 1));
        }
    }

    #[test]
    fn bigger_clears_get_bigger_chimes() {
        assert_eq!(Sfx::clear(1), Sfx::Clear1);
        assert_eq!(Sfx::clear(3), Sfx::Clear3);
        assert_eq!(Sfx::clear(6), Sfx::ClearBig);
        let len = |s| render(s).len();
        assert!(len(Sfx::Clear1) < len(Sfx::Clear2) && len(Sfx::Clear2) < len(Sfx::Clear3));
    }

    /// `SFX_DUMP_DIR=/some/dir cargo test dump_wavs -- --ignored` writes every effect as a .wav to audition.
    #[test]
    #[ignore]
    fn dump_wavs() {
        let dir = std::env::var("SFX_DUMP_DIR").expect("set SFX_DUMP_DIR");
        std::fs::create_dir_all(&dir).unwrap();
        for sfx in Sfx::ALL {
            let samples = render(sfx);
            let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
            println!(
                "{sfx:?}: {:.2}s peak {peak:.2} rms {rms:.3}",
                samples.len() as f32 / RATE as f32
            );
            std::fs::write(format!("{dir}/{sfx:?}.wav"), to_wav(&samples)).unwrap();
        }
        for step in 0..COMBO_STEPS {
            std::fs::write(format!("{dir}/combo{step}.wav"), to_wav(&combo_ping(step))).unwrap();
        }
    }
}
