//! Player input. The mouse (`mouse.rs`) is a pointer, and `drag.rs` turns pointer presses,
//! moves and releases into picking up, carrying and dropping pieces. `keyboard.rs` has the
//! shortcuts. `Controls` brings them together, so the screens don't care which was used.

mod drag;
mod keyboard;
mod mouse;

use macroquad::math::{Rect, Vec2};

use crate::core::{Action, Game, TRAY};
use crate::layout::Layout;

pub use drag::{snap, Held};
pub use keyboard::Keys;

/// One pointer event, from the mouse or a finger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    Down(Vec2),
    Move(Vec2),
    Up(Vec2),
}

/// What happened to the piece in hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hand {
    /// It was picked up from its tray slot.
    Picked { slot: usize },
    /// It was let go over a spot it fits.
    Placed,
    /// It didn't fit: it goes back to its tray slot from where it was let go.
    Returned { slot: usize, from: Vec2 },
}

#[derive(Default)]
pub struct Controls {
    mouse: mouse::Mouse,
    keys: Keys,
    events: Vec<Pointer>,
    /// Where the pointer went down, while it's down.
    press: Option<Vec2>,
    /// Where this frame's click (a press and release without carrying a piece) began and
    /// ended.
    click: Option<(Vec2, Vec2)>,
    held: Option<Held>,
}

impl Controls {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads this frame's input. Call once a frame, before asking anything else.
    pub fn poll(&mut self) {
        self.keys = keyboard::poll();
        self.click = None;
        self.events.clear();
        self.mouse.poll(&mut self.events);
    }

    pub fn keys(&self) -> Keys {
        self.keys
    }

    /// The piece being carried, if any.
    pub fn held(&self) -> Option<&Held> {
        self.held.as_ref()
    }

    /// A click that began and ended in `r`.
    pub fn clicked_in(&self, r: Rect) -> bool {
        self.click
            .is_some_and(|(a, b)| r.contains(a) && r.contains(b))
    }

    /// A click anywhere.
    pub fn clicked(&self) -> bool {
        self.click.is_some()
    }

    /// Runs this frame's pointer events: picks up, carries and drops pieces. Returns the
    /// placements for the game to make, and what happened to the piece in hand. While
    /// `live` is false (paused or over), pieces can't be picked up and a carried one goes
    /// back.
    pub fn drag(&mut self, layout: &Layout, game: &Game, live: bool) -> (Vec<Action>, Vec<Hand>) {
        let mut actions = Vec::new();
        let mut drops = Vec::new();
        let tray: [_; TRAY] = std::array::from_fn(|i| game.shape(i));
        if !live {
            if let Some(h) = self.held.take() {
                drops.push(Hand::Returned {
                    slot: h.slot,
                    from: h.origin(),
                });
            }
        }
        for e in std::mem::take(&mut self.events) {
            match e {
                Pointer::Down(at) => {
                    self.press = Some(at);
                    if live && self.held.is_none() {
                        self.held = drag::pick(layout, tray, at, 0.0);
                        if let Some(h) = &self.held {
                            drops.push(Hand::Picked { slot: h.slot });
                        }
                    }
                }
                Pointer::Move(at) => {
                    if let Some(h) = self.held.as_mut() {
                        h.pointer = at;
                    }
                }
                Pointer::Up(at) => {
                    let press = self.press.take();
                    match self.held.take() {
                        Some(mut h) => {
                            h.pointer = at;
                            let placed =
                                tray[h.slot].and_then(|s| snap(layout, &game.board, s, h.origin()));
                            match placed {
                                Some((x, y)) => {
                                    actions.push(Action::Place { slot: h.slot, x, y });
                                    drops.push(Hand::Placed);
                                }
                                None => drops.push(Hand::Returned {
                                    slot: h.slot,
                                    from: h.origin(),
                                }),
                            }
                        }
                        None => self.click = press.map(|p| (p, at)),
                    }
                }
            }
        }
        (actions, drops)
    }
}
