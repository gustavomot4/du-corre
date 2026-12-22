# Draws the shop signs and the wall tags of the city into one texture, once:
# red = letters, green = trim. facade.gdshader picks a cell and its colours for
# each shop. All names are invented.
extends SubViewport

signal drawn(texture: Texture2D)

const Vao := preload("res://shared/ui/vao.gd")
## Cells of 8:1, two columns; the last TAG_ROWS rows hold square tags instead.
const COLUMNS := 2
const ROWS := 20
const TAG_ROWS := 2
const CELL := Vector2(1024, 128)
const NAMES := [
	"PADARIA FLOR DO IPÊ",
	"LANCHES DO TICO",
	"FARMÁCIA BOA HORA",
	"CHAVEIRO 24 HORAS",
	"PASTELARIA DA FEIRA",
	"SEBO TRAÇA FELIZ",
	"BAR DO NONÔ",
	"ÓTICA BEM VISTA",
	"AUTOPEÇAS PISTÃO",
	"CABELEIREIRO NAVALHA",
	"LOTÉRICA DO TREVO",
	"MERCADINHO 3 PRIMOS",
	"SAPATARIA PASSO FIRME",
	"LAVANDERIA ESPUMA",
	"CANTINA DA ZITA",
	"LIVRARIA PÁGINA UM",
	"CAFÉ COADO",
	"DISCOS AGULHA",
	"HOTEL MIRANTE",
	"ESTACIONAMENTO 24H",
	"PAPELARIA LÁPIS & CIA",
	"DOCERIA DA PRAÇA",
	"ACADEMIA FERRO BRUTO",
	"TATUAGEM TRAÇO FINO",
	"PIZZARIA FORNO ACESO",
	"RELOJOARIA PONTEIRO",
	"FLORES DA ALAMEDA",
	"GALERIA DO VÃO",
	# From here on each has its place: landmarks.rs, and the bars of the night.
	"BANCO IPÊ",
	"TICO MIL",
	"RÁDIO E TV GAROA",
	"METRÔ",
	"BANCA DO ZECA",
	"BOTECO 1999",
	"KARAOKÊ NEON",
	"INFERNINHO",
]

var _canvas := Node2D.new()


func _init() -> void:
	size = Vector2i(int(CELL.x) * COLUMNS, int(CELL.y) * ROWS)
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
		image.convert(Image.FORMAT_RG8)
		image.generate_mipmaps()
		drawn.emit(ImageTexture.create_from_image(image))
	queue_free()


func _draw_all() -> void:
	_canvas.draw_rect(Rect2(Vector2.ZERO, size), Color.BLACK)
	for i in NAMES.size():
		_draw_sign(i, Rect2(Vector2(i % COLUMNS, i / COLUMNS) * CELL, CELL))
	var side := CELL.y * TAG_ROWS
	var top := CELL.y * (ROWS - TAG_ROWS)
	for i in int(size.x / side):
		_draw_tag(i, Rect2(Vector2(i * side, top), Vector2(side, side)))


# Four letterings are enough variety: the game's own, a plain bold one, a
# leaning one and a wide thin one.
func _lettering(style: int) -> Font:
	if style == 0:
		return Vao.font()
	var font := FontVariation.new()
	font.base_font = ThemeDB.fallback_font
	match style:
		1:
			font.variation_embolden = 1.1
		2:
			font.variation_embolden = 0.7
			font.variation_transform = Transform2D(Vector2(1, 0.22), Vector2(0, 1), Vector2.ZERO)
		3:
			font.variation_embolden = 0.1
			font.spacing_glyph = 9
	return font


func _draw_sign(index: int, cell: Rect2) -> void:
	var font := _lettering(index % 4)
	var text: String = NAMES[index]
	var points := 92
	while font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, points).x > cell.size.x - 90:
		points -= 2
	var wide := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, points)
	var middle := cell.get_center()
	var tall := font.get_ascent(points) - font.get_descent(points)
	var pen := Vector2(middle.x - wide.x * 0.5, middle.y + tall * 0.42)
	match index % 3:
		0:
			var y := cell.end.y - 13.0
			_canvas.draw_line(Vector2(pen.x, y), Vector2(pen.x + wide.x, y), Color.GREEN, 5)
		1:
			_canvas.draw_rect(cell.grow(-9), Color.GREEN, false, 5)
	_canvas.draw_string(font, pen, text, HORIZONTAL_ALIGNMENT_LEFT, -1, points, Color.RED)


# Straight, tall and narrow, the way São Paulo's walls are written on. The
# strokes are random and spell nothing.
func _draw_tag(index: int, cell: Rect2) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 900 + index * 17
	var count := rng.randi_range(4, 6)
	var step := (cell.size.x - 40.0) / count
	for i in count:
		var left := cell.position.x + 22.0 + i * step
		var right := left + step * 0.66
		var top := cell.position.y + rng.randf_range(24, 52)
		var low := cell.end.y - rng.randf_range(24, 58)
		var mid := lerpf(top, low, rng.randf_range(0.35, 0.65))
		var strokes: Array = [
			[Vector2(left, low), Vector2(left, top), Vector2(right, mid), Vector2(right, low)],
			[Vector2(right, top), Vector2(left, mid), Vector2(right, mid), Vector2(left, low)],
			[Vector2(left, top), Vector2(left, low), Vector2(right, low - 18), Vector2(right, top)],
			[Vector2(left, low), Vector2((left + right) * 0.5, top), Vector2(right, low)],
			[Vector2(left, top), Vector2(right, top), Vector2(left, low), Vector2(right, low)],
		]
		var line: Array = strokes[rng.randi() % strokes.size()]
		_canvas.draw_polyline(PackedVector2Array(line), Color.RED, 9.0, true)
		if rng.randf() < 0.5:
			_canvas.draw_line(Vector2(left, mid), Vector2(right, mid - 14), Color.RED, 8.0, true)
