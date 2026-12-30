# The relief of walls and roads, drawn by dc-surfaces when the first city opens and
# kept for the next ones: one layer for each number in grain.gdshaderinc.
extends RefCounted

const DrawnSheets := preload("res://world/drawn_sheets.gd")
## Texels a side of each layer: two millimetres on most walls.
const SIDE := 1024

static var _pictures := DrawnSheets.new(
	func(surfaces: RefCounted) -> void: surfaces.call("start", SIDE)
)


## Starts to draw them on other threads.
static func begin() -> void:
	_pictures.begin()


## Whether `sheets` answers without waiting.
static func is_ready() -> bool:
	return _pictures.is_ready()


## Every layer in one texture. Waits for what is still being drawn.
static func sheets() -> Texture2DArray:
	return _pictures.all()
