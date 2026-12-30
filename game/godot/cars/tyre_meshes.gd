# The tyres of the shop, drawn by code for whatever wheel they go on: the tread is what
# tells one from another, and the name of the maker is on the side. They face +X, centred
# on the axle.
extends RefCounted

const Shapes := preload("res://cars/shapes.gd")
const Kept := preload("res://shared/kept.gd")
const Lettering := preload("res://cars/lettering.gd")

const AROUND := 56
## How deep the tread goes and how round its shoulder is, m.
const DEPTH := 0.0085
const SHOULDER := 0.013
## How far the side stands out of the wheel, as the tyre a car comes with.
const WALL := 0.012
const PRINT := 0.0006
## The flat of the side, where the name is, between the hole and the tread.
const FLAT := Vector2(0.30, 0.70)
## Tread of each tyre: how many times it repeats around, and its blocks. Each block is
## [from, to, start, length, slant]: across, with 0 in the middle and 1 at the shoulder;
## around, in shares of the piece that repeats; and how much later it starts at its outer
## edge. With `turned`, the left side goes the other way around, and `shift` is how much
## later it starts.
const TREADS := {
	"retreads":
	{
		"count": 30,
		"blocks":
		[
			[0.04, 0.30, 0.0, 0.66, 0.22],
			[0.36, 0.62, 0.42, 0.66, -0.22],
			[0.69, 1.0, 0.0, 0.60, 0.0]
		],
		"shift": 0.5,
	},
	"rain":
	{
		"count": 34,
		"blocks": [[0.13, 0.50, 0.0, 0.70, 0.75], [0.57, 1.0, 0.86, 0.72, 0.62]],
		"shift": 0.0,
	},
	"sport":
	{
		"count": 40,
		"blocks":
		[[-0.12, 0.12, 0.0, 1.0, 0.0], [0.20, 0.54, 0.0, 0.86, 0.5], [0.62, 1.0, 0.3, 0.84, 0.25]],
		"shift": 0.0,
	},
	"semi-slick":
	{
		"count": 14,
		"blocks": [[-0.26, 0.26, 0.0, 1.0, 0.0], [0.33, 1.0, 0.0, 0.93, 0.5]],
		"shift": 0.5,
	},
	"slick": {"count": 1, "blocks": [], "shift": 0.0},
}
## What is written on the side, in which colour, how high in shares of the flat, and
## whether a line goes around with it.
const NAMES := {
	"retreads": ["SEGUNDA VIDA", Color("7c7b78"), 0.62, false],
	"rain": ["SERRA ACIMA", Color("8fc4f2"), 0.74, false],
	"sport": ["COLA SPORT", Color("eceae4"), 0.80, false],
	"semi-slick": ["COLA", Color("e2341f"), 0.78, true],
	"slick": ["COLA", Color("f7c600"), 0.78, true],
}

static var _made := Kept.new()


## The tyre of a style for a wheel: radius of the tyre, the one of its hole and half the
## width of the rim. Null for a name that is not here, which leaves the original. The first
## surface is the rubber, for the car to dress. With `named` false its side is clean.
static func tyre(style: String, size: Vector3, named := true) -> ArrayMesh:
	if not TREADS.has(style):
		return null
	var key := "%s %s %s" % [style, size, named]
	return _made.take(key, _build.bind(style, size, named))


## The white band over the flat of the side.
static func band(size: Vector3) -> ArrayMesh:
	var key := "band %s" % size
	return _made.take(key, _build_band.bind(size))


static func _build_band(size: Vector3) -> ArrayMesh:
	var paint := Shapes.start()
	var out := size.z + WALL + 0.0015
	var rows := [[lerpf(size.y, size.x, FLAT.y - 0.04), out]]
	rows.append([lerpf(size.y, size.x, FLAT.x), out])
	Shapes.lathe(paint, rows, AROUND, false)
	var mesh := ArrayMesh.new()
	Shapes.add(mesh, paint, Shapes.metal(Color("e2dfd6"), 0.72, 0.0))
	return mesh


static func _build(style: String, size: Vector3, named: bool) -> ArrayMesh:
	var mesh := ArrayMesh.new()
	var blocks: Array = TREADS[style]["blocks"]
	var rubber := Shapes.start()
	_carcass(rubber, size, 0.0 if blocks.is_empty() else DEPTH)
	var black := Shapes.metal(Color("1a1a1b"), 0.92, 0.0)
	Shapes.add(mesh, rubber, black)
	if not blocks.is_empty():
		var arrays := Shapes.arrays_of(mesh, 0)
		mesh.clear_surfaces()
		_carve(arrays, style, size)
		Shapes.put(mesh, arrays, black)
		var deep := Shapes.start()
		var floor_at := size.x - DEPTH + 0.0004
		var half := size.z - 0.004
		Shapes.lathe(deep, [[floor_at, -half], [floor_at, half]], AROUND, false)
		Shapes.add(mesh, deep, Shapes.metal(Color("040404"), 1.0, 0.0))
	if named:
		_name(mesh, style, size)
	return mesh


