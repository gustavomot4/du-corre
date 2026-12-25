# Meshes for street_lines.gdshader, in world metres (x, z): every piece of a line
# is one quad that carries where it goes, its width and its class.
extends RefCounted

## The alpha of the colour holds the width; wider than this does not fit, m.
const WIDEST_M := 51.0
## Bends smaller than this are not drawn. Two strokes meet at each bend and their
## soft edges add up there, which over a dense line shows as beads, m.
const FLAT_M := 0.25

var _corners := PackedVector2Array()
var _ways := PackedVector2Array()
var _colors := PackedColorArray()
var _order := PackedInt32Array()


func add(points: PackedVector2Array, width_m: float, main := true) -> void:
	var class_tone := 1.0 if main else 0.5
	var wide := minf(width_m / WIDEST_M, 1.0)
	var line := _straighten(points)
	for i in line.size() - 1:
		var way := line[i + 1] - line[i]
		if way.length_squared() < 0.01:
			continue
		var first := _corners.size()
		for corner in 4:
			var at_end := corner == 1 or corner == 2
			_corners.append(line[i + 1] if at_end else line[i])
			_ways.append(way)
			_colors.append(Color(class_tone, float(corner > 1), float(at_end), wide))
		for corner: int in [0, 1, 2, 0, 2, 3]:
			_order.append(first + corner)


static func _straighten(points: PackedVector2Array) -> PackedVector2Array:
	if points.size() < 3:
		return points
	var line := PackedVector2Array([points[0]])
	var last := 0
	for i in range(1, points.size() - 1):
		for k in range(last + 1, i + 1):
			var on := Geometry2D.get_closest_point_to_segment(
				points[k], points[last], points[i + 1]
			)
			if on.distance_squared_to(points[k]) > FLAT_M * FLAT_M:
				line.append(points[i])
				last = i
				break
	line.append(points[-1])
	return line


## Streets as street_mesh.gd takes them, the main ones on top.
func add_streets(streets: Array) -> void:
	for main: bool in [false, true]:
		for street: Dictionary in streets:
			if bool(street.get("main", false)) != main:
				continue
			var line: PackedVector2Array = street["points"]
			if bool(street.get("closed", false)):
				line = line.duplicate()
				line.append(line[0])
			add(line, street["width"], main)


## The rim of a soup of triangles: the sides only one of them has. Drawn as a
## thin line in the colour of the inside, it takes the steps off the edge.
func add_rim(corners: PackedVector2Array) -> void:
	var sides := {}
	for i in corners.size():
		var a := corners[i]
		var b := corners[i + 1 if i % 3 < 2 else i - 2]
		var side := [a, b] if a < b else [b, a]
		sides[side] = int(sides.get(side, 0)) + 1
	for side: Array in sides:
		if sides[side] == 1:
			add(PackedVector2Array(side), 0.0)


## Null when nothing was added: a mesh cannot be empty.
func build() -> ArrayMesh:
	if _corners.is_empty():
		return null
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = _corners
	arrays[Mesh.ARRAY_TEX_UV] = _ways
	arrays[Mesh.ARRAY_COLOR] = _colors
	arrays[Mesh.ARRAY_INDEX] = _order
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh
