//! The mouse as a pointer: its left button presses, moves and releases.

use macroquad::prelude::{
    is_mouse_button_down, is_mouse_button_pressed, is_mouse_button_released, mouse_position, vec2,
    MouseButton,
};

use super::Pointer;

#[derive(Default)]
pub struct Mouse {
    last: Option<(f32, f32)>,
}

impl Mouse {
    /// This frame's pointer events from the left button.
    pub fn poll(&mut self, out: &mut Vec<Pointer>) {
        let (x, y) = mouse_position();
        let at = vec2(x, y);
        if is_mouse_button_pressed(MouseButton::Left) {
            out.push(Pointer::Down(at));
        } else if is_mouse_button_down(MouseButton::Left) && self.last != Some((x, y)) {
            out.push(Pointer::Move(at));
        }
        if is_mouse_button_released(MouseButton::Left) {
            out.push(Pointer::Up(at));
        }
        self.last = Some((x, y));
    }
}
