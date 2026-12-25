# Builds a closed test circuit from a few control points: road, kerbs,
# embankments and one concave collision shape, all at load time.
# Each point is (x, y, z, bank): metres in the track's frame, and bank in
# degrees, applied towards the inside of the turn at that point.
extends Node3D

const STEP := 2.0
const GROUND_Y := -0.3
const EMBANKMENT_SLOPE := 1.6
const KERB_RAISE := 0.035

@export var road_width := 10.0
@export var kerb_width := 1.0
## Paved areas the map shows beside the track (x, z, width, depth), metres.
@export var map_areas: Array[Rect2] = []
@export var road_material: Material
@export var kerb_material: Material
@export var embankment_material: Material
@export var points := PackedVector4Array(
	[
		Vector4(0, 0.05, 85, 0),
		Vector4(0, 0.05, 40, 0),
		Vector4(0, 0.05, -220, 0),
		Vector4(0, 0.05, -255, 0),
		Vector4(8, 0.05, -292, 2),
		Vector4(30, 0.05, -310, 3),
		Vector4(52, 0.05, -292, 2),
		Vector4(60, 0.2, -245, 0),
		Vector4(110, 2.0, -180, 3),
		Vector4(80, 4.2, -110, 3),
		Vector4(138, 6.8, -45, 2),
		Vector4(205, 11.0, -5, 0),
		Vector4(265, 14.2, 12, 0),
		Vector4(295, 15.0, 15, 0),
		Vector4(330, 12.8, 10, 2),
		Vector4(385, 6.5, 60, 6),
		Vector4(395, 0.05, 155, 8),
		Vector4(335, 0.05, 230, 6),
		Vector4(235, 0.05, 250, 0),
		Vector4(125, 0.05, 220, 3),
		Vector4(42, 0.05, 165, 3),
		Vector4(0, 0.05, 105, 0),
	]
)

## Centre line, closed. Read by tests and AI drivers.
var curve := Curve3D.new()
var _bank_offsets := PackedFloat32Array()
var _signed_banks := PackedFloat32Array()


func _ready() -> void:
	_build_curve()
	_build_road()


## Distance along the centre line nearest to a point in global coordinates.
func offset_of(global_point: Vector3) -> float:
	return curve.get_closest_offset(to_local(global_point))


## Centre line point at a distance along the track, wrapped, global.
func point_at(offset: float) -> Vector3:
	return to_global(curve.sample_baked(fposmod(offset, curve.get_baked_length()), true))


## Centre line as global points in driving order, for `DcCar.follow_route`.
func route_points() -> PackedVector3Array:
	var points := PackedVector3Array()
	for p in curve.get_baked_points():
		points.append(to_global(p))
	return points


## The circuit as the HUD's map wants it. See hud/map/street_mesh.gd.
func map_streets() -> Array:
	var line := PackedVector2Array()
	for p in route_points():
		line.append(Vector2(p.x, p.z))
	return [{"points": line, "width": road_width, "main": true, "closed": true}]


## Paved areas beside the track, in world metres.
func map_blocks() -> Array:
	return map_areas


func length() -> float:
	return curve.get_baked_length()


## Shape of the track seen from above, m, without building it.
func outline() -> PackedVector2Array:
	_build_curve()
	var line := PackedVector2Array()
	for offset in range(0, int(curve.get_baked_length()), 8):
		var at := curve.sample_baked(offset, true)
		line.append(Vector2(at.x, at.z))
	line.append(line[0])
	return line


func _build_curve() -> void:
	var count := points.size()
	curve.bake_interval = 0.5
	for i in count + 1:
		var p := _pos(i % count)
		var before := _pos((i - 1 + count) % count)
		var after := _pos((i + 1) % count)
		# Catmull-Rom direction, with each handle a third of its own segment:
		# uneven spacing between points then cannot overshoot or loop.
		var direction := (after - before).normalized()
		var in_handle := -direction * p.distance_to(before) / 3.0
		var out_handle := direction * p.distance_to(after) / 3.0
		# Monotone vertical handles keep flat sections and hill extrema from
		# dipping below ground or overshooting the crest.
		if (p.y - before.y) * (after.y - p.y) <= 0.0:
			in_handle.y = 0.0
			out_handle.y = 0.0
		curve.add_point(p, in_handle, out_handle)
	for i in count:
		var p := _pos(i)
		var before := _pos((i - 1 + count) % count)
		var after := _pos((i + 1) % count)
		var tangent := (after - before).normalized()
		var flat_right := tangent.cross(Vector3.UP).normalized()
		var turn := ((after - p).normalized() - (p - before).normalized()).dot(flat_right)
		_bank_offsets.append(curve.get_closest_offset(p))
		_signed_banks.append(points[i].w * signf(turn))


func _pos(i: int) -> Vector3:
	var p := points[i]
	return Vector3(p.x, p.y, p.z)


