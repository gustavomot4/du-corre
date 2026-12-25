//! Default driving controls.
//!
//! Actions are added only when the project does not define them yet, so a
//! binding set in `project.godot` (or, later, by a rebinding menu) always wins.

use godot::classes::{
    InputEvent, InputEventJoypadButton, InputEventJoypadMotion, InputEventKey, InputMap,
};
use godot::global::{JoyAxis, JoyButton, Key};
use godot::prelude::*;

pub const THROTTLE: &str = "dc_throttle";
pub const BRAKE: &str = "dc_brake";
pub const STEER_LEFT: &str = "dc_steer_left";
pub const STEER_RIGHT: &str = "dc_steer_right";
pub const HANDBRAKE: &str = "dc_handbrake";
pub const SHIFT_UP: &str = "dc_shift_up";
pub const SHIFT_DOWN: &str = "dc_shift_down";
pub const SHIFT_MODE: &str = "dc_shift_mode";
pub const CAMERA: &str = "dc_camera";
pub const RESET: &str = "dc_reset";
pub const PAUSE: &str = "dc_pause";
pub const PAGER: &str = "dc_pager";
pub const MAP: &str = "dc_map";
pub const HORN: &str = "dc_horn";
pub const NITRO: &str = "dc_nitro";
pub const HIGH_BEAM: &str = "dc_high_beam";
pub const NEXT_SONG: &str = "dc_next_song";
pub const LOOK_LEFT: &str = "dc_look_left";
pub const LOOK_RIGHT: &str = "dc_look_right";
pub const LOOK_UP: &str = "dc_look_up";
pub const LOOK_DOWN: &str = "dc_look_down";
pub const LOOK_BACK: &str = "dc_look_back";

/// Stick dead zone for analogue thumbsticks.
const STICK_DEADZONE: f32 = 0.15;

/// Trigger dead zone: small so light feather pulls on LT/RT register smoothly.
const TRIGGER_DEADZONE: f32 = 0.05;

enum Binding {
    Key(Key),
    Button(JoyButton),
    Axis(JoyAxis, f32),
}

pub fn ensure_actions() {
    use Binding::{Axis, Button, Key as K};
    let table: [(&str, Vec<Binding>); 22] = [
        (
            THROTTLE,
            vec![K(Key::W), K(Key::UP), Axis(JoyAxis::TRIGGER_RIGHT, 1.0)],
        ),
        (
            BRAKE,
            vec![K(Key::S), K(Key::DOWN), Axis(JoyAxis::TRIGGER_LEFT, 1.0)],
        ),
        (
            STEER_LEFT,
            vec![K(Key::A), K(Key::LEFT), Axis(JoyAxis::LEFT_X, -1.0)],
        ),
        (
            STEER_RIGHT,
            vec![K(Key::D), K(Key::RIGHT), Axis(JoyAxis::LEFT_X, 1.0)],
        ),
        (HANDBRAKE, vec![K(Key::SPACE), Button(JoyButton::A)]),
        (SHIFT_UP, vec![K(Key::E), Button(JoyButton::RIGHT_SHOULDER)]),
        (
            SHIFT_DOWN,
            vec![K(Key::Q), Button(JoyButton::LEFT_SHOULDER)],
        ),
        (SHIFT_MODE, vec![K(Key::T), Button(JoyButton::X)]),
        (CAMERA, vec![K(Key::C), Button(JoyButton::Y)]),
        (RESET, vec![K(Key::R), Button(JoyButton::BACK)]),
        (PAUSE, vec![K(Key::ESCAPE), Button(JoyButton::START)]),
        (PAGER, vec![K(Key::TAB), Button(JoyButton::DPAD_DOWN)]),
        (MAP, vec![K(Key::M), Button(JoyButton::DPAD_UP)]),
        (HORN, vec![K(Key::H), Button(JoyButton::LEFT_STICK)]),
        (NITRO, vec![K(Key::F), Button(JoyButton::B)]),
        (HIGH_BEAM, vec![K(Key::L), Button(JoyButton::DPAD_LEFT)]),
        (NEXT_SONG, vec![K(Key::N), Button(JoyButton::DPAD_RIGHT)]),
        // The mouse orbits with the right button held (chase camera script).
        (LOOK_LEFT, vec![Axis(JoyAxis::RIGHT_X, -1.0)]),
        (LOOK_RIGHT, vec![Axis(JoyAxis::RIGHT_X, 1.0)]),
        (LOOK_UP, vec![Axis(JoyAxis::RIGHT_Y, -1.0)]),
        (LOOK_DOWN, vec![Axis(JoyAxis::RIGHT_Y, 1.0)]),
        (LOOK_BACK, vec![K(Key::B), Button(JoyButton::RIGHT_STICK)]),
    ];
    let mut map = InputMap::singleton();
    for (action, bindings) in table {
        if map.has_action(action) {
            continue;
        }
        let deadzone = if matches!(action, THROTTLE | BRAKE) {
            TRIGGER_DEADZONE
        } else {
            STICK_DEADZONE
        };
        map.add_action_ex(action).deadzone(deadzone).done();
        for binding in bindings {
            let event: Gd<InputEvent> = match binding {
                K(key) => {
                    let mut event = InputEventKey::new_gd();
                    event.set_physical_keycode(key);
                    event.upcast()
                }
                Button(button) => {
                    let mut event = InputEventJoypadButton::new_gd();
                    event.set_button_index(button);
                    event.upcast()
                }
                Axis(axis, value) => {
                    let mut event = InputEventJoypadMotion::new_gd();
                    event.set_axis(axis);
                    event.set_axis_value(value);
                    event.upcast()
                }
            };
            map.action_add_event(action, &event);
        }
    }
    ensure_menu_buttons(&mut map);
}

/// Godot moves the focus with a controller but binds no button to confirm or
/// go back, which would leave a controller player stuck in any menu.
fn ensure_menu_buttons(map: &mut Gd<InputMap>) {
    for (action, button) in [("ui_accept", JoyButton::A), ("ui_cancel", JoyButton::B)] {
        let mut event = InputEventJoypadButton::new_gd();
        event.set_button_index(button);
        if map.has_action(action) && !map.action_has_event(action, &event) {
            map.action_add_event(action, &event);
        }
    }
}
