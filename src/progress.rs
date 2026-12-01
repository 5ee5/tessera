//! What the studio keeps across games, beside `save` in the data folder:
//!
//! - `progress`: totals and records for the stats screen, the furthest theme reached (every
//!   theme up to it is unlocked) and the theme games start in;
//! - `gallery`: the best finished panels, each kept as its last board, to show as mosaics;
//! - `replay`: the best game's seed and moves, to watch it again.
//!
//! Only games played to the end count. Each file is text, written atomically, and a line
//! that can't be read is skipped, like `save`.

use std::fs;
use std::path::PathBuf;

use crate::core::game::Move;
use crate::core::{Game, SIZE};
use crate::platform;
use crate::save::write_atomic;
use crate::theme::{self, THEMES};

/// How many mosaics the gallery keeps: the best by score.
pub const GALLERY_SIZE: usize = 6;

/// Totals and records across every finished game.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Progress {
    pub games: u32,
    pub total_score: u64,
    pub best_score: u32,
    pub pieces: u64,
    pub lines: u64,
    pub biggest_clear: u32,
    pub best_streak: u32,
    pub gilded: u64,
    pub clean_beds: u64,
    /// Seconds played.
    pub time: f64,
    /// The furthest theme a game has reached; every theme up to it is unlocked.
    pub reached: usize,
    /// The theme games start in.
    pub home: usize,
}

impl Progress {
    /// Counts a finished game that reached theme `theme`.
    pub fn record(&mut self, game: &Game, theme: usize) {
        let s = &game.stats;
        self.games += 1;
        self.total_score += u64::from(game.score);
        self.best_score = self.best_score.max(game.score);
        self.pieces += u64::from(s.pieces);
        self.lines += u64::from(s.lines);
        self.biggest_clear = self.biggest_clear.max(s.biggest_clear);
        self.best_streak = self.best_streak.max(s.best_streak);
        self.gilded += u64::from(s.gilded);
        self.clean_beds += u64::from(s.clean_beds);
        self.time += f64::from(s.time);
        self.reached = self.reached.max(theme);
    }

    /// Takes in a best score kept from before progress was: it counts as the best, and the
    /// themes its score reaches are unlocked. Returns whether anything changed.
    pub fn adopt_best(&mut self, best: u32) -> bool {
        let before = (self.best_score, self.reached);
        self.best_score = self.best_score.max(best);
        self.reached = self.reached.max(theme::for_score(best));
        (self.best_score, self.reached) != before
    }

    /// Whether theme `i` may be chosen as home.
    pub fn unlocked(&self, i: usize) -> bool {
        i <= self.reached
    }

    pub fn average(&self) -> u32 {
        self.total_score
            .checked_div(u64::from(self.games))
            .unwrap_or(0) as u32
    }

    pub fn parse(text: &str) -> Self {
        let mut p = Progress::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let v = value.trim();
            let n = || v.parse::<u64>().ok();
            match key.trim() {
                "games" => p.games = n().map_or(p.games, |n| n as u32),
                "total_score" => p.total_score = n().unwrap_or(p.total_score),
                "best_score" => p.best_score = n().map_or(p.best_score, |n| n as u32),
                "pieces" => p.pieces = n().unwrap_or(p.pieces),
                "lines" => p.lines = n().unwrap_or(p.lines),
                "biggest_clear" => p.biggest_clear = n().map_or(p.biggest_clear, |n| n as u32),
                "best_streak" => p.best_streak = n().map_or(p.best_streak, |n| n as u32),
                "gilded" => p.gilded = n().unwrap_or(p.gilded),
                "clean_beds" => p.clean_beds = n().unwrap_or(p.clean_beds),
                "time" => p.time = v.parse().unwrap_or(p.time),
                "reached" => p.reached = n().map_or(p.reached, |n| n as usize),
                "home" => p.home = n().map_or(p.home, |n| n as usize),
                _ => {}
            }
        }
        let last = THEMES.len() - 1;
        p.reached = p.reached.min(last);
        p.home = p.home.min(p.reached);
        p
    }

    pub fn format(&self) -> String {
        format!(
            "games={}\ntotal_score={}\nbest_score={}\npieces={}\nlines={}\nbiggest_clear={}\n\
             best_streak={}\ngilded={}\nclean_beds={}\ntime={:.1}\nreached={}\nhome={}\n",
            self.games,
            self.total_score,
            self.best_score,
            self.pieces,
            self.lines,
            self.biggest_clear,
            self.best_streak,
            self.gilded,
            self.clean_beds,
            self.time,
            self.reached,
            self.home
        )
    }
}

