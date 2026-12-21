# Chase camera with a hood view toggle (action dc_camera).
# Presentation only: it reads the car's interpolated transform and velocity,
# follows the travel vector during slides so drift angles read clearly on
# screen, and never feeds anything back into the simulation.
extends Camera3D

@export var target_path: NodePath
@export var distance := 5.2
@export var height := 1.85
@export var look_height := 0.88
## How fast the camera swings behind the car's trajectory, 1/s.
@export var yaw_rate := 6.5
## How fast the camera follows road pitch on climbs and descents, 1/s.
@export var pitch_rate := 4.5
## Vertical smoothing over kerbs and bumps, 1/s.
@export var vertical_rate := 18.0
## Blend towards velocity direction vs nose heading when moving forward (0..1).
@export var velocity_blend := 0.72
@export var base_fov := 68.0
## Extra field of view at speed, degrees per km/h, capped at max_extra_fov.
@export var fov_per_kmh := 0.10
@export var max_extra_fov := 16.0

var _car: Node3D
var _hood: Camera3D
var _yaw := 0.0
var _pitch := 0.0
var _cam_y := 0.0
var _surge := 0.0
var _last_speed := 0.0


func _ready() -> void:
	top_level = true
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	_car = get_node_or_null(target_path) as Node3D
	if _car == null:
		push_error("chase_camera: target_path does not point at a Node3D")
		set_process(false)
		return
	_hood = _car.get_node_or_null("HoodCamera") as Camera3D
	_yaw = _heading(_car.global_transform)
	_pitch = _slope(_car.global_transform)
	_cam_y = _car.global_transform.origin.y + height
	_place(_car.global_transform, 1.0)
	make_current()


func _process(delta: float) -> void:
	if InputMap.has_action("dc_camera") and Input.is_action_just_pressed("dc_camera"):
		_toggle_view()
	var car_transform := _car.get_global_transform_interpolated()
	var kmh := float(_car.call("speed_kmh"))
	var accel := (kmh - _last_speed) / maxf(delta, 0.001)
	_last_speed = kmh
	var target_surge := clampf(accel * 0.006, -0.25, 0.35)
	_surge = lerpf(_surge, target_surge, 1.0 - exp(-8.0 * delta))

	var target_yaw := _target_yaw(car_transform, kmh)
	_yaw = lerp_angle(_yaw, target_yaw, 1.0 - exp(-yaw_rate * delta))
	_pitch = lerpf(_pitch, _slope(car_transform), 1.0 - exp(-pitch_rate * delta))
	_place(car_transform, 1.0 - exp(-vertical_rate * delta))
	fov = base_fov + minf(absf(kmh) * fov_per_kmh, max_extra_fov)


func _toggle_view() -> void:
	if _hood == null:
		return
	if current:
		_hood.make_current()
	else:
		make_current()


func _target_yaw(car_transform: Transform3D, kmh: float) -> float:
	var nose_yaw := _heading(car_transform)
	var body := _car as RigidBody3D
	if body == null or kmh < 12.0:
		return nose_yaw
	var vel := body.linear_velocity
	var horiz := Vector2(vel.x, vel.z).length()
	if horiz < 3.0:
		return nose_yaw
	var vel_yaw := atan2(-vel.x, -vel.z)
	var blend := velocity_blend * clampf((kmh - 12.0) / 25.0, 0.0, 1.0)
	return lerp_angle(nose_yaw, vel_yaw, blend)


func _place(car_transform: Transform3D, y_weight: float) -> void:
	var back := Vector3(sin(_yaw), 0.0, cos(_yaw))
	var slope_lift := -sin(_pitch) * distance * 0.65
	var desired_y := car_transform.origin.y + height + slope_lift
	_cam_y = lerpf(_cam_y, desired_y, y_weight)
	var dist := distance + _surge
	global_position = Vector3(
		car_transform.origin.x + back.x * dist,
		_cam_y,
		car_transform.origin.z + back.z * dist,
	)
	var look_target := (
		car_transform.origin + Vector3.UP * (look_height + sin(_pitch) * 0.8) - back * 2.2
	)
	look_at(look_target, Vector3.UP)


# Heading of the car's forward (-Z) around +Y, in radians.
func _heading(car_transform: Transform3D) -> float:
	var forward := -car_transform.basis.z
	return atan2(-forward.x, -forward.z)


func _slope(car_transform: Transform3D) -> float:
	var forward := -car_transform.basis.z
	return asin(clampf(forward.y, -0.5, 0.5))
