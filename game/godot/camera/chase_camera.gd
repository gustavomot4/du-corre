# Chase camera with a hood view toggle (action dc_camera).
# Presentation only: it reads the car's interpolated transform and speed, and
# never feeds anything back into the simulation.
extends Camera3D

@export var target_path: NodePath
@export var distance := 5.4
@export var height := 1.9
@export var look_height := 0.9
## How fast the camera swings behind the car, 1/s.
@export var yaw_rate := 5.0
## How fast the camera catches up in position, 1/s.
@export var follow_rate := 12.0
@export var base_fov := 68.0
## Extra field of view at speed, degrees per km/h, capped at max_extra_fov.
@export var fov_per_kmh := 0.09
@export var max_extra_fov := 16.0

var _car: Node3D
var _hood: Camera3D
var _yaw := 0.0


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
	_place(_car.global_transform, 1.0)
	make_current()


func _process(delta: float) -> void:
	if InputMap.has_action("dc_camera") and Input.is_action_just_pressed("dc_camera"):
		_toggle_view()
	var car_transform := _car.get_global_transform_interpolated()
	var target_yaw := _heading(car_transform)
	_yaw = lerp_angle(_yaw, target_yaw, 1.0 - exp(-yaw_rate * delta))
	_place(car_transform, 1.0 - exp(-follow_rate * delta))
	var kmh := absf(float(_car.call("speed_kmh")))
	fov = base_fov + minf(kmh * fov_per_kmh, max_extra_fov)


func _toggle_view() -> void:
	if _hood == null:
		return
	if current:
		_hood.make_current()
	else:
		make_current()


func _place(car_transform: Transform3D, weight: float) -> void:
	var back := Vector3(sin(_yaw), 0.0, cos(_yaw))
	var desired := car_transform.origin + back * distance + Vector3.UP * height
	global_position = global_position.lerp(desired, weight)
	look_at(car_transform.origin + Vector3.UP * look_height - back * 2.0, Vector3.UP)


# Heading of the car's forward (-Z) around +Y, in radians.
func _heading(car_transform: Transform3D) -> float:
	var forward := -car_transform.basis.z
	return atan2(-forward.x, -forward.z)
