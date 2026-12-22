# The driver's eyes. The head leans against the car's movements, looks a
# little into the corner and shakes with the road. chase_camera.gd picks this
# view and hands over the free look and the shake.
extends Camera3D

## Head movement per m/s² of the car, m, and its limit.
const SWAY := 0.0042
const SWAY_MAX := Vector3(0.035, 0.02, 0.05)
const SWAY_RATE := 7.0
## Turns this share of the way towards where the front wheels point.
const LOOK_IN := 0.42
const LOOK_IN_MAX := deg_to_rad(13.0)
const LOOK_IN_RATE := 3.5
const LEAN := deg_to_rad(1.3)
const YAW_MAX := deg_to_rad(135.0)
const REST_PITCH := deg_to_rad(-5.0)
const G := 9.81

var _rest := Vector3.ZERO
var _sway := Vector3.ZERO
var _look_in := 0.0


func _ready() -> void:
	_rest = position
	near = 0.04
	far = 5000.0
	fov = 62.0
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF


## `look` is yaw and pitch, radians; `accel` is in the car's frame.
func pose(car: Node3D, look: Vector2, shake: Vector3, delta: float) -> void:
	var accel: Vector3 = car.call("acceleration")
	var target := (-accel * SWAY).clamp(-SWAY_MAX, SWAY_MAX)
	_sway = _sway.lerp(target, 1.0 - exp(-SWAY_RATE * delta))
	var steer := 0.0
	if float(car.call("speed_kmh")) > 5.0:
		steer = clampf(float(car.call("steer_angle")) * LOOK_IN, -LOOK_IN_MAX, LOOK_IN_MAX)
	_look_in = lerpf(_look_in, steer, 1.0 - exp(-LOOK_IN_RATE * delta))
	var yaw := clampf(look.x + _look_in, -YAW_MAX, YAW_MAX)
	# Turning far back, the driver also moves towards the middle of the car.
	var back := smoothstep(deg_to_rad(80.0), YAW_MAX, absf(yaw))
	var peek := Vector3(0.12 * back * -signf(yaw), 0.03 * back, -0.05 * back)
	position = _rest + _sway + peek + shake * 0.35
	var lean := clampf(accel.x / G, -1.0, 1.0) * LEAN
	rotation = Vector3(REST_PITCH - look.y, yaw, lean + shake.z * 0.2)