/// A finished panel, as the gallery keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mosaic {
    pub score: u32,
    /// When it was finished, in seconds since 1970.
    pub when: u64,
    /// The theme it ended in, which it's shown in.
    pub theme: usize,
    /// The glaze of each cell by index `y * 8 + x`, or `None` where it's empty.
    pub cells: [Option<u8>; SIZE * SIZE],
    /// The gilded cells.
    pub gilt: u64,
}

impl Mosaic {
    pub fn of(game: &Game, theme: usize, when: u64) -> Self {
        Mosaic {
            score: game.score,
            when,
            theme,
            cells: std::array::from_fn(|i| game.board.glaze(i % SIZE, i / SIZE)),
            gilt: game.board.gilt(),
        }
    }

    /// One line: `score when theme cells gilt`, the cells a digit per glaze and `.` where
    /// empty.
    fn format(&self) -> String {
        let cells: String = self
            .cells
            .iter()
            .map(|c| c.map_or('.', |g| char::from(b'0' + g)))
            .collect();
        format!(
            "{} {} {} {} {:x}",
            self.score, self.when, self.theme, cells, self.gilt
        )
    }

    fn parse(line: &str) -> Option<Self> {
        let mut f = line.split_whitespace();
        let score = f.next()?.parse().ok()?;
        let when = f.next()?.parse().ok()?;
        let theme = f.next()?.parse::<usize>().ok()?.min(THEMES.len() - 1);
        let text = f.next()?.as_bytes();
        let gilt = u64::from_str_radix(f.next()?, 16).ok()?;
        if text.len() != SIZE * SIZE {
            return None;
        }
        let mut cells = [None; SIZE * SIZE];
        for (c, &b) in cells.iter_mut().zip(text) {
            *c = match b {
                b'.' => None,
                b'0'..=b'9' => Some(b - b'0'),
                _ => return None,
            };
        }
        Some(Mosaic {
            score,
            when,
            theme,
            cells,
            gilt,
        })
    }
}

/// The best finished panels, highest score first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gallery(pub Vec<Mosaic>);

impl Gallery {
    /// Hangs `m` if it's among the best. Returns whether it was.
    pub fn offer(&mut self, m: Mosaic) -> bool {
        // Ties go to the earlier panel.
        let at = self.0.partition_point(|o| o.score >= m.score);
        if at >= GALLERY_SIZE {
            return false;
        }
        self.0.insert(at, m);
        self.0.truncate(GALLERY_SIZE);
        true
    }

    pub fn parse(text: &str) -> Self {
        let mut g = Gallery::default();
        for m in text.lines().filter_map(Mosaic::parse) {
            g.offer(m);
        }
        g
    }

    pub fn format(&self) -> String {
        self.0.iter().map(|m| m.format() + "\n").collect()
    }
}

/// A game that can be played again move for move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    pub seed: u64,
    pub moves: Vec<Move>,
    pub score: u32,
}

impl Replay {
    pub fn of(game: &Game) -> Self {
        Replay {
            seed: game.seed,
            moves: game.moves.clone(),
            score: game.score,
        }
    }

