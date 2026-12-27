# Who is who when several people play on one computer: a seat is the device in somebody's
# hands, called `keys` or `pad0`, `pad1`... as in `DcCar.sit`. Menus here listen to raw
# buttons, because Godot's own menu actions do not say who pressed them.
extends RefCounted

const KEYS := "keys"
const PAD := "pad"
const MOST := 4
## The colour of each person, in the order they come in. Apart from each other for whoever
## does not tell red from green, too: art/brand/DESIGN.md.
const TINTS: Array[Color] = [Color("f5b93c"), Color("6fb4ff"), Color("ff7d6b"), Color("8fe0a4")]
## How far a stick has to lean to count as a press, and to come back to count again.
const STICK := Vector2(0.6, 0.35)
const BUTTONS := {
	JOY_BUTTON_A: "ok",
	JOY_BUTTON_B: "back",
	JOY_BUTTON_START: "start",
	JOY_BUTTON_DPAD_LEFT: "left",
	JOY_BUTTON_DPAD_RIGHT: "right",
	JOY_BUTTON_DPAD_UP: "up",
	JOY_BUTTON_DPAD_DOWN: "down",
}
const LETTERS := {
	KEY_ENTER: "ok",
	KEY_KP_ENTER: "ok",
	KEY_SPACE: "ok",
	KEY_ESCAPE: "back",
	KEY_BACKSPACE: "back",
	KEY_LEFT: "left",
	KEY_A: "left",
	KEY_RIGHT: "right",
	KEY_D: "right",
	KEY_UP: "up",
	KEY_W: "up",
	KEY_DOWN: "down",
	KEY_S: "down",
}

## The way each stick leans now: `pad1 0` -> -1, 0 or 1.
var _leaning := {}


static func of_event(event: InputEvent) -> String:
	if event is InputEventKey:
		return KEYS
	if event is InputEventJoypadButton or event is InputEventJoypadMotion:
		return PAD + str(event.device)
	return ""


## Number of the controller of a seat, -1 for the keyboard.
static func pad_of(seat: String) -> int:
	return seat.trim_prefix(PAD).to_int() if seat.begins_with(PAD) else -1


## What somebody asked a menu for: `ok`, `back`, `start`, `left`, `right`, `up`, `down`, or
## nothing.
func intent(event: InputEvent) -> String:
	if event is InputEventKey:
		var key := event as InputEventKey
		return LETTERS.get(key.physical_keycode, "") if key.pressed and not key.echo else ""
	if event is InputEventJoypadButton:
		var button := event as InputEventJoypadButton
		return BUTTONS.get(button.button_index, "") if button.pressed else ""
	var stick := event as InputEventJoypadMotion
	if stick == null or not stick.axis in [JOY_AXIS_LEFT_X, JOY_AXIS_LEFT_Y]:
		return ""
	var who := "%d %d" % [stick.device, stick.axis]
	var was: int = _leaning.get(who, 0)
	var far := absf(stick.axis_value)
	var now := was if far > STICK.y else 0
	if far > STICK.x:
		now = signi(int(signf(stick.axis_value)))
	_leaning[who] = now
	if now == was or now == 0:
		return ""
	var names := ["left", "right"] if stick.axis == JOY_AXIS_LEFT_X else ["up", "down"]
	return names[0] if now < 0 else names[1]
