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

/// Stick dead zone for analogue actions.
const DEADZONE: f32 = 0.15;

enum Binding {
    Key(Key),
    Button(JoyButton),
    Axis(JoyAxis, f32),
}

pub fn ensure_actions() {
    use Binding::{Axis, Button, Key as K};
    let table: [(&str, Vec<Binding>); 10] = [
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
        (SHIFT_MODE, vec![K(Key::M), Button(JoyButton::X)]),
        (CAMERA, vec![K(Key::C), Button(JoyButton::Y)]),
        (RESET, vec![K(Key::R), Button(JoyButton::BACK)]),
    ];
    let mut map = InputMap::singleton();
    for (action, bindings) in table {
        if map.has_action(action) {
            continue;
        }
        map.add_action_ex(action).deadzone(DEADZONE).done();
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
}
