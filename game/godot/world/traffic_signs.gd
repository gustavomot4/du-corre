# Draws, once, the lit signs of the buses and of the taxis: one row for each
# destination and the last for the taxi. Line numbers are invented, in the shape
# of the real ones but starting with a zero; the places are neighbourhoods and
# avenues around the map.
extends "res://shared/graphics/drawn_sheet.gd"

const ROW := Vector2(512, 64)
const ROWS := [
	"0913-10  PARAÍSO",
	"0247-10  LAPA",
	"0318-21  PINHEIROS",
	"0476-10  CONSOLAÇÃO",
	"0529-10  ACLIMAÇÃO",
	"0688-41  SANTO AMARO",
	"RECOLHE",
	"TÁXI",
]


func _init() -> void:
	_set_up(Vector2i(int(ROW.x), int(ROW.y) * ROWS.size()), Image.FORMAT_R8)


func _paint(_from: int, _to: int) -> void:
	var font := FontVariation.new()
	font.base_font = ThemeDB.fallback_font
	font.variation_embolden = 0.9
	for i in ROWS.size():
		var points := 50
		var wide := font.get_string_size(ROWS[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points).x
		while wide > ROW.x - 24:
			points -= 2
			wide = font.get_string_size(ROWS[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points).x
		var pen := Vector2((ROW.x - wide) * 0.5, ROW.y * (i + 0.5) + points * 0.36)
		_canvas.draw_string(font, pen, ROWS[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points)
