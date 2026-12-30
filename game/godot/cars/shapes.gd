# Solid shapes for what the game draws by code, such as wheels and exhausts: each function
# adds triangles to a SurfaceTool, and `add` turns the tool into a surface of a mesh.
extends RefCounted

const MADE_OF := "made_of_%d"


static func start() -> SurfaceTool:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	return tool


static func add(mesh: ArrayMesh, tool: SurfaceTool, material: Material) -> void:
	# Before the index: the engine complains about one without corners.
	if tool.commit_to_arrays()[Mesh.ARRAY_VERTEX] == null:
		return
	tool.index()
	put(mesh, tool.commit_to_arrays(), material)


## One more surface, from arrays that `arrays_of` can give back.
static func put(mesh: ArrayMesh, arrays: Array, material: Material) -> void:
	var surface := mesh.get_surface_count()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	mesh.surface_set_material(surface, material)
	mesh.set_meta(StringName(MADE_OF % surface), arrays)


## The arrays a surface was made from. Asking the mesh for them would make everything
## wait for the graphics card.
static func arrays_of(mesh: ArrayMesh, surface: int) -> Array:
	return (mesh.get_meta(StringName(MADE_OF % surface)) as Array).duplicate()


static func metal(color: Color, roughness: float, metallic: float) -> StandardMaterial3D:
	var out := StandardMaterial3D.new()
	out.albedo_color = color
	out.roughness = roughness
	out.metallic = metallic
	return out


## Spins [radius, x] rows around the axle. Smooth around it, sharp from one row
## to the next. `inward` faces the axle instead of away from it.
static func lathe(tool: SurfaceTool, rows: Array, sides: int, inward: bool) -> void:
	for i in rows.size() - 1:
		var from := Vector2(rows[i][0], rows[i][1])
		var to := Vector2(rows[i + 1][0], rows[i + 1][1])
		# Rows go from the outside in, so the face looks out along +X.
		var slope := Vector2(to.y - from.y, from.x - to.x).normalized()
		if inward:
			slope = Vector2(-absf(slope.x), slope.y)
		for k in sides:
			var a := Vector2.from_angle(TAU * k / sides)
			var b := Vector2.from_angle(TAU * (k + 1) / sides)
			var corners := [
				Vector3(from.y, a.y * from.x, a.x * from.x),
				Vector3(from.y, b.y * from.x, b.x * from.x),
				Vector3(to.y, b.y * to.x, b.x * to.x),
				Vector3(to.y, a.y * to.x, a.x * to.x),
			]
			var na := Vector3(slope.y, a.y * slope.x, a.x * slope.x)
			var nb := Vector3(slope.y, b.y * slope.x, b.x * slope.x)
			quad(tool, corners, [na, nb, nb, na])


## Short cylinder facing +X.
static func stud(tool: SurfaceTool, at: Vector2, radius: float, back: float, top: float) -> void:
	const SIDES := 10
	for i in SIDES:
		var a := Vector2.from_angle(TAU * i / SIDES)
		var b := Vector2.from_angle(TAU * (i + 1) / SIDES)
		var pa := at + a * radius
		var pb := at + b * radius
		var na := Vector3(0, a.y, a.x)
		var nb := Vector3(0, b.y, b.x)
		quad(
			tool,
			[
				Vector3(back, pa.y, pa.x),
				Vector3(back, pb.y, pb.x),
				Vector3(top, pb.y, pb.x),
				Vector3(top, pa.y, pa.x),
			],
			[na, nb, nb, na]
		)
		_triangle(
			tool,
			[Vector3(top, at.y, at.x), Vector3(top, pa.y, pa.x), Vector3(top, pb.y, pb.x)],
			[Vector3.RIGHT, Vector3.RIGHT, Vector3.RIGHT]
		)