    /// Plays it through, headless, and keeps it only if it still comes to its score: rules
    /// changed since it was recorded would make it play out differently.
    pub fn checked(self) -> Option<Self> {
        let mut g = Game::new(self.seed, 0);
        for m in &self.moves {
            if !g.try_place(m.slot as usize, i32::from(m.x), i32::from(m.y)) {
                return None;
            }
        }
        (g.score == self.score).then_some(self)
    }

    /// `seed score` on the first line, then the moves as `slot x y` triples of digits,
    /// space-separated.
    pub fn format(&self) -> String {
        let moves: Vec<String> = self
            .moves
            .iter()
            .map(|m| format!("{}{}{}", m.slot, m.x, m.y))
            .collect();
        format!("{} {}\n{}\n", self.seed, self.score, moves.join(" "))
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let mut head = lines.next()?.split_whitespace();
        let seed = head.next()?.parse().ok()?;
        let score = head.next()?.parse().ok()?;
        let moves = lines
            .next()
            .unwrap_or("")
            .split_whitespace()
            .map(|t| match t.as_bytes() {
                &[s, x, y] if s.is_ascii_digit() && x.is_ascii_digit() && y.is_ascii_digit() => {
                    Some(Move {
                        slot: s - b'0',
                        x: x - b'0',
                        y: y - b'0',
                    })
                }
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Replay { seed, moves, score })
    }
}

/// Everything kept across games.
#[derive(Clone, Debug, Default)]
pub struct Studio {
    pub progress: Progress,
    pub gallery: Gallery,
    pub replay: Option<Replay>,
}

impl Studio {
    pub fn load() -> Self {
        let read = |name: &str| file(name).and_then(|p| fs::read_to_string(p).ok());
        Studio {
            progress: read("progress").map_or_else(Progress::default, |t| Progress::parse(&t)),
            gallery: read("gallery").map_or_else(Gallery::default, |t| Gallery::parse(&t)),
            replay: read("replay")
                .and_then(|t| Replay::parse(&t))
                .and_then(Replay::checked),
        }
    }

    /// Counts a finished game that ended in theme `theme`, at `when` (seconds since 1970),
    /// and writes what changed. Failing to write is not fatal.
    pub fn finish(&mut self, game: &Game, theme: usize, when: u64) {
        self.progress.record(game, theme);
        write("progress", &self.progress.format());
        if self.gallery.offer(Mosaic::of(game, theme, when)) {
            write("gallery", &self.gallery.format());
        }
        if self.replay.as_ref().is_none_or(|r| game.score > r.score) {
            let r = Replay::of(game);
            write("replay", &r.format());
            self.replay = Some(r);
        }
    }

    /// Takes in the best score kept in `save` from before progress was, writing progress if
    /// that changes it.
    pub fn adopt_best(&mut self, best: u32) {
        if self.progress.adopt_best(best) {
            write("progress", &self.progress.format());
        }
    }

