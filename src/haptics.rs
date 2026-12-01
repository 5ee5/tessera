//! Vibration on touch screens: a light tick when a piece is laid, a firm click when lines
//! clear, and a double click for a clean bed, gold, a hot combo or the end of the panel.
//!
//! A clearing placement sends both `Placed` and `Cleared`, so the events of a frame are
//! gathered and only the strongest is felt.

use crate::core::Event;
use crate::platform;

/// The streak from which a clear buzzes twice.
const HOT_STREAK: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Buzz {
    Tick,
    Click,
    Double,
}

/// What an event feels like, if anything.
pub fn buzz_for(event: &Event) -> Option<Buzz> {
    match *event {
        Event::Placed { .. } => Some(Buzz::Tick),
        Event::Cleared {
            clean,
            streak,
            gilt,
            ..
        } if clean || gilt != 0 || streak >= HOT_STREAK => Some(Buzz::Double),
        Event::Cleared { .. } => Some(Buzz::Click),
        Event::GameOver => Some(Buzz::Double),
        _ => None,
    }
}

pub struct Haptics {
    pub on: bool,
    pending: Option<Buzz>,
}

impl Haptics {
    pub fn new(on: bool) -> Self {
        Self { on, pending: None }
    }

    pub fn handle(&mut self, event: &Event) {
        self.pending = self.pending.max(buzz_for(event));
    }

    /// Buzzes this frame, as for an event.
    pub fn queue(&mut self, b: Buzz) {
        self.pending = self.pending.max(Some(b));
    }

    /// Plays the strongest buzz of the frame's events. Call once a frame, after them.
    pub fn flush(&mut self) {
        if let Some(b) = self.pending.take() {
            if self.on {
                platform::vibrate(b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Lines, SIZE};

    fn cleared(streak: u32, clean: bool) -> Event {
        Event::Cleared {
            lines: Lines { rows: 1, cols: 0 },
            streak,
            bonus: 10,
            clean,
            gilt: 0,
            glazes: [0; SIZE * SIZE],
        }
    }

    #[test]
    fn bigger_moments_buzz_harder() {
        let placed = Event::Placed {
            slot: 0,
            shape: 0,
            x: 0,
            y: 0,
        };
        assert_eq!(buzz_for(&placed), Some(Buzz::Tick));
        assert_eq!(buzz_for(&cleared(1, false)), Some(Buzz::Click));
        assert_eq!(buzz_for(&cleared(HOT_STREAK, false)), Some(Buzz::Double));
        assert_eq!(buzz_for(&cleared(1, true)), Some(Buzz::Double));
        assert_eq!(buzz_for(&Event::Rejected { slot: 0 }), None);
    }

    #[test]
    fn a_frame_keeps_only_its_strongest_buzz() {
        let mut h = Haptics::new(false);
        h.handle(&cleared(1, false));
        h.handle(&Event::Placed {
            slot: 0,
            shape: 0,
            x: 0,
            y: 0,
        });
        assert_eq!(h.pending, Some(Buzz::Click));
        h.flush();
        assert_eq!(h.pending, None);
    }
}
