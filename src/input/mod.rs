//! Player input. The mouse (`mouse.rs`) on desktop and one finger (`touch.rs`) on a phone
//! are both a pointer, and `drag.rs` turns pointer presses, moves and releases into picking
//! up, carrying and dropping pieces. `keyboard.rs` has the shortcuts. `Controls` brings them
//! together, so the screens don't care which was used.

mod drag;
mod keyboard;
mod mouse;
mod touch;

use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::math::{Rect, Vec2};
use macroquad::miniquad::{EventHandler, TouchPhase};
use macroquad::prelude::vec2;

use crate::core::{Action, Game, TRAY};
use crate::layout::Layout;
use crate::platform;

pub use drag::{snap, Held};
pub use keyboard::Keys;

/// One pointer event, from the mouse or a finger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    Down(Vec2),
    Move(Vec2),
    Up(Vec2),
    /// The pointer went away (the app was switched from mid-touch).
    Cancel,
}

/// Every touch event since the last frame, in order. macroquad's `touches()` keeps only
/// each finger's latest state, so a finger that lands and lifts within one frame would be
/// missed. Also notes when the app went into the background.
#[derive(Default)]
struct TouchLog {
    events: Vec<(u64, touch::Phase, Vec2)>,
    minimized: bool,
}

impl EventHandler for TouchLog {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn window_minimized_event(&mut self) {
        self.minimized = true;
    }

    fn touch_event(&mut self, phase: TouchPhase, id: u64, x: f32, y: f32) {
        let phase = match phase {
            TouchPhase::Started => touch::Phase::Started,
            TouchPhase::Moved => touch::Phase::Moved,
            TouchPhase::Ended => touch::Phase::Ended,
            TouchPhase::Cancelled => touch::Phase::Cancelled,
        };
        self.events.push((id, phase, vec2(x, y)));
    }
}

/// Touch input, on touch devices only.
struct Fingers {
    touch: touch::Touch,
    /// macroquad's id for replaying input events to us: events queue for every subscriber
    /// until it reads them.
    subscriber: usize,
    log: TouchLog,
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

pub struct Controls {
    mouse: mouse::Mouse,
    fingers: Option<Fingers>,
    /// How far above the pointer a carried piece is drawn: 0 for the mouse.
    lift: f32,
    went_away: bool,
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
        let touch = platform::is_touch_device();
        Self {
            mouse: mouse::Mouse::default(),
            fingers: touch.then(|| Fingers {
                touch: touch::Touch::default(),
                subscriber: register_input_subscriber(),
                log: TouchLog::default(),
            }),
            lift: if touch {
                touch::Touch::lift(platform::touch_px_per_dp())
            } else {
                0.0
            },
            went_away: false,
            keys: Keys::default(),
            events: Vec::new(),
            press: None,
            click: None,
            held: None,
        }
    }

    /// Reads this frame's input. Call once a frame, before asking anything else.
    pub fn poll(&mut self) {
        self.keys = keyboard::poll();
        self.click = None;
        self.went_away = false;
        self.events.clear();
        // On a touch screen, touches are the pointer; the mouse macroquad makes up from
        // them would only repeat them.
        let Some(f) = self.fingers.as_mut() else {
            self.mouse.poll(&mut self.events);
            return;
        };
        repeat_all_miniquad_input(&mut f.log, f.subscriber);
        if std::mem::take(&mut f.log.minimized) {
            // Android stopped us: drop the touch in progress; the game should pause.
            self.went_away = true;
            f.log.events.clear();
            f.touch.reset(&mut self.events);
            return;
        }
        for (id, phase, at) in f.log.events.drain(..) {
            f.touch.feed(id, phase, at, &mut self.events);
        }
    }

    /// Whether the app was switched away from since the last frame (touch devices only).
    pub fn went_away(&self) -> bool {
        self.went_away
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
                        self.held = drag::pick(layout, tray, at, self.lift);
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
                Pointer::Cancel => {
                    self.press = None;
                    if let Some(h) = self.held.take() {
                        drops.push(Hand::Returned {
                            slot: h.slot,
                            from: h.origin(),
                        });
                    }
                }
            }
        }
        (actions, drops)
    }
}
