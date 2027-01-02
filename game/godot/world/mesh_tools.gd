# Bits of geometry the city's meshes are made of. The caller sets the colour of
# the tool before a piece, if its material wants one.
extends RefCounted


static func begin() -> SurfaceTool:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	return tool


static func add(mesh: ArrayMesh, tool: SurfaceTool, material: Material) -> void:
	tool.commit(mesh)
	mesh.surface_set_material(mesh.get_surface_count() - 1, material)


## One surface drawn with the first of `layers` near and the next ones from
## `far_m` on, on a screen 1920 across. Each layer has its own corners.
static func add_layered(
	mesh: ArrayMesh, layers: Array[SurfaceTool], far_m: PackedFloat32Array, material: Material
) -> void:
	const USED := [Mesh.ARRAY_VERTEX, Mesh.ARRAY_NORMAL, Mesh.ARRAY_TEX_UV, Mesh.ARRAY_TEX_UV2]
	var all := []
	var far := {}
	for i in layers.size():
		layers[i].index()
		var arrays := layers[i].commit_to_arrays()
		if i == 0:
			all = arrays
			continue
		var first := (all[Mesh.ARRAY_VERTEX] as PackedVector3Array).size()
		var corners: PackedInt32Array = arrays[Mesh.ARRAY_INDEX]
		for k in corners.size():
			corners[k] += first
		for kind: int in USED:
			if all[kind] != null:
				all[kind] += arrays[kind]
		# Godot takes the size of the smallest thing worth drawing, and a pixel at
		# that distance is about this large.
		far[far_m[i - 1] * 0.0013] = corners
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, all, [], far)
	mesh.surface_set_material(mesh.get_surface_count() - 1, material)


## Gives `mesh` what throws its shadow in its place, for dc-bridge/src/world.rs: `wood`,
## if any, and the leaves of `crown` cut out of solid triangles instead of pictures. The
## card of a sprig becomes three leaves; the piece of a long one, a narrower piece.
## Both tools are used before they are indexed.
static func shade(mesh: ArrayMesh, wood: SurfaceTool, crown: SurfaceTool, long := false) -> void:
	# The dummy renderer has no instance buffer to copy for the shadow mesh.
	if DisplayServer.get_name() == "headless":
		return
	const CARD := 6
	const LEAVES: PackedVector2Array = [
		Vector2(0.5, 1.0),
		Vector2(0.04, 0.45),
		Vector2(0.26, 0.17),
		Vector2(0.5, 1.0),
		Vector2(0.37, 0.0),
		Vector2(0.63, 0.0),
		Vector2(0.5, 1.0),
		Vector2(0.74, 0.17),
		Vector2(0.96, 0.45)
	]
	const LONG: PackedVector2Array = [
		Vector2(0.2, 0.0),
		Vector2(0.8, 0.0),
		Vector2(0.8, 1.0),
		Vector2(0.2, 0.0),
		Vector2(0.8, 1.0),
		Vector2(0.2, 1.0)
	]
	var at: PackedVector3Array = crown.commit_to_arrays()[Mesh.ARRAY_VERTEX]
	var solid := PackedVector3Array()
	if wood != null:
		solid.append_array(wood.commit_to_arrays()[Mesh.ARRAY_VERTEX])
	for i in range(0, at.size(), CARD):
		for spot in LONG if long else LEAVES:
			var near := at[i].lerp(at[i + 1], spot.x)
			solid.append(near.lerp(at[i + 5].lerp(at[i + 2], spot.x), spot.y))
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = solid
	var shape := ArrayMesh.new()
	shape.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var plain := StandardMaterial3D.new()
	plain.cull_mode = BaseMaterial3D.CULL_DISABLED
	shape.surface_set_material(0, plain)
	mesh.set_meta("shade", shape)


static func tube(
	tool: SurfaceTool, a: Vector3, b: Vector3, ra: float, rb: float, sides: int
) -> void:
	var way := (b - a).normalized()
	var side := (Vector3.RIGHT if absf(way.x) < 0.9 else Vector3.UP).cross(way).normalized()
	for i in sides:
		var n0 := side.rotated(way, TAU * i / sides)
		var n1 := side.rotated(way, TAU * (i + 1) / sides)
		var quad := [[a + n0 * ra, n0], [b + n0 * rb, n0], [b + n1 * rb, n1], [a + n1 * ra, n1]]
		for k: int in [0, 2, 1, 0, 3, 2]:
			tool.set_normal(quad[k][1])
			tool.set_uv(Vector2.ZERO)
			tool.add_vertex(quad[k][0])


