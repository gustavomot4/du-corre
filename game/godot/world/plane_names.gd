# The names on the planes, red on black, one under the other in the order of the liveries
# of plane.gdshader. None of these airlines exists.
extends "res://shared/graphics/drawn_sheet.gd"

const NAMES := ["GAROA", "VAIVÉM", "PIPA", "JABUTI AÉREO", "BEM-TE-VI", "SERENO"]
const CELL := Vector2i(1024, 128)


func _init() -> void:
	_set_up(Vector2i(CELL.x, CELL.y * NAMES.size()), Image.FORMAT_R8)


func _paint(_from: int, _to: int) -> void:
	for i in NAMES.size():
		var font := FontVariation.new()
		font.base_font = ThemeDB.fallback_font
		font.variation_embolden = 1.1 if i % 2 == 0 else 0.7
		if i % 3 == 1:
			font.variation_transform = Transform2D(Vector2(1, 0.2), Vector2(0, 1), Vector2.ZERO)
		font.spacing_glyph = 4 * (i % 3)
		var points := 116
		while font.get_string_size(NAMES[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points).x > CELL.x - 24:
			points -= 2
		var pen := Vector2(12, CELL.y * i + CELL.y * 0.5 + font.get_ascent(points) * 0.36)
		_canvas.draw_string(font, pen, NAMES[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points, Color.RED)
