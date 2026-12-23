# Draws, once, the lit signs of the buses and of the taxis: one row for each
# destination and the last for the taxi. Line numbers are invented, in the shape
# of the real ones but starting with a zero; the places are neighbourhoods and
# avenues around the map.
extends SubViewport

signal drawn(texture: Texture2D)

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

var _canvas := Node2D.new()


func _init() -> void:
	size = Vector2i(int(ROW.x), int(ROW.y) * ROWS.size())
	transparent_bg = false
	disable_3d = true
	render_target_update_mode = SubViewport.UPDATE_ONCE


func _ready() -> void:
	_canvas.draw.connect(_draw_all)
	add_child(_canvas)
	if DisplayServer.get_name() == "headless":
		return
	await RenderingServer.frame_post_draw
	var image := get_texture().get_image()
	if image != null:
		image.convert(Image.FORMAT_R8)
		image.generate_mipmaps()
		drawn.emit(ImageTexture.create_from_image(image))
	queue_free()


func _draw_all() -> void:
	_canvas.draw_rect(Rect2(Vector2.ZERO, size), Color.BLACK)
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
