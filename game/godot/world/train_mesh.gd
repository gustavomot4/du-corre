# Builds the cars of the trains: one mesh for the end of a train, facing -Z, and one
# for its middle, in metres over the top of the rails. COLOR.r says what a face is,
# as train.gdshader reads it; everything else is drawn there from the place on the car.
extends RefCounted

const LONG := {"metro": 21.4, "train": 20.6}
const HALF_WIDE := 1.52
const FLOOR := 1.02
const SHOULDER := 3.05
const TOP := 3.72
## What a face is, in fifths of COLOR.r.
const SIDE := 0.0
const ROOF := 0.2
const UNDER := 0.4
const NOSE := 0.6
const GANGWAY := 0.8

## Half of the outline of the body, from the floor to the middle of the roof.
const OUTLINE: Array[Vector2] = [
	Vector2(HALF_WIDE - 0.05, FLOOR - 0.28),
	Vector2(HALF_WIDE, FLOOR),
	Vector2(HALF_WIDE - 0.03, SHOULDER),
	Vector2(HALF_WIDE - 0.28, SHOULDER + 0.42),
	Vector2(0.70, TOP - 0.04),
	Vector2(0.0, TOP),
]


## One car, `ahead` when a driver sits in it.
static func build(kind: String, ahead: bool, material: Material) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var half: float = LONG[kind] / 2.0 - 0.22
	var front := -half + (1.5 if ahead else 0.0)
	for i in OUTLINE.size() - 1:
		var part := SIDE if i < 2 else ROOF
		_strip(tool, OUTLINE[i], OUTLINE[i + 1], Vector2(front, half), part)
	_end(tool, half, 1.0)
	if ahead:
		_nose(tool, front, -half)
	else:
		_end(tool, -half, -1.0)
	for z: float in [-half * 0.66, half * 0.66]:
		for wheel: float in [-1.15, 1.15]:
			_box(tool, Vector3(0, 0.45, z + wheel), Vector3(1.9, 0.86, 0.86))
		_box(tool, Vector3(0, 0.55, z), Vector3(2.5, 0.42, 3.0))
	_box(tool, Vector3(0, 0.56, 0), Vector3(2.7, 0.66, half * 0.72))
	for z: float in [-half * 0.42, half * 0.42]:
		_box(tool, Vector3(0, TOP + 0.10, z), Vector3(1.7, 0.30, 3.4))
	tool.generate_tangents()
	var mesh := tool.commit()
	mesh.surface_set_material(0, material)
	return mesh


# One face of the body on each side, from one end of the car to the other.
static func _strip(tool: SurfaceTool, a: Vector2, b: Vector2, z: Vector2, part: float) -> void:
	for side: float in [-1.0, 1.0]:
		var out := Vector3(side * (b.y - a.y), a.x - b.x, 0).normalized()
		_quad(
			tool,
			[
				Vector3(side * a.x, a.y, z.x),
				Vector3(side * a.x, a.y, z.y),
				Vector3(side * b.x, b.y, z.y),
				Vector3(side * b.x, b.y, z.x),
			],
			out,
			part
		)


static func _end(tool: SurfaceTool, z: float, way: float) -> void:
	for i in OUTLINE.size() - 1:
		var a := OUTLINE[i]
		var b := OUTLINE[i + 1]
		_quad(
			tool,
			[
				Vector3(-a.x, a.y, z),
				Vector3(a.x, a.y, z),
				Vector3(b.x, b.y, z),
				Vector3(-b.x, b.y, z)
			],
			Vector3(0, 0, way),
			GANGWAY
		)


# The face of the train: it narrows a little and leans back above the lamps.
static func _nose(tool: SurfaceTool, from: float, tip: float) -> void:
	var lean := func(y: float) -> float: return maxf(y - 1.7, 0.0) * 0.62 + maxf(1.1 - y, 0.0) * 0.4
	for i in OUTLINE.size() - 1:
		var a := OUTLINE[i]
		var b := OUTLINE[i + 1]
		var za: float = minf(tip + lean.call(a.y), from)
		var zb: float = minf(tip + lean.call(b.y), from)
		var ta := Vector2(a.x * 0.80, a.y)
		var tb := Vector2(b.x * 0.80, b.y - 0.10 * float(i > 1))
		for side: float in [-1.0, 1.0]:
			var corners := [
				Vector3(side * a.x, a.y, from),
				Vector3(side * ta.x, ta.y, za),
				Vector3(side * tb.x, tb.y, zb),
				Vector3(side * b.x, b.y, from),
			]
			var out: Vector3 = (corners[1] - corners[0]).cross(corners[3] - corners[0])
			if out.x * side < 0.0 or (i > 2 and out.y < 0.0):
				out = -out
			_quad(tool, corners, out.normalized(), NOSE)
		var face := [
			Vector3(-ta.x, ta.y, za),
			Vector3(ta.x, ta.y, za),
			Vector3(tb.x, tb.y, zb),
			Vector3(-tb.x, tb.y, zb)
		]
		var up := Vector3(0, a.y - b.y, zb - za)
		var way := Vector3(1, 0, 0).cross(up)
		_quad(tool, face, (way if way.z < 0.0 else -way).normalized(), NOSE)


static func _box(tool: SurfaceTool, middle: Vector3, size: Vector3) -> void:
	for axis in 3:
		for way: float in [-1.0, 1.0]:
			var out := Vector3.ZERO
			out[axis] = way
			var u := Vector3.ZERO
			var v := Vector3.ZERO
			u[(axis + 1) % 3] = size[(axis + 1) % 3] / 2.0
			v[(axis + 2) % 3] = size[(axis + 2) % 3] / 2.0
			var c := middle + out * size[axis] / 2.0
			_quad(tool, [c - u - v, c + u - v, c + u + v, c - u + v], out, UNDER)


# Any order of the corners round the rim; `out` decides which side is seen.
static func _quad(tool: SurfaceTool, c: Array, out: Vector3, part: float) -> void:
	var turned: bool = (c[1] - c[0]).cross(c[2] - c[0]).dot(out) > 0.0
	for i: int in [0, 2, 1, 0, 3, 2] if turned else [0, 1, 2, 0, 2, 3]:
		var at: Vector3 = c[i]
		tool.set_color(Color(part, 0, 0))
		tool.set_normal(out)
		tool.set_uv(Vector2(at.z, at.y))
		tool.add_vertex(at)
