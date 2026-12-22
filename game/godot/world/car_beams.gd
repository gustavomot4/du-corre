# The light a car throws on the road: the low beam and the red glow of the tail
# lamps. The lamps themselves belong to the car's model.
extends Node3D

const HEAD := Vector3(0.0, 0.64, -2.05)
const BEAM_ANGLE := 38.0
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
	# One light for the pair: its pattern has both hot spots, and only one
	# shadow map is drawn.
	var head := SpotLight3D.new()
	head.position = HEAD
	head.rotation.x = -0.012
	head.spot_range = 75.0
	head.spot_angle = BEAM_ANGLE
	head.spot_angle_attenuation = 0.4
	head.spot_attenuation = 0.7
	head.light_color = Color(1.0, 0.93, 0.82)
	head.light_energy = 46.0
	head.light_projector = _low_beam()
	head.shadow_enabled = true
	head.light_specular = 0.15
	add_child(head)
	for side: float in [-1.0, 1.0]:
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


# Low beam of a car that drives on the right: a sharp cut just under the
# horizon, rising to the right to show the kerb, and less light close by.
func _low_beam() -> Texture2D:
	const SIZE := 256
	var image := Image.create(SIZE, SIZE, false, Image.FORMAT_RGB8)
	var edge := tan(deg_to_rad(BEAM_ANGLE))
	for y in SIZE:
		var down := rad_to_deg(atan((y + 0.5 - SIZE * 0.5) / (SIZE * 0.5) * edge))
		for x in SIZE:
			var right := rad_to_deg(atan((x + 0.5 - SIZE * 0.5) / (SIZE * 0.5) * edge))
			var cut := 0.7 - 1.9 * smoothstep(0.0, 9.0, right)
			var below := smoothstep(cut - 0.5, cut + 0.9, down)
			var near := exp(-maxf(down - cut, 0.0) * 0.16)
			var left_lamp := exp(-pow((right + 4.0) / 9.0, 2.0))
			var right_lamp := exp(-pow((right - 5.0) / 9.0, 2.0))
			var wide := 0.30 * exp(-pow(right / 30.0, 2.0))
			var value := below * near * minf(0.62 * (left_lamp + right_lamp) + wide, 1.0)
			# A little stray light lets signs and trees show above the cut.
			value = maxf(value, 0.022 * exp(-pow(right / 22.0, 2.0)))
			image.set_pixel(x, y, Color(value, value, value))
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)
