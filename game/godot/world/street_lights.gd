# Real lights for the street lamps around the camera. The whole city is lit by
# the lamp map (ground.gdshader); within FADE metres these take over, because
# only a real light shines on the car and glints on the wet road.
extends Node3D

const LAMPS := 24
const REACH := 74.0
const FADE_BEGIN := 40.0
const FADE_LENGTH := 22.0
const REFRESH_S := 0.12
## Lamps mirrored in the wet road, further out than the real lights.
const GLINTS := 24
const GLINT_REACH := 170.0
## The neon signs close by have lights of their own.
const NEONS := 20
const NEON_REACH := 42.0
const NEON_SHARE := 0.34
const MIRRORED_NEONS := 10
## A light never comes on or goes out at once: it takes this long, s.
const TURN_S := 0.5
## What is behind the camera counts as this much further.
const BEHIND := 1.7
const LED := Color(0.86, 0.93, 1.0)
const SODIUM := Color(1.0, 0.69, 0.35)
## By the w of DcWorld.lamps_near; from the third on, neon_tone in facade.gdshader.
const COLORS := [
	LED,
	SODIUM,
	Color(1.0, 0.27, 0.68),
	Color(0.25, 0.88, 1.0),
	Color(1.0, 0.68, 0.22),
	Color(0.77, 0.38, 1.0),
	Color(1.0, 0.25, 0.25),
	Color(0.35, 1.0, 0.63),
]


## One light of the pool and the lamp it stands for.
class Lit:
	extends RefCounted
	var light: SpotLight3D
	var share := 1.0
	## 0 out, 1 fully on, and where it is going.
	var level := 0.0
	var wanted := false


@export var energy := 14.0
@export var world_path: NodePath

## How far the lamps have come on, 0..1.
var strength := 1.0
var materials: RefCounted

var _world: Node3D
var _lamps: Array[Lit] = []
var _neons: Array[Lit] = []
var _wait := 0.0
## The next lights come on at once: the camera has just been put somewhere else.
var _at_once := true
var _last := Vector3.INF


func _ready() -> void:
	_world = get_node(world_path)
	for i in LAMPS:
		_lamps.append(_make(24.0, FADE_BEGIN, FADE_LENGTH))
	for i in NEONS:
		_neons.append(_make(9.0, NEON_REACH - 16.0, 14.0))
		_neons[i].light.light_specular = 0.08


func _make(reach: float, fade_begin: float, fade_length: float) -> Lit:
	var lit := Lit.new()
	lit.light = SpotLight3D.new()
	lit.light.rotation.x = -PI * 0.5
	lit.light.spot_range = reach
	lit.light.spot_angle = 74.0
	lit.light.spot_angle_attenuation = 0.7
	lit.light.spot_attenuation = 1.1
	# The wet road mirrors the lamps by itself; twice would burn a hole in it.
	lit.light.light_specular = 0.28
	lit.light.distance_fade_enabled = true
	lit.light.distance_fade_begin = fade_begin
	lit.light.distance_fade_length = fade_length
	lit.light.visible = false
	add_child(lit.light)
	return lit


func _process(delta: float) -> void:
	_wait -= delta
	if _wait <= 0.0:
		_wait = REFRESH_S
		refresh()
	for lit: Lit in _lamps + _neons:
		if not lit.light.visible:
			continue
		lit.level = move_toward(lit.level, 1.0 if lit.wanted else 0.0, delta / TURN_S)
		lit.light.visible = lit.wanted or lit.level > 0.0
		lit.light.light_energy = energy * strength * lit.share * lit.level


## How many lights are on, for tests.
func shining() -> int:
	return (_lamps + _neons).filter(func(lit: Lit) -> bool: return lit.light.visible).size()


