# Leaves for every tree and bush: the pictures that dc-surfaces draws when the
# first city opens, and the flat pieces that show them. leaves.gdshader finds
# the picture in UV; UV2 says how much sky a corner gets and how much it flowers.
extends RefCounted

## One picture each, in the order of dc_surfaces::leaves::Leaf.
enum Cell { SPRIG, FEATHER, FROND, BROAD }

const DrawnSheets := preload("res://world/drawn_sheets.gd")
## Texels a side of each picture: two millimetres on a street tree.
const SIDE := 512

static var _pictures := DrawnSheets.new(
	func(surfaces: RefCounted) -> void: surfaces.call("start_leaves", SIDE)
)


## Starts to draw them on other threads.
static func begin() -> void:
	_pictures.begin()


## Whether `sheets` answers without waiting.
static func is_ready() -> bool:
	return _pictures.is_ready()


## Every picture in one texture. Waits for what is still being drawn.
static func sheets() -> Texture2DArray:
	return _pictures.all()


## One flat piece around `at`, lit as part of the volume it belongs to: `out`
## points away from the middle of the crown.
static func card(
	tool: SurfaceTool,
	at: Vector3,
	turn: Basis,
	size: Vector2,
	shade: float,
	out: Vector3,
	cell := Cell.SPRIG
) -> void:
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		var place := Vector3((corner.x - 0.5) * size.x, (0.5 - corner.y) * size.y, 0)
		corner_at(tool, at + turn * place, corner, Vector2(shade, 0), out, cell)


## A long leaf that leaves `from` along `way` and bends under its own weight.
static func frond(
	tool: SurfaceTool, from: Vector3, way: Vector3, size: Vector2, droop: float, shade: float
) -> void:
	const PIECES := 4
	var side := way.cross(Vector3.UP).normalized() * size.x * 0.5
	var spine: Array[Vector3] = []
	for i in PIECES + 1:
		var t := float(i) / PIECES
		spine.append(
			from + way * size.y * t * (1.0 - 0.18 * droop * t) + Vector3.DOWN * droop * t * t
		)
	for i in PIECES:
		var ends := PackedFloat32Array([float(i) / PIECES, float(i + 1) / PIECES])
		var out: Vector3 = (Vector3.UP + way * (0.2 + 0.6 * ends[1])).normalized()
		for pick: Vector2i in [
			Vector2i(0, 0),
			Vector2i(1, 0),
			Vector2i(1, 1),
			Vector2i(0, 0),
			Vector2i(1, 1),
			Vector2i(0, 1)
		]:
			var place: Vector3 = spine[i + pick.y] + side * (pick.x * 2.0 - 1.0)
			var uv := Vector2(pick.x, 1.0 - ends[pick.y])
			corner_at(tool, place, uv, Vector2(shade, 0), out, Cell.FROND)


## `light` is how much sky it gets and how much it flowers.
static func corner_at(
	tool: SurfaceTool, at: Vector3, uv: Vector2, light: Vector2, out: Vector3, cell: int
) -> void:
	tool.set_normal(out)
	# An empty cell between each two, or the right rim of one would be the next.
	tool.set_uv(Vector2(uv.x + cell * 2, uv.y))
	tool.set_uv2(light)
	tool.add_vertex(at)
