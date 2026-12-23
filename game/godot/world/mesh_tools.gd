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