func refresh() -> void:
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	var at := camera.global_position
	_at_once = _last.distance_to(at) > 30.0
	_last = at
	var lamps: Array[Vector4] = []
	var neons: Array[Vector4] = []
	if strength > 0.0:
		for lamp: Vector4 in _world.call("lamps_near", at, GLINT_REACH):
			if lamp.w > 1.5:
				neons.append(lamp)
			else:
				lamps.append(lamp)
	var ahead := -camera.global_basis.z
	for list: Array[Vector4] in [lamps, neons]:
		list.sort_custom(
			func(a: Vector4, b: Vector4) -> bool: return _far(a, at, ahead) < _far(b, at, ahead)
		)
	_place(_lamps, lamps, at, REACH)
	_place(_neons, neons, at, NEON_REACH)
	_mirror(lamps, neons, camera)


# A light behind the camera is worth less, as only its glow is seen.
func _far(lamp: Vector4, at: Vector3, ahead: Vector3) -> float:
	var way := Vector3(lamp.x, lamp.y, lamp.z) - at
	return way.length() * (BEHIND if way.dot(ahead) < -4.0 else 1.0)


# A lamp keeps its light while it is wanted, and a light only moves on when the
# lamp it leaves is dark.
func _place(pool: Array[Lit], near: Array[Vector4], at: Vector3, reach: float) -> void:
	var wanted := {}
	for lamp in near:
		if wanted.size() == pool.size():
			break
		var spot := Vector3(lamp.x, lamp.y, lamp.z)
		if spot.distance_squared_to(at) < reach * reach:
			wanted[spot] = int(lamp.w)
	var free: Array[Lit] = []
	for lit in pool:
		lit.wanted = lit.light.visible and wanted.has(lit.light.position)
		if lit.wanted:
			wanted.erase(lit.light.position)
		elif not lit.light.visible or _at_once:
			free.append(lit)
	for spot: Vector3 in wanted:
		if free.is_empty():
			break
		var lit: Lit = free.pop_back()
		var kind: int = wanted[spot]
		lit.light.light_color = COLORS[kind]
		lit.share = [1.0, 0.9][kind] if kind < 2 else NEON_SHARE
		lit.light.position = spot
		lit.light.visible = true
		lit.level = 1.0 if _at_once else 0.0
		lit.wanted = true


func _mirror(lamps: Array[Vector4], neons: Array[Vector4], camera: Camera3D) -> void:
	if materials == null:
		return
	var spots := PackedVector4Array()
	var colors := PackedVector3Array()
	_reflect(neons, camera, MIRRORED_NEONS, NEON_REACH, NEON_SHARE, spots, colors)
	_reflect(lamps, camera, GLINTS, GLINT_REACH, 1.0, spots, colors)
	materials.call("put", &"glint_count", spots.size())
	spots.resize(GLINTS)
	colors.resize(GLINTS)
	materials.call("put", &"glint_at", spots)
	materials.call("put", &"glint_color", colors)


# Every one fades on its way out, by distance and by its place in the queue, or
# glints would pop in on the road.
func _reflect(
	near: Array[Vector4],
	camera: Camera3D,
	most: int,
	reach: float,
	power: float,
	spots: PackedVector4Array,
	colors: PackedVector3Array
) -> void:
	var ahead := -camera.global_basis.z
	var end := mini(spots.size() + most, GLINTS)
	var seen: Array[Vector4] = near.filter(
		func(lamp: Vector4) -> bool:
			return (Vector3(lamp.x, lamp.y, lamp.z) - camera.global_position).dot(ahead) > -6.0
	)
	var last := reach
	if seen.size() > end - spots.size():
		last = minf(_far(seen[end - spots.size()], camera.global_position, ahead), reach)
	for lamp in seen:
		if spots.size() == end:
			break
		var spot := Vector3(lamp.x, lamp.y, lamp.z)
		var way := spot - camera.global_position
		var share := power * strength
		share *= 1.0 - smoothstep(last * 0.7, last, way.length())
		share *= smoothstep(-6.0, -1.0, way.dot(ahead))
		var color: Color = COLORS[int(lamp.w)].srgb_to_linear()
		spots.append(Vector4(spot.x, spot.y, spot.z, share))
		colors.append(Vector3(color.r, color.g, color.b))
