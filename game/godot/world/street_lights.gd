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
## The crown of a mast of Avenida Paulista: stronger, and higher up.
const MAST_SHARE := 3.4
const LAMP_RANGE_M := 24.0
const MAST_RANGE_M := 40.0
const MIRRORED_NEONS := 10
## The window under a neon sign, as a surface that shines on the pavement: its size,
## how far under the sign its middle is and how far in front of the wall, m.
const WINDOW := Vector2(3.6, 1.9)
const WINDOW_UNDER_M := 1.5
const WINDOW_AHEAD_M := 0.25
const WINDOW_REACH_M := 11.0
const WINDOW_ENERGY := 2.6
## What is behind the glass is lit warm, whatever the colour of the sign.
const INDOORS := Color(1.0, 0.78, 0.52)
const INDOORS_SHARE := 0.55
## A light never comes on or goes out at once: it takes this long, s.
const TURN_S := 0.5
## What is behind the camera counts as this much further.
const BEHIND := 1.7
const LED := Color(0.86, 0.93, 1.0)
const SODIUM := Color(1.0, 0.69, 0.35)
## The lamp hangs this far under its own case, which would shade it, m.
const UNDER_CASE_M := 0.45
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
	var light: Light3D
	var spot := Vector3.INF
	var share := 1.0
	## 0 out, 1 fully on, and where it is going.
	var level := 0.0
	var wanted := false


@export var energy := 14.0
@export var world_path: NodePath

## How far the lamps have come on, 0..1.
var strength := 1.0
var materials: RefCounted
## How many shop windows shine on the street.
var shops := 0:
	set(value):
		shops = value
		_fit_windows()
## How far from the camera the lamps throw shadows, m. 0 for none.
var shadows_m := 0.0:
	set(value):
		shadows_m = value
		for lit in _lamps:
			lit.light.shadow_enabled = value > 0.0
			lit.light.distance_fade_shadow = value

var _world: Node3D
var _lamps: Array[Lit] = []
var _neons: Array[Lit] = []
var _windows: Array[Lit] = []
var _wait := 0.0
## The next lights come on at once: the camera has just been put somewhere else.
var _at_once := true
var _last := Vector3.INF


func _ready() -> void:
	_world = get_node(world_path)
	for i in LAMPS:
		_lamps.append(_make(LAMP_RANGE_M, FADE_BEGIN, FADE_LENGTH))
	for i in NEONS:
		_neons.append(_make(9.0, NEON_REACH - 16.0, 14.0))
		_neons[i].light.light_specular = 0.08


func _fit_windows() -> void:
	while _windows.size() > shops:
		(_windows.pop_back() as Lit).light.queue_free()
	while _windows.size() < shops:
		var window := AreaLight3D.new()
		window.area_size = WINDOW
		window.area_range = WINDOW_REACH_M
		# The wet road and the paint mirror the window itself.
		window.light_specular = 0.0
		window.distance_fade_enabled = true
		window.distance_fade_begin = NEON_REACH - 14.0
		window.distance_fade_length = 12.0
		window.visible = false
		add_child(window)
		var lit := Lit.new()
		lit.light = window
		lit.share = WINDOW_ENERGY / energy
		_windows.append(lit)


func _make(reach: float, fade_begin: float, fade_length: float) -> Lit:
	var lit := Lit.new()
	var spot := SpotLight3D.new()
	lit.light = spot
	spot.rotation.x = -PI * 0.5
	spot.spot_range = reach
	spot.spot_angle = 74.0
	spot.spot_angle_attenuation = 0.7
	spot.spot_attenuation = 1.1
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
	for lit: Lit in _lamps + _neons + _windows:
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
	_place(_windows, neons, at, NEON_REACH)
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
			wanted[spot] = lamp.w
	var free: Array[Lit] = []
	for lit in pool:
		lit.wanted = lit.light.visible and wanted.has(lit.spot)
		if lit.wanted:
			wanted.erase(lit.spot)
		elif not lit.light.visible or _at_once:
			free.append(lit)
	for spot: Vector3 in wanted:
		if free.is_empty():
			break
		var lit: Lit = free.pop_back()
		var kind := int(wanted[spot])
		var mast: bool = fmod(wanted[spot], 1.0) > 0.25
		lit.spot = spot
		if lit.light is AreaLight3D:
			lit.light.light_color = COLORS[kind].lerp(INDOORS, INDOORS_SHARE)
			_face_street(lit.light, spot)
		else:
			lit.light.light_color = COLORS[kind]
			lit.share = [1.0, 0.9][kind] if kind < 2 else NEON_SHARE
			if kind < 2:
				lit.share *= MAST_SHARE if mast else 1.0
				(lit.light as SpotLight3D).spot_range = MAST_RANGE_M if mast else LAMP_RANGE_M
			lit.light.position = spot + Vector3.DOWN * UNDER_CASE_M
		lit.light.visible = true
		lit.level = 1.0 if _at_once else 0.0
		lit.wanted = true


# A sign hangs on a wall along the street, so the window looks at the closest road.
func _face_street(window: Light3D, sign_at: Vector3) -> void:
	var road: Transform3D = _world.call("nearest_road", sign_at)
	var along := road.basis.z
	var out := (road.origin - sign_at).slide(Vector3.UP)
	out = out.slide(along.slide(Vector3.UP).normalized()).normalized()
	if out.is_zero_approx():
		out = Vector3.FORWARD
	var middle := sign_at + Vector3.DOWN * WINDOW_UNDER_M + out * WINDOW_AHEAD_M
	window.global_transform = Transform3D(Basis.looking_at(out), middle)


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