# All but the blocks of the tread.
static func _carcass(rubber: SurfaceTool, size: Vector3, depth: float) -> void:
	var half := size.z
	var side := [
		[size.x - depth, half - SHOULDER],
		[size.x - maxf(depth, 0.003), half - 0.005],
		[size.x - 0.017, half + 0.004],
		[lerpf(size.y, size.x, FLAT.y), half + WALL],
		[lerpf(size.y, size.x, FLAT.x), half + WALL],
		[size.y + 0.008, half + 0.001],
		[size.y + 0.001, half - 0.012],
	]
	var rows := []
	for row: Array in side:
		rows.push_front([row[0], -row[1]])
	rows.append_array(side)
	Shapes.lathe(rubber, rows, AROUND, false)


# Adds the blocks to the arrays of the carcass: one piece, then its copies around.
static func _carve(arrays: Array, style: String, size: Vector3) -> void:
	var tread: Dictionary = TREADS[style]
	var count: int = tread["count"]
	var points := PackedVector3Array()
	var normals := PackedVector3Array()
	for block: Array in tread["blocks"]:
		if block[0] < 0.0:
			_block(points, normals, block, 1.0, 0.0, count, size)
			continue
		_block(points, normals, block, 1.0, 0.0, count, size)
		_block(points, normals, block, -1.0, tread["shift"], count, size)
	var all: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var ways: PackedVector3Array = arrays[Mesh.ARRAY_NORMAL]
	var order: PackedInt32Array = arrays[Mesh.ARRAY_INDEX]
	for i in count:
		var turn := Transform3D(Basis(Vector3.RIGHT, TAU * i / count), Vector3.ZERO)
		for k in points.size():
			order.append(all.size() + k)
		all.append_array(turn * points)
		ways.append_array(turn * normals)
	arrays.fill(null)
	arrays[Mesh.ARRAY_VERTEX] = all
	arrays[Mesh.ARRAY_NORMAL] = ways
	arrays[Mesh.ARRAY_INDEX] = order


# One block, cut in strips so that it follows the curve of the tyre.
static func _block(
	points: PackedVector3Array,
	normals: PackedVector3Array,
	block: Array,
	side: float,
	shift: float,
	count: int,
	size: Vector3
) -> void:
	var piece := TAU / count
	var strips := maxi(ceili(float(block[3]) * AROUND / count), 1)
	var edge := size.z - 0.004
	var reach := func(across: float) -> float: return size.x - 0.0035 * pow(absf(across), 6.0)
	# Radius, x and angle to a point.
	var put := func(radius: float, x: float, angle: float) -> Vector3:
		return Vector3(x, radius * sin(angle), radius * cos(angle))
	var angle_at := func(outer: bool, step: float) -> float:
		var late: float = block[2] + shift + (block[4] if outer else 0.0)
		return piece * (late + block[3] * step)
	var low := size.x - DEPTH - 0.001
	var is_shoulder: bool = block[1] >= 1.0
	var ends := [[], []]
	for i in strips + 1:
		var step := float(i) / strips
		var a: float = angle_at.call(false, step)
		var b: float = angle_at.call(true, step)
		var row := [
			put.call(low, block[0] * edge * side, a),
			put.call(reach.call(block[0]), block[0] * edge * side, a),
			put.call(reach.call(block[1]), block[1] * edge * side, b),
			put.call(low, block[1] * edge * side, b),
		]
		if is_shoulder:
			row[3] = put.call(size.x - 0.018, (size.z + 0.0052) * side, b)
		ends[mini(i, 1)] = row
		if i == 0:
			_face(points, normals, [row[0], row[1], row[2], row[3]], Vector3(0, -cos(a), sin(a)))
			continue
		var near: Array = ends[0]
		var up := Vector3(0, sin(a), cos(a))
		_face(points, normals, [near[1], near[2], row[2], row[1]], up)
		_face(points, normals, [near[0], near[1], row[1], row[0]], Vector3(-side, 0, 0))
		_face(points, normals, [near[2], near[3], row[3], row[2]], Vector3(side, 0, 0) + up * 0.3)
		ends[0] = row
		if i == strips:
			_face(points, normals, [row[0], row[1], row[2], row[3]], Vector3(0, cos(a), -sin(a)))


# Two triangles in Godot's clockwise order for whoever `out` looks at.
static func _face(
	points: PackedVector3Array, normals: PackedVector3Array, at: Array, out: Vector3
) -> void:
	var normal: Vector3 = (at[2] - at[0]).cross(at[1] - at[3]).normalized()
	var order := [0, 1, 2, 0, 2, 3]
	if normal.dot(out) < 0.0:
		normal = -normal
	if ((at[2] - at[0]) as Vector3).cross(at[1] - at[0]).dot(normal) < 0.0:
		order = [0, 2, 1, 0, 3, 2]
	for i: int in order:
		points.append(at[i])
		normals.append(normal)


static func _name(mesh: ArrayMesh, style: String, size: Vector3) -> void:
	var words: Array = NAMES[style]
	var flat := (size.x - size.y) * (FLAT.y - FLAT.x)
	var middle := lerpf(size.y, size.x, (FLAT.x + FLAT.y) * 0.5)
	var face := size.z + WALL + PRINT
	var ink := Shapes.metal(words[1], 0.8, 0.0)
	Lettering.write(mesh, words[0], flat * words[2] * 0.86, middle, face, PI * 0.5, 2, ink)
	if not words[3]:
		return
	var line := Shapes.start()
	var top := lerpf(size.y, size.x, FLAT.y)
	var rows := [[top, face], [top - 0.0045, face]]
	Shapes.lathe(line, rows, AROUND, false)
	Shapes.add(mesh, line, ink)
