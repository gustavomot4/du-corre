# Controller rumble from what the car feels: the light motor buzzes with tyre
# slip (wheelspin, locking, sliding) and rough ground, the heavy motor thumps
# on kerbs, bumps, landings and hits. Presentation only, read from DcCar.
extends Node

## Tyre slip over the grip peak where the buzz starts and where it is full.
const SLIP_START := 1.1
const SLIP_FULL := 2.5
const SLIP_WEAK := 0.45
const ROUGH_WEAK := 0.35
const ROUGH_FULL_KMH := 60.0
## Body jolt where the thump starts and where it is full, m/s².
const JOLT_START := 8.0
const JOLT_FULL := 45.0
const JOLT_DECAY := 8.0
## Each request lasts a little longer than the refresh, so the motors never
## gap between two frames, and is renewed only when the level moves.
const PULSE_S := 0.15
const REFRESH_S := 0.1
const CHANGE := 0.04

@export var car_path: NodePath
@export var enabled := true
## Who feels it, as in `DcCar.sit`: only that controller shakes, and none for the
## keyboard. Empty shakes them all, for whoever plays alone.
@export var seat := ""
## Overall strength, 0..1.
@export_range(0.0, 1.0) var strength := 1.0

var _car: Node
var _thump := 0.0
var _weak := 0.0
var _strong := 0.0
var _since := 0.0


func _ready() -> void:
	_car = get_node_or_null(car_path)
	if _car == null:
		push_error("rumble: car_path does not point at the car")
		set_process(false)


func _process(delta: float) -> void:
	var levels := _levels(delta) if _active() else Vector2.ZERO
	_since += delta
	var moved := absf(levels.x - _weak) > CHANGE or absf(levels.y - _strong) > CHANGE
	if not moved and (_since < REFRESH_S or levels == Vector2.ZERO):
		return
	_weak = levels.x
	_strong = levels.y
	_since = 0.0
	for device in _devices():
		if levels == Vector2.ZERO:
			Input.stop_joy_vibration(device)
		else:
			Input.start_joy_vibration(device, _weak, _strong, PULSE_S)


func _exit_tree() -> void:
	for device in _devices():
		Input.stop_joy_vibration(device)


func _devices() -> Array[int]:
	var there := Input.get_connected_joypads()
	if seat.is_empty():
		return there
	var own: Array[int] = []
	if seat.begins_with("pad") and seat.trim_prefix("pad").to_int() in there:
		own.append(seat.trim_prefix("pad").to_int())
	return own


func _active() -> bool:
	return enabled and strength > 0.0 and bool(_car.get("player_controlled"))


## Weak (light motor) and strong (heavy motor) levels, 0..1.
func _levels(delta: float) -> Vector2:
	var slip := float(_car.call("max_slip"))
	var kmh := absf(float(_car.call("speed_kmh")))
	var rough := float(_car.call("surface_roughness"))
	var jolt := float(_car.call("jolt"))
	var slip_t := clampf((slip - SLIP_START) / (SLIP_FULL - SLIP_START), 0.0, 1.0)
	# A tyre standing still has nothing to buzz about.
	slip_t *= clampf(kmh / 5.0, 0.0, 1.0)
	var rough_t := rough * clampf(kmh / ROUGH_FULL_KMH, 0.0, 1.0)
	var hit := clampf((jolt - JOLT_START) / (JOLT_FULL - JOLT_START), 0.0, 1.0)
	_thump = maxf(_thump * exp(-JOLT_DECAY * delta), hit)
	var weak := clampf(SLIP_WEAK * slip_t + ROUGH_WEAK * rough_t, 0.0, 1.0)
	return Vector2(weak, _thump) * strength
