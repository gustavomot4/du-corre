# The light a car throws on the road: two headlight beams and the red glow of
# the tail lamps. The lamps themselves belong to the car's model.
extends Node3D

const HEAD := Vector3(0.589, 0.64, -2.08)
const TAIL := Vector3(0.60, 0.82, 1.98)

@export var car_path: NodePath

var lit := true:
	set(value):
		lit = value
		visible = value

var _car: Node3D
var _tails: Array[OmniLight3D] = []


func _ready() -> void:
	_car = get_node(car_path)
	for side: float in [-1.0, 1.0]:
		var head := SpotLight3D.new()
		head.position = Vector3(HEAD.x * side, HEAD.y, HEAD.z)
		head.rotation = Vector3(-0.075, -0.03 * side, 0)
		head.spot_range = 60.0
		head.spot_angle = 27.0
		head.spot_angle_attenuation = 1.6
		head.spot_attenuation = 1.0
		head.light_color = Color(1.0, 0.94, 0.84)
		head.light_energy = 70.0
		head.shadow_enabled = side < 0.0
		head.light_specular = 0.15
		add_child(head)
		var tail := OmniLight3D.new()
		tail.position = Vector3(TAIL.x * side, TAIL.y, TAIL.z)
		tail.omni_range = 4.2
		tail.light_color = Color(1.0, 0.06, 0.04)
		add_child(tail)
		_tails.append(tail)


func _process(_delta: float) -> void:
	global_transform = _car.get_global_transform_interpolated()
	var brake := float(_car.call("brake_light"))
	for tail in _tails:
		tail.light_energy = lerpf(0.12, 1.4, brake)
