# Words that follow a circle, like the name of the maker on the side of a tyre. They face
# +X around the axle, and are as flat as print.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
## Size the letters are drawn at before they get the one that was asked for.
const DRAWN := 48
const CURVES := 3.0


## Adds `words` to a mesh as a surface of its own: letters `tall` metres high with their
## middle `radius` from the axle, and the middle word at `angle`, from +Z up as in Shapes.
## `copies` go all the way around.
static func write(
	mesh: ArrayMesh,
	words: String,
	tall: float,
	radius: float,
	face: float,
	angle: float,
	copies: int,
	ink: Material
) -> void:
	var flat := TextMesh.new()
	flat.font = Vao.font()
	flat.text = words
	flat.font_size = DRAWN
	flat.pixel_size = 0.01
	flat.depth = 0.0
	flat.curve_step = CURVES
	if flat.font == null or flat.get_surface_count() == 0:
		return
	var arrays := flat.surface_get_arrays(0)
	var points: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var box := flat.get_aabb()
	var middle := box.get_center()
	var share := tall / box.size.y
	for i in points.size():
		var at := (points[i] - middle) * share
		var way := at.x / radius
		points[i] = Vector3(face, (radius + at.y) * cos(way), -(radius + at.y) * sin(way))
	var around := PackedVector3Array()
	var order := PackedInt32Array()
	var drawn: PackedInt32Array = arrays[Mesh.ARRAY_INDEX]
	for copy in copies:
		# Written at the top, where the angle is a quarter of a turn.
		var turn := Basis(Vector3.RIGHT, PI * 0.5 - angle - TAU * copy / copies)
		for i in drawn:
			order.append(i + around.size())
		around.append_array(Transform3D(turn, Vector3.ZERO) * points)
	var out := []
	out.resize(Mesh.ARRAY_MAX)
	out[Mesh.ARRAY_VERTEX] = around
	out[Mesh.ARRAY_INDEX] = order
	var normals := PackedVector3Array()
	normals.resize(around.size())
	normals.fill(Vector3.RIGHT)
	out[Mesh.ARRAY_NORMAL] = normals
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, out)
	mesh.surface_set_material(mesh.get_surface_count() - 1, ink)