func _bank_at(offset: float) -> float:
	# Smoothstep blend between signed banks at control points: zero derivative
	# at every vertex and smooth zero-crossing across S-curve inflections.
	var total := curve.get_baked_length()
	var count := _bank_offsets.size()
	for i in count:
		var start: float = _bank_offsets[i]
		var end: float = _bank_offsets[(i + 1) % count]
		var span := fposmod(end - start, total)
		var into := fposmod(offset - start, total)
		if into <= span and span > 0.0:
			var t := smoothstep(0.0, 1.0, into / span)
			return lerpf(_signed_banks[i], _signed_banks[(i + 1) % count], t)
	return 0.0


func _frame(offset: float) -> Dictionary:
	var total := curve.get_baked_length()
	var here := curve.sample_baked(fposmod(offset, total), true)
	var ahead := curve.sample_baked(fposmod(offset + STEP, total), true)
	var behind := curve.sample_baked(fposmod(offset - STEP, total), true)
	var tangent := (ahead - behind).normalized()
	var flat_right := tangent.cross(Vector3.UP).normalized()
	var bank := deg_to_rad(_bank_at(offset))
	var right := flat_right.rotated(tangent, bank)
	# Superelevation raises the road towards the outside of the turn instead of
	# digging the inside kerb below the grass plane.
	var s := sin(bank)
	var span := road_width * 0.5 + kerb_width + 1.3
	here.y += span * (sqrt(s * s + 0.0001) - 0.01)
	return {
		"center": here,
		"right": right,
		"flat_right": flat_right,
		"normal": right.cross(tangent).normalized(),
	}


func _build_road() -> void:
	var total := curve.get_baked_length()
	var samples := int(ceil(total / STEP))
	var frames: Array[Dictionary] = []
	for i in samples + 1:
		frames.append(_frame(i * total / samples))

	var road := SurfaceTool.new()
	var kerb := SurfaceTool.new()
	var bank := SurfaceTool.new()
	for tool in [road, kerb, bank]:
		tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var collision := PackedVector3Array()
	var half := road_width * 0.5

	for i in samples:
		var a: Dictionary = frames[i]
		var b: Dictionary = frames[i + 1]
		var va := i * total / samples / 10.0
		var vb := (i + 1) * total / samples / 10.0
		var strip_uvs := [
			Vector2(0, va),
			Vector2(0, vb),
			Vector2(1, vb),
			Vector2(1, va),
		]
		for side in [-1.0, 1.0]:
			var a_edge: Vector3 = a.center + a.right * half * side
			var b_edge: Vector3 = b.center + b.right * half * side
			var a_kerb: Vector3 = a_edge + a.right * kerb_width * side
			var b_kerb: Vector3 = b_edge + b.right * kerb_width * side
			var a_low := _ground_point(a_kerb, a.flat_right * side)
			var b_low := _ground_point(b_kerb, b.flat_right * side)
			# Kerb: raised at the road edge, flush at its outer side.
			var a_top: Vector3 = a_edge + a.normal * KERB_RAISE
			var b_top: Vector3 = b_edge + b.normal * KERB_RAISE
			_quad(kerb, collision, a_top, b_top, b_kerb, a_kerb, strip_uvs)
			_quad(bank, collision, a_kerb, b_kerb, b_low, a_low, strip_uvs)
		var a_left: Vector3 = a.center - a.right * half
		var a_right: Vector3 = a.center + a.right * half
		var b_left: Vector3 = b.center - b.right * half
		var b_right: Vector3 = b.center + b.right * half
		_quad(road, collision, a_left, b_left, b_right, a_right, strip_uvs)

	var mesh := ArrayMesh.new()
	for pair in [[road, road_material], [kerb, kerb_material], [bank, embankment_material]]:
		var tool: SurfaceTool = pair[0]
		tool.commit(mesh)
		mesh.surface_set_material(mesh.get_surface_count() - 1, pair[1])
	var visual := MeshInstance3D.new()
	visual.name = "RoadMesh"
	visual.mesh = mesh
	add_child(visual)

	var shape := ConcavePolygonShape3D.new()
	shape.backface_collision = true
	shape.set_faces(collision)
	var body := StaticBody3D.new()
	body.name = "RoadBody"
	body.set_meta("dc_grip", 1.0)
	var holder := CollisionShape3D.new()
	holder.shape = shape
	body.add_child(holder)
	add_child(body)


func _ground_point(edge: Vector3, outward: Vector3) -> Vector3:
	var height := maxf(edge.y - GROUND_Y, 0.0)
	var low := edge + outward * height * EMBANKMENT_SLOPE
	low.y = GROUND_Y
	return low


# Emits two front-facing upward triangles so both sides of the track receive
# consistent directional lighting and shadows.
func _quad(
	tool: SurfaceTool,
	faces: PackedVector3Array,
	p0: Vector3,
	p1: Vector3,
	p2: Vector3,
	p3: Vector3,
	uvs: Array,
) -> void:
	var normal := (p2 - p0).cross(p1 - p0).normalized()
	var indices := [0, 1, 2, 0, 2, 3]
	if normal.y < 0.0:
		normal = -normal
		indices = [0, 2, 1, 0, 3, 2]
	var corners := [p0, p1, p2, p3]
	for index in indices:
		tool.set_normal(normal)
		tool.set_uv(uvs[index])
		tool.add_vertex(corners[index])
		faces.append(corners[index])