## A tube through `points`, as thick as `radii` at each, with no joints to see.
static func pipe(
	tool: SurfaceTool, points: Array[Vector3], radii: PackedFloat32Array, sides: int
) -> void:
	var last := points.size() - 1
	var side := Vector3.ZERO
	var rings: Array[PackedVector3Array] = []
	for i in last + 1:
		var way := (points[mini(i + 1, last)] - points[maxi(i - 1, 0)]).normalized()
		# Each ring follows the one before, so the tube does not twist.
		if i == 0:
			side = (Vector3.RIGHT if absf(way.x) < 0.9 else Vector3.UP).cross(way)
		side = (side - way * side.dot(way)).normalized()
		var ring := PackedVector3Array()
		for k in sides:
			ring.append(side.rotated(way, TAU * k / sides))
		rings.append(ring)
	for i in last:
		for k in sides:
			var next := (k + 1) % sides
			for pick: Vector2i in [
				Vector2i(0, k),
				Vector2i(1, next),
				Vector2i(1, k),
				Vector2i(0, k),
				Vector2i(0, next),
				Vector2i(1, next)
			]:
				var normal := rings[i + pick.x][pick.y]
				tool.set_normal(normal)
				tool.set_uv(Vector2.ZERO)
				tool.add_vertex(points[i + pick.x] + normal * radii[i + pick.x])


static func box(tool: SurfaceTool, center: Vector3, size: Vector3) -> void:
	for axis in 3:
		for way: float in [-1.0, 1.0]:
			var n := Vector3.ZERO
			n[axis] = way
			var u := Vector3.ZERO
			u[(axis + 1) % 3] = size[(axis + 1) % 3] * 0.5
			var v := Vector3.ZERO
			v[(axis + 2) % 3] = size[(axis + 2) % 3] * 0.5 * way
			var middle := center + n * size[axis] * 0.5
			var corners := [middle - u - v, middle + u - v, middle + u + v, middle - u + v]
			for k: int in [0, 2, 1, 0, 3, 2]:
				tool.set_normal(n)
				tool.set_uv(Vector2.ZERO)
				tool.add_vertex(corners[k])


## Part of an egg: `turn` around +Y and `rise` from the horizon, from and to, in
## radians, with 0 of the turn at -Z. `inside` faces the middle.
static func egg(
	tool: SurfaceTool,
	center: Vector3,
	radii: Vector3,
	turn: Vector2,
	rise: Vector2,
	inside := false
) -> void:
	const ACROSS := 14
	const UP := 7
	var out := func(i: int, j: int) -> Vector3:
		var a := lerpf(turn.x, turn.y, float(i) / ACROSS)
		var b := lerpf(rise.x, rise.y, float(j) / UP)
		return Vector3(sin(a) * cos(b), sin(b), -cos(a) * cos(b))
	var order := [0, 1, 2, 0, 2, 3] if inside else [0, 2, 1, 0, 3, 2]
	for i in ACROSS:
		for j in UP:
			var quad := [
				out.call(i, j), out.call(i, j + 1), out.call(i + 1, j + 1), out.call(i + 1, j)
			]
			for k: int in order:
				var way: Vector3 = quad[k]
				tool.set_normal((way / radii).normalized() * (-1.0 if inside else 1.0))
				tool.set_uv(Vector2.ZERO)
				tool.add_vertex(center + way * radii)


## An upright rectangle with its UV from 1 to 2, from the top left as seen from
## the front: 0 is left for what has no drawing. It faces -Z, or +Z.
static func panel(tool: SurfaceTool, center: Vector3, size: Vector2, back := false) -> void:
	var way := 1.0 if back else -1.0
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		var aside := (corner - Vector2(0.5, 0.5)) * size * Vector2(way, -1.0)
		tool.set_normal(Vector3(0, 0, way))
		tool.set_uv(corner + Vector2.ONE)
		tool.add_vertex(center + Vector3(aside.x, aside.y, 0))


## A flat shape facing -Z, its corners clockwise as seen from the front.
static func plate(tool: SurfaceTool, corners: PackedVector2Array, z: float) -> void:
	for i in range(1, corners.size() - 1):
		for k: int in [0, i, i + 1]:
			tool.set_normal(Vector3.FORWARD)
			tool.set_uv(Vector2.ZERO)
			tool.add_vertex(Vector3(-corners[k].x, corners[k].y, z))