    /// Sets the theme games start in, if it's unlocked.
    pub fn set_home(&mut self, home: usize) {
        if self.progress.unlocked(home) {
            self.progress.home = home;
            write("progress", &self.progress.format());
        }
    }
}

fn file(name: &str) -> Option<PathBuf> {
    platform::data_dir().map(|dir| dir.join(name))
}

fn write(name: &str, text: &str) {
    if let Some(p) = file(name) {
        let _ = write_atomic(&p, text.as_bytes());
    }
}

/// A day of the calendar from seconds since 1970, as `(year, month 1–12, day 1–31)`.
pub fn civil_date(when: u64) -> (i64, u32, u32) {
    // Howard Hinnant's days-to-civil algorithm.
    let z = (when / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// `when` as `30 Nov 2026`.
pub fn format_date(when: u64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (y, m, d) = civil_date(when);
    format!("{d} {} {y}", MONTHS[m as usize - 1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::board::{positions, Lines};
    use crate::core::TRAY;

    /// A finished game, played greedily from `seed`.
    fn played(seed: u64) -> Game {
        let mut g = Game::new(seed, 0);
        while !g.is_over() {
            let placed = (0..TRAY).any(|slot| {
                let Some(s) = g.shape(slot) else { return false };
                let bits = g.board.bits();
                positions(bits, s)
                    .max_by_key(|&(_, _, m)| Lines::of(bits | m).count())
                    .is_some_and(|(x, y, _)| g.try_place(slot, x as i32, y as i32))
            });
            assert!(placed);
        }
        g
    }

    #[test]
    fn progress_adds_up_games_and_round_trips() {
        let (a, b) = (played(3), played(4));
        let mut p = Progress::default();
        p.record(&a, 2);
        p.record(&b, 1);
        assert_eq!(p.games, 2);
        assert_eq!(p.total_score, u64::from(a.score + b.score));
        assert_eq!(p.best_score, a.score.max(b.score));
        assert_eq!(p.lines, u64::from(a.stats.lines + b.stats.lines));
        assert_eq!(p.reached, 2);
        assert!(p.unlocked(2) && !p.unlocked(3));
        p.home = 1;
        let back = Progress::parse(&p.format());
        assert_eq!(back.games, p.games);
        assert_eq!((back.reached, back.home), (2, 1));
        assert!((back.time - p.time).abs() < 0.1);
    }

    #[test]
    fn an_older_best_counts_and_unlocks_the_themes_it_reached() {
        let mut p = Progress::default();
        assert!(p.adopt_best(THEMES[3].from + 1));
        assert_eq!((p.best_score, p.reached), (THEMES[3].from + 1, 3));
        // Nothing new the second time, and a lower best changes nothing.
        assert!(!p.adopt_best(THEMES[3].from + 1));
        assert!(!p.adopt_best(10));
        assert_eq!(p.reached, 3);
    }

    #[test]
    fn progress_ignores_bad_lines_and_keeps_home_unlocked() {
        let p = Progress::parse("games=x\nreached=99\nhome=99\nnonsense\n");
        assert_eq!(p.games, 0);
        assert_eq!(p.reached, THEMES.len() - 1);
        assert_eq!(p.home, p.reached);
        assert_eq!(Progress::parse("reached=1\nhome=5\n").home, 1);
    }

    #[test]
    fn the_gallery_keeps_the_best_and_round_trips() {
        let g = played(5);
        let mut gallery = Gallery::default();
        for (i, score) in [300, 900, 100, 500, 700, 200, 800, 400, 600, 1000, 50]
            .into_iter()
            .enumerate()
        {
            let mut m = Mosaic::of(&g, 2, 1_700_000_000 + i as u64);
            m.score = score;
            gallery.offer(m);
        }
        let scores: Vec<u32> = gallery.0.iter().map(|m| m.score).collect();
        assert_eq!(scores, [1000, 900, 800, 700, 600, 500]);
        assert_eq!(Gallery::parse(&gallery.format()), gallery);
        // The board survives the trip, glazes and gold and all.
        let m = gallery.0[0];
        assert_eq!(
            m.cells,
            std::array::from_fn(|i| g.board.glaze(i % 8, i / 8))
        );
        assert_eq!(m.gilt, g.board.gilt());
        assert!(Gallery::parse("12 1 0 ...\nnot a mosaic\n").0.is_empty());
    }

    #[test]
    fn a_replay_round_trips_and_plays_back_to_its_score() {
        let g = played(6);
        let r = Replay::of(&g);
        let back = Replay::parse(&r.format()).unwrap();
        assert_eq!(back, r);
        assert_eq!(back.clone().checked(), Some(back));
        // One that no longer comes to its score is dropped.
        let wrong = Replay {
            score: g.score + 1,
            ..r.clone()
        };
        assert_eq!(wrong.checked(), None);
        assert_eq!(Replay::parse("1 2\n0a1\n"), None);
    }

    #[test]
    fn dates_read_as_the_calendar() {
        assert_eq!(civil_date(0), (1970, 1, 1));
        assert_eq!(civil_date(951_782_400), (2000, 2, 29));
        assert_eq!(format_date(1_795_996_800), "30 Nov 2026");
    }
}
