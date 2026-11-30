//! The best score and settings, in `save` in the folder `platform::data_dir` gives.
//!
//! The file is `key=value` lines, so it's readable and later versions can add keys. Lines
//! it doesn't know, or can't read, are skipped. Writes are atomic: the new contents go to
//! `save.tmp` beside it, are flushed to disk, and then renamed over the old file, so a crash
//! or a full disk mid-write leaves the old save, never half of one.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::platform;

const FILE: &str = "save";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Save {
    pub best: u32,
    /// All sound off.
    pub muted: bool,
    pub music: bool,
    /// No easing, flying tiles or shake.
    pub reduced_motion: bool,
    /// Buzz on placing and clearing (touch screens).
    pub vibrate: bool,
}

impl Save {
    /// A first run: no best yet, sound on, and motion as the platform suggests.
    pub fn new(reduced_motion: bool) -> Self {
        Self {
            best: 0,
            muted: false,
            music: true,
            reduced_motion,
            vibrate: true,
        }
    }

    /// Reads a save file's text over the defaults.
    pub fn parse(text: &str, defaults: Save) -> Save {
        let mut s = defaults;
        let flag = |v: &str| match v {
            "1" | "true" => Some(true),
            "0" | "false" => Some(false),
            _ => None,
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "best" => s.best = value.parse().unwrap_or(s.best),
                "muted" => s.muted = flag(value).unwrap_or(s.muted),
                "music" => s.music = flag(value).unwrap_or(s.music),
                "reduced_motion" => s.reduced_motion = flag(value).unwrap_or(s.reduced_motion),
                "vibrate" => s.vibrate = flag(value).unwrap_or(s.vibrate),
                _ => {}
            }
        }
        s
    }

    pub fn format(&self) -> String {
        let b = |v: bool| u8::from(v);
        format!(
            "best={}\nmuted={}\nmusic={}\nreduced_motion={}\nvibrate={}\n",
            self.best,
            b(self.muted),
            b(self.music),
            b(self.reduced_motion),
            b(self.vibrate)
        )
    }

    /// The saved state, or `defaults` where there is none.
    pub fn load(defaults: Save) -> Save {
        path()
            .and_then(|p| fs::read_to_string(p).ok())
            .map_or(defaults, |text| Save::parse(&text, defaults))
    }

    /// Writes the save. Failing is not fatal to the game; the caller may ignore the error.
    pub fn store(&self) -> io::Result<()> {
        let p = path().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no data folder"))?;
        write_atomic(&p, self.format().as_bytes())
    }
}

fn path() -> Option<PathBuf> {
    platform::data_dir().map(|dir| dir.join(FILE))
}

/// Replaces `path` with `contents` all at once, creating its folder if needed.
pub fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let tmp = dir.join(name);
    {
        let mut f = File::create(&tmp)?;
        f.write_all(contents)?;
        f.sync_all()?;
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    // Make the rename itself durable where the platform allows opening a folder.
    if let Ok(d) = File::open(dir) {
        let _ = d.sync_all();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tessera-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn round_trips() {
        let s = Save {
            best: 4321,
            muted: true,
            music: false,
            reduced_motion: true,
            vibrate: false,
        };
        assert_eq!(Save::parse(&s.format(), Save::new(false)), s);
    }

    #[test]
    fn missing_bad_and_unknown_lines_keep_the_defaults() {
        let d = Save::new(true);
        assert_eq!(Save::parse("", d), d);
        let s = Save::parse(
            "best=abc\nmuted=maybe\nvolume=11\nnonsense\n music = 0 \n",
            d,
        );
        assert_eq!(s, Save { music: false, ..d });
    }

    #[test]
    fn writes_replace_the_file_and_leave_no_temp() {
        let dir = scratch("atomic");
        let p = dir.join("nested").join("save");
        write_atomic(&p, b"best=1\n").unwrap();
        write_atomic(&p, b"best=2\n").unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "best=2\n");
        let names: Vec<_> = fs::read_dir(p.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, ["save"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failed_write_leaves_the_old_file() {
        let dir = scratch("fail");
        let p = dir.join("save");
        write_atomic(&p, b"best=7\n").unwrap();
        // A folder where the temp file would go makes the write fail before the rename.
        fs::create_dir(dir.join("save.tmp")).unwrap();
        assert!(write_atomic(&p, b"best=8\n").is_err());
        assert_eq!(fs::read_to_string(&p).unwrap(), "best=7\n");
        fs::remove_dir_all(dir).unwrap();
    }
}
