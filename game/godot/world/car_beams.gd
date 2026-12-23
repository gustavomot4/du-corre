# The light a car throws on the road: the low beam and the red glow of the tail
# lamps. The lamps themselves belong to the car's model.
extends Node3D

const HEAD := Vector3(0.0, 0.64, -2.05)
const BEAM_ANGLE := 38.0
const HEAD_ENERGY := 46.0
## With one lamp gone, and with both: the bulbs hang by their wires.
const ONE_LAMP := 0.5
const NO_LAMP := 0.05
const LAMP_SIDE := 0.6
## Off the bodywork, or the car would glow in its own light.
const TAIL := Vector3(0.52, 0.55, 2.75)
const TAIL_DIM := 0.1
const TAIL_BRAKE := 0.85
## The beam drawn on the road by ground.gdshader: power, how far it gets, m, and
## what stops it.
const ROAD_POWER := 2.6
const ROAD_REACH_M := 46.0
const STOPS_BEAM := 1 | 2

@export var car_path: NodePath

var lit := true:
	set(value):
		lit = value
		visible = value
		_light_road()

## Where the road takes the beam from; without it only the real light is there.
var materials: RefCounted

var _car: Node3D
var _tails: Array[OmniLight3D] = []
var _head: SpotLight3D
var _share := 1.0
var _reach := ROAD_REACH_M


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
	head.light_energy = HEAD_ENERGY
	head.light_projector = _low_beam()
	head.shadow_enabled = true
	head.light_specular = 0.15
	add_child(head)
	_head = head
	for side: float in [-1.0, 1.0]:
		var tail := OmniLight3D.new()
		tail.position = Vector3(TAIL.x * side, TAIL.y, TAIL.z)
		tail.omni_range = 4.2
		tail.light_color = Color(1.0, 0.06, 0.04)
		tail.light_specular = 0.12
		add_child(tail)
		_tails.append(tail)
	if _car.has_signal("damaged"):
		_car.connect("damaged", _on_damaged)
		_on_damaged(false)


func _process(_delta: float) -> void:
	global_transform = _car.get_global_transform_interpolated()
	var brake := float(_car.call("brake_light"))
	for tail in _tails:
		tail.light_energy = lerpf(TAIL_DIM, TAIL_BRAKE, brake)
	_light_road()


func _physics_process(delta: float) -> void:
	if materials == null or not lit:
		return
	var from := _car.global_transform * HEAD
	var way := -_car.global_basis.z
	var query := PhysicsRayQueryParameters3D.create(
		from, from + way * ROAD_REACH_M, STOPS_BEAM, [(_car as CollisionObject3D).get_rid()]
	)
	var found := get_world_3d().direct_space_state.intersect_ray(query)
	var free := ROAD_REACH_M
	if not found.is_empty():
		free = from.distance_to(found["position"]) + 1.5
	_reach = lerpf(_reach, free, 1.0 - exp(-delta * 14.0))


func _light_road() -> void:
	if materials == null or _car == null:
		return
	var at := global_transform * HEAD
	var way := -global_basis.z
	way.y = 0.0
	way = way.normalized()
	var power := ROAD_POWER * _share if lit else 0.0
	materials.call("put_road", &"beam_at", Vector4(at.x, at.y - HEAD.y, at.z, power))
	materials.call("put_road", &"beam_way", Vector4(way.x, 0.0, way.z, _reach))


func _on_damaged(_crash: bool) -> void:
	var out: PackedInt32Array = (_car.call("damage_report") as Dictionary)["lamps_out"]
	var share: float = [1.0, ONE_LAMP, NO_LAMP][out[0] + out[1]]
	_share = share
	_head.light_energy = HEAD_ENERGY * share
	# What is left comes from the side that still works.
	_head.position.x = LAMP_SIDE * (out[0] - out[1])
	_head.light_volumetric_fog_energy = share
	for side in 2:
		_tails[side].visible = out[2 + side] == 0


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
