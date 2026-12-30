# The light a car throws on the road: the low or the high beam and the red glow of the tail
# lamps. The lamps themselves belong to the car's model.
extends Node3D

## Clear of the bumper, which ends at 2.047 m, or the nose would shade its own lamps.
const HEAD := Vector3(0.0, 0.64, -2.13)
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
## How fast it dies with the distance, 1/m.
const ROAD_FALL := 0.055
const RANGE_M := 75.0
## The same for the high beam, which looks far ahead instead of at the kerb.
const HIGH_ENERGY := 130.0
const HIGH_ROAD_POWER := 4.0
const HIGH_ROAD_REACH_M := 120.0
const HIGH_ROAD_FALL := 0.021
const HIGH_RANGE_M := 165.0
## Of what the lamps give, how much the rain and the mist throw back.
const HIGH_HAZE := 0.4
const STOPS_BEAM := 1 | 2
## Rays that look for what stands in the beam on the road, from one side to the
## other: how many, as in ground.gdshader, how far they open for each metre ahead
## and how many are cast in a step. A car that crosses shades only what is behind it.
const FAN := 24
const FAN_SIDE := 0.62
const FAN_PER_STEP := 6
## How fast the light fills in or leaves, 1/s.
const FAN_RATE := 16.0
## A surface that looks up this much is ground, and the beam goes on over it.
const GROUND_UP := 0.6

## The light of the low and of the high beam, kept from the first city on.
static var _patterns: Array[Texture2D] = []

@export var car_path: NodePath

var lit := true:
	set(value):
		lit = value
		visible = value
		_light_road()

## Where the road takes the beam from; without it only the real light is there.
var materials: RefCounted:
	set(value):
		materials = value
		if _body != null:
			_on_dressed()

var _car: Node3D
var _body: Node
var _tails: Array[OmniLight3D] = []
var _head: SpotLight3D
var _share := 1.0
var _high := false
## How far ahead each ray got, m, and what the road shows of it.
var _found := PackedFloat32Array()
var _shown := PackedFloat32Array()
var _next_ray := 0
var _query := PhysicsRayQueryParameters3D.new()


## The light of the low and of the high beam. Drawn the first time, which takes a while.
static func patterns() -> Array[Texture2D]:
	if _patterns.is_empty():
		_patterns = [_low_beam(), _high_beam()]
	return _patterns


func _ready() -> void:
	_car = get_node(car_path)
	# It already follows the car as it is drawn. Smoothed once more by the engine, the
	# light trailed behind and flickered in and out of the bodywork.
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	_query.collision_mask = STOPS_BEAM
	_query.exclude = [(_car as CollisionObject3D).get_rid()]
	for list: PackedFloat32Array in [_found, _shown]:
		list.resize(FAN)
		list.fill(ROAD_REACH_M)
	# One light for the pair: its pattern has both hot spots, and only one
	# shadow map is drawn.
	var head := SpotLight3D.new()
	head.position = HEAD
	head.rotation.x = -0.012
	head.spot_range = RANGE_M
	head.spot_angle = BEAM_ANGLE
	head.spot_angle_attenuation = 0.4
	head.spot_attenuation = 0.7
	head.light_energy = HEAD_ENERGY
	# Both ready from the start, or the first change of beam would stutter.
	head.light_projector = patterns()[0]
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
	_body = _car.get_node_or_null("Body")
	if _body != null and _body.has_signal("dressed"):
		_body.connect("dressed", _on_dressed)
		_on_dressed()
	if _car.has_signal("damaged"):
		_car.connect("damaged", _on_damaged)
		_on_damaged(false)


func _process(delta: float) -> void:
	global_transform = _car.get_global_transform_interpolated()
	var brake := float(_car.call("brake_light"))
	for tail in _tails:
		tail.light_energy = lerpf(TAIL_DIM, TAIL_BRAKE, brake)
	_set_high(bool(_car.call("is_high_beam")))
	var share := 1.0 - exp(-delta * FAN_RATE)
	for i in FAN:
		_shown[i] = lerpf(_shown[i], _found[i], share)
	_light_road()


