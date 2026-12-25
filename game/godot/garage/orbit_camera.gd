# Camera of the garage: glides to a shot of the part being chosen and lets the
# player turn around the car with the mouse (any button held) or the right
# stick. It can also sit inside the car, where turning only moves the head.
extends Camera3D

const RATE := 4.2
const MOUSE_DEG_PER_PX := 0.25
const STICK_DEG_PER_S := 130.0
const PITCH_DEG := Vector2(2.0, 52.0)
## Keeps the camera inside the workshop.
const ROOM := Vector3(5.7, 3.35, 6.1)
const LEAST_HEIGHT := 0.16
const NEAR := Vector2(0.08, 0.02)
const FOV := Vector2(42.0, 58.0)
## How far the head turns inside, either way.
const HEAD_DEG := Vector2(110.0, 38.0)

var _target := Vector3(0, 0.6, 0)
var _yaw := 0.0
var _pitch := 0.0
var _distance := 5.0
var _aim := Vector3(0, 0.6, 0)
var _aim_yaw := 0.0
var _aim_pitch := 0.0
var _aim_distance := 5.0
var _shift := Vector2.ZERO
var _inside := false
var _eye := Vector3.ZERO
var _aim_eye := Vector3.ZERO
var _head := Vector2.ZERO
var _aim_head := Vector2.ZERO


func _unhandled_input(event: InputEvent) -> void:
	var motion := event as InputEventMouseMotion
	if motion != null and motion.button_mask != 0:
		_turn(motion.relative * MOUSE_DEG_PER_PX)


func _process(delta: float) -> void:
	var stick := Vector2(
		Input.get_joy_axis(0, JOY_AXIS_RIGHT_X), Input.get_joy_axis(0, JOY_AXIS_RIGHT_Y)
	)
	if stick.length() > 0.18:
		_turn(stick * STICK_DEG_PER_S * delta)
	var k := 1.0 - exp(-RATE * delta)
	_target = _target.lerp(_aim, k)
	_yaw = lerp_angle(_yaw, _aim_yaw, k)
	_pitch = lerpf(_pitch, _aim_pitch, k)
	_distance = lerpf(_distance, _aim_distance, k)
	_eye = _eye.lerp(_aim_eye, k)
	_head = _head.lerp(_aim_head, k)
	_place()


## Glides to look at `at` from `yaw_deg` (0 is behind the car, 180 in front)
## and `pitch_deg` above it.
func look(at: Vector3, yaw_deg: float, pitch_deg: float, distance: float) -> void:
	_set_inside(false)
	_aim = at
	_aim_yaw = deg_to_rad(yaw_deg)
	_aim_pitch = deg_to_rad(pitch_deg)
	_aim_distance = distance


## Glides to look at `at` with the head at `eye`, inside the car.
func look_inside(eye: Vector3, at: Vector3) -> void:
	_set_inside(true)
	_aim_eye = eye
	_aim = at
	_aim_head = Vector2.ZERO


func is_inside() -> bool:
	return _inside


## Arrives at once.
func jump() -> void:
	_target = _aim
	_yaw = _aim_yaw
	_pitch = _aim_pitch
	_distance = _aim_distance
	_eye = _aim_eye
	_head = _aim_head
	_place()


## Shares of the screen that panels cover on the left and at the bottom: the
## car is centred in what is left.
func set_covered(share: Vector2) -> void:
	_shift = share * 0.5


# There is no gliding through the bodywork: it cuts.
func _set_inside(inside: bool) -> void:
	if inside == _inside:
		return
	_inside = inside
	near = NEAR.y if inside else NEAR.x
	fov = FOV.y if inside else FOV.x
	jump.call_deferred()


func _turn(degrees: Vector2) -> void:
	if _inside:
		_aim_head = (_aim_head - degrees).clamp(-HEAD_DEG, HEAD_DEG)
		return
	_aim_yaw -= deg_to_rad(degrees.x)
	_aim_pitch = clampf(
		_aim_pitch + deg_to_rad(degrees.y), deg_to_rad(PITCH_DEG.x), deg_to_rad(PITCH_DEG.y)
	)


func _place() -> void:
	if _inside:
		look_at_from_position(_eye, _target, Vector3.UP)
		_slide(_eye.distance_to(_target))
		rotate_y(deg_to_rad(_head.x))
		rotate_object_local(Vector3.RIGHT, deg_to_rad(_head.y))
		return
	var back := Vector3(sin(_yaw) * cos(_pitch), sin(_pitch), cos(_yaw) * cos(_pitch))
	var at := _target + back * _distance
	at = at.clamp(Vector3(-ROOM.x, LEAST_HEIGHT, -ROOM.z), ROOM)
	look_at_from_position(at, _target, Vector3.UP)
	_slide(at.distance_to(_target))


# Slides the frame without turning, so the shot keeps its angle and the floor stays
# level.
func _slide(depth: float) -> void:
	var frame := get_viewport().get_visible_rect().size
	var tall := 2.0 * tan(deg_to_rad(fov) * 0.5) * depth
	var wide := tall * frame.x / maxf(frame.y, 1.0)
	h_offset = -wide * _shift.x
	v_offset = -tall * _shift.y
