# Real lights for the street lamps around the camera. The whole city is lit by
# the lamp map (ground.gdshader); within FADE metres these take over, because
# only a real light shines on the car and glints on the wet road.
extends Node3D

const POOL := 26
const REACH := 74.0
const FADE_BEGIN := 40.0
const FADE_LENGTH := 22.0
const REFRESH_S := 0.12
## Lamps mirrored in the wet road, further out than the real lights.
const GLINTS := 24
const GLINT_REACH := 170.0
const LED := Color(0.86, 0.93, 1.0)
const SODIUM := Color(1.0, 0.69, 0.35)

@export var energy := 14.0
@export var world_path: NodePath

## How far the lamps have come on, 0..1.
var strength := 1.0
var materials: RefCounted

var _world: Node3D
var _pool: Array[SpotLight3D] = []
var _wait := 0.0


func _ready() -> void:
	_world = get_node(world_path)
	for i in POOL:
		var lamp := SpotLight3D.new()
		lamp.rotation.x = -PI * 0.5
		lamp.spot_range = 24.0
		lamp.spot_angle = 74.0
		lamp.spot_angle_attenuation = 0.7
		lamp.spot_attenuation = 1.1
		lamp.light_specular = 0.6
		lamp.distance_fade_enabled = true
		lamp.distance_fade_begin = FADE_BEGIN
		lamp.distance_fade_length = FADE_LENGTH
		lamp.visible = false
		add_child(lamp)
		_pool.append(lamp)


func _process(delta: float) -> void:
	_wait -= delta
	if _wait > 0.0:
		return
	_wait = REFRESH_S
	refresh()


func refresh() -> void:
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	var at := camera.global_position
	var near: Array[Vector4] = []
	near.assign(_world.call("lamps_near", at, GLINT_REACH) if strength > 0.0 else [])
	near.sort_custom(func(a: Vector4, b: Vector4) -> bool: return _gap(a, at) < _gap(b, at))
	_place(near, at)
	_mirror(near, camera)


func _gap(lamp: Vector4, at: Vector3) -> float:
	return Vector3(lamp.x, lamp.y, lamp.z).distance_squared_to(at)


# A lamp keeps its light while it is in reach, so nothing blinks on the way.
func _place(near: Array[Vector4], at: Vector3) -> void:
	var wanted := {}
	for lamp in near.slice(0, POOL):
		if _gap(lamp, at) < REACH * REACH:
			wanted[Vector3(lamp.x, lamp.y, lamp.z)] = lamp.w > 0.5
	var free: Array[SpotLight3D] = []
	for light in _pool:
		if light.visible and wanted.has(light.position):
			wanted.erase(light.position)
		else:
			free.append(light)
	for light in free:
		light.visible = not wanted.is_empty()
		if light.visible:
			var spot: Vector3 = wanted.keys()[0]
			light.light_color = SODIUM if wanted[spot] else LED
			light.position = spot
			wanted.erase(spot)
	for light in _pool:
		light.light_energy = energy * strength * (0.9 if light.light_color == SODIUM else 1.0)


func _mirror(near: Array[Vector4], camera: Camera3D) -> void:
	if materials == null:
		return
	var spots := PackedVector4Array()
	var colors := PackedVector3Array()
	var ahead := -camera.global_basis.z
	for lamp in near:
		if spots.size() == GLINTS:
			break
		var spot := Vector3(lamp.x, lamp.y, lamp.z)
		var way := spot - camera.global_position
		if way.dot(ahead) < -6.0:
			continue
		# Fade at the end of the reach, or glints would pop in on the road.
		var share := 1.0 - smoothstep(GLINT_REACH * 0.7, GLINT_REACH, way.length())
		share *= strength
		var color := (SODIUM if lamp.w > 0.5 else LED).srgb_to_linear()
		spots.append(Vector4(spot.x, spot.y, spot.z, share))
		colors.append(Vector3(color.r, color.g, color.b))
	materials.call("put", &"glint_count", spots.size())
	spots.resize(GLINTS)
	colors.resize(GLINTS)
	materials.call("put", &"glint_at", spots)
	materials.call("put", &"glint_color", colors)
