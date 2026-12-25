# The relief of walls and roads, drawn by dc-surfaces when the first city opens and
# kept for the next ones: one layer for each number in grain.gdshaderinc.
extends RefCounted

## Texels a side of each layer: two millimetres on most walls.
const SIDE := 1024

static var _sheets: Texture2DArray
static var _drawing: DcSurfaces


## Starts to draw them on other threads.
static func begin() -> void:
	if _sheets == null and _drawing == null:
		_drawing = DcSurfaces.new()
		_drawing.start(SIDE)


## Every layer in one texture. Waits for what is still being drawn.
static func sheets() -> Texture2DArray:
	begin()
	if _drawing != null:
		var made := Texture2DArray.new()
		if made.create_from_images(_drawing.take()) == OK:
			_sheets = made
		_drawing = null
	return _sheets