## Bar through [radius, half width, front x, angle] stations, with bevelled front
## edges so that it catches light from the side.
static func spoke(tool: SurfaceTool, stations: Array, thick: float) -> void:
	var rings := []
	for station: Array in stations:
		var way := Vector2.from_angle(station[3])
		var side := way.orthogonal()
		var middle: Vector2 = way * station[0]
		var half: float = station[1]
		var front: float = station[2]
		var bevel := minf(half * 0.45, 0.006)
		var ring := []
		for corner: Vector2 in [
			Vector2(-half, front - thick),
			Vector2(-half, front - bevel),
			Vector2(-half + bevel, front),
			Vector2(half - bevel, front),
			Vector2(half, front - bevel),
			Vector2(half, front - thick),
		]:
			var flat := middle + side * corner.x
			ring.append(Vector3(corner.y, flat.y, flat.x))
		rings.append(ring)
	for i in rings.size() - 1:
		var near: Array = rings[i]
		var far: Array = rings[i + 1]
		var core: Vector3 = (near[0] + near[5] + far[0] + far[5]) * 0.25
		for k in 5:
			var corners := [near[k], near[k + 1], far[k + 1], far[k]]
			var normal: Vector3 = (
				(corners[1] - corners[0]).cross(corners[3] - corners[0]).normalized()
			)
			var middle: Vector3 = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25
			if normal.dot(middle - core) < 0.0:
				normal = -normal
			quad(tool, corners, [normal, normal, normal, normal])


## Plain tube along +Z, without an end.
static func tube(tool: SurfaceTool, radius: float, from: float, to: float) -> void:
	var rings: Array[PackedVector3Array] = []
	for z: float in [from, to]:
		var ring := PackedVector3Array()
		for i in 28:
			var way := Vector2.from_angle(TAU * i / 28.0) * radius
			ring.append(Vector3(way.x, way.y, z))
		rings.append(ring)
	band(tool, rings[0], rings[1], Vector3.ZERO, false)


static func block(tool: SurfaceTool, middle: Vector3, size: Vector3) -> void:
	for axis in 3:
		for way: float in [-1.0, 1.0]:
			var normal := Vector3.ZERO
			normal[axis] = way
			var across := Vector3.ZERO
			across[(axis + 1) % 3] = size[(axis + 1) % 3] * 0.5
			var over := Vector3.ZERO
			over[(axis + 2) % 3] = size[(axis + 2) % 3] * 0.5
			var face := middle + normal * size * 0.5
			var corners := [face - across - over, face + across - over]
			corners.append_array([face + across + over, face - across + over])
			quad(tool, corners, [normal, normal, normal, normal])


## Wall between two rings of the same size around the line through `middle`
## along Z.
static func band(
	tool: SurfaceTool,
	near: PackedVector3Array,
	far: PackedVector3Array,
	middle: Vector3,
	inward: bool
) -> void:
	var count := near.size()
	var normal_at := func(i: int) -> Vector3:
		var around := near[(i + 1) % count] - near[posmod(i - 1, count)]
		var normal := around.cross(far[i] - near[i]).normalized()
		var out := (near[i] + far[i]) * 0.5 - middle
		out.z = 0.0
		return normal if (normal.dot(out) > 0.0) != inward else -normal
	for i in count:
		var next := (i + 1) % count
		var a: Vector3 = normal_at.call(i)
		var b: Vector3 = normal_at.call(next)
		quad(tool, [near[i], near[next], far[next], far[i]], [a, b, b, a])


static func cap(tool: SurfaceTool, ring: PackedVector3Array, normal: Vector3) -> void:
	var middle := Vector3.ZERO
	for point in ring:
		middle += point / ring.size()
	for i in ring.size():
		_triangle(tool, [middle, ring[i], ring[(i + 1) % ring.size()]], [normal, normal, normal])


static func quad(tool: SurfaceTool, at: Array, normals: Array) -> void:
	_triangle(tool, [at[0], at[1], at[2]], [normals[0], normals[1], normals[2]])
	_triangle(tool, [at[0], at[2], at[3]], [normals[0], normals[2], normals[3]])


# Puts the corners in Godot's clockwise order for the side the normals face.
static func _triangle(tool: SurfaceTool, at: Array, normals: Array) -> void:
	var face: Vector3 = (at[2] - at[0]).cross(at[1] - at[0])
	if face.is_zero_approx():
		return
	var order := [0, 1, 2] if face.dot(normals[0] + normals[1] + normals[2]) > 0.0 else [0, 2, 1]
	for i: int in order:
		tool.set_normal(normals[i])
		tool.add_vertex(at[i])