func _physics_process(_delta: float) -> void:
	if materials == null or not lit:
		return
	var space := get_world_3d().direct_space_state
	var reach := HIGH_ROAD_REACH_M if _high else ROAD_REACH_M
	var from := _car.global_transform * HEAD
	_query.from = from
	for _i in FAN_PER_STEP:
		var side := lerpf(-FAN_SIDE, FAN_SIDE, float(_next_ray) / (FAN - 1))
		var way := _car.global_basis * Vector3(side, 0.0, -1.0)
		_query.to = from + way * reach
		var hit := space.intersect_ray(_query)
		var stopped := not hit.is_empty() and (hit["normal"] as Vector3).y < GROUND_UP
		_found[_next_ray] = from.distance_to(hit["position"]) / way.length() if stopped else reach
		_next_ray = (_next_ray + 1) % FAN


func _light_road() -> void:
	if materials == null or _car == null:
		return
	var at := global_transform * HEAD
	var way := -global_basis.z
	way.y = 0.0
	way = way.normalized()
	var power := (HIGH_ROAD_POWER if _high else ROAD_POWER) * _share if lit else 0.0
	var fall := HIGH_ROAD_FALL if _high else ROAD_FALL
	materials.call("put_road", &"beam_at", Vector4(at.x, at.y - HEAD.y, at.z, power))
	var reach := HIGH_ROAD_REACH_M if _high else ROAD_REACH_M
	materials.call("put_road", &"beam_way", Vector4(way.x, fall, way.z, reach))
	materials.call("put_road", &"beam_free", _shown)


func _set_high(high: bool) -> void:
	if high == _high:
		return
	_high = high
	_head.light_projector = _patterns[int(high)]
	_head.spot_range = HIGH_RANGE_M if high else RANGE_M
	_burn()


func _burn() -> void:
	_head.light_energy = (HIGH_ENERGY if _high else HEAD_ENERGY) * _share
	_head.light_volumetric_fog_energy = _share * (HIGH_HAZE if _high else 1.0)


# Yellow lamps and the ones from abroad throw another light.
func _on_dressed() -> void:
	_head.light_color = _body.get("beam")
	if materials != null:
		var tint := _head.light_color
		materials.call("put_road", &"beam_color", Vector3(tint.r, tint.g, tint.b))


func _on_damaged(_crash: bool) -> void:
	var out: PackedInt32Array = (_car.call("damage_report") as Dictionary)["lamps_out"]
	var share: float = [1.0, ONE_LAMP, NO_LAMP][out[0] + out[1]]
	_share = share
	_burn()
	# What is left comes from the side that still works.
	_head.position.x = LAMP_SIDE * (out[0] - out[1])
	for side in 2:
		_tails[side].visible = out[2 + side] == 0


# Low beam of a car that drives on the right: a sharp cut just under the
# horizon, rising to the right to show the kerb, and less light close by.
static func _low_beam() -> Texture2D:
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


# High beam: one tight spot at the horizon, straight ahead, over a wide and weak
# spread that keeps the kerbs and what hangs over the street in sight.
static func _high_beam() -> Texture2D:
	const SIZE := 256
	var image := Image.create(SIZE, SIZE, false, Image.FORMAT_RGB8)
	var edge := tan(deg_to_rad(BEAM_ANGLE))
	for y in SIZE:
		var down := rad_to_deg(atan((y + 0.5 - SIZE * 0.5) / (SIZE * 0.5) * edge))
		for x in SIZE:
			var right := rad_to_deg(atan((x + 0.5 - SIZE * 0.5) / (SIZE * 0.5) * edge))
			var spot := exp(-pow(right / 7.5, 2.0) - pow((down + 0.2) / 3.6, 2.0))
			var tall := 5.5 if down < 0.0 else 9.0
			var spread := 0.26 * exp(-pow(right / 24.0, 2.0) - pow(down / tall, 2.0))
			var value := minf(0.86 * spot + spread, 1.0)
			image.set_pixel(x, y, Color(value, value, value))
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)
