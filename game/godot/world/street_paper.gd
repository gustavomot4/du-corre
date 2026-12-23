# Draws, once, the papers of the street: posters, magazine covers, front pages,
# stickers, the words of the newsstands and the lines of the bus stops. The
# places of the pieces are those of street_paper.gdshaderinc. All of it is made
# up: no real person, party, brand or phone number.
extends SubViewport

signal drawn(texture: Texture2D)

const TrafficSigns := preload("res://world/traffic_signs.gd")

const SHEET := Vector2i(1024, 2048)
const POSTER := Vector2(256, 384)
const COVER := Vector2(64, 96)
const STICKER := Vector2(128, 64)
const STRIP := Vector2(512, 64)
const BOARD := Vector2(144, 192)
const COVERS_Y := 1536.0
const STICKERS_Y := 1728.0
const STRIPS_Y := 1856.0

const PAPER := Color("e9e3d2")
const INK := Color("1b1a1d")
const RED := Color("c4231c")
const BLUE := Color("1c3f94")
const YELLOW := Color("f2b90f")
const GREEN := Color("1d7a45")
const PINK := Color("d8327c")
const ORANGE := Color("e2641b")
const PURPLE := Color("4d2a82")
const WHITE := Color("f5f2ea")

## Ground, letters, second colour, what is drawn, the big words and the small ones.
const POSTERS := [
	[YELLOW, INK, RED, "speaker", "BAILE DO|FIM DO MÊS", "ENTRADA PARCELADA"],
	[RED, WHITE, YELLOW, "accordion", "FORRÓ DO|JOELHO RUIM", "SÓ MÚSICA LENTA"],
	[GREEN, WHITE, YELLOW, "drum", "PAGODE|DA SOGRA", "ELA VAI"],
	[BLUE, YELLOW, RED, "tent", "CIRCO|MEIA LONA", "HOJE TEM. SE NÃO CHOVER"],
	[PURPLE, WHITE, YELLOW, "eye", "TRAGO SEU EX|EM 3 DIAS", "SEM DEVOLUÇÃO"],
	[PAPER, INK, ORANGE, "dog", "CACHORRO|PERDIDO", "ELE SABE VOLTAR. NÃO QUER"],
	[ORANGE, INK, WHITE, "mask", "LUTA LIVRE", "O COBRADOR CONTRA|O MASCARADO DO 3º ANDAR"],
	[INK, WHITE, PINK, "speaker", "BAILE FUNK|DA LAJE", "ATÉ A LAJE PEDIR ARREGO"],
	[WHITE, RED, BLUE, "car", "USADOS|DO NELSÃO", "ÚNICO DONO POR VEZ"],
	[BLUE, WHITE, YELLOW, "wheel", "AUTOESCOLA|DEUS ME LIVRE", "PASSOU, SUMIU"],
	[YELLOW, BLUE, INK, "truck", "FRETE DO|TONHÃO", "LEVO ATÉ DESAFORO"],
	[INK, YELLOW, RED, "microphone", "BATALHA|DE RIMA", "RIMOU, PASSOU"],
	[PINK, WHITE, YELLOW, "record", "FLASHBACK", "QUE NINGUÉM PEDIU"],
	[YELLOW, RED, INK, "ring", "COMPRO OURO", "VENDO SONHO"],
	[RED, WHITE, PINK, "gear", "MOTEL|2ª MARCHA", "ENGATA DEVAGAR"],
	[PAPER, BLUE, RED, "book", "CURSO DE|INGLÊS", "THE BOOK IS ON THE MESA"],
]
const PAGES := ["O BOATO", "ENGARRAFAMENTO", "A FOFOCA", "JÁ ERA"]
const STICKERS := [
	[YELLOW, INK, "VENDE-SE|ESTE POSTE"],
	[WHITE, RED, "COLE AQUI"],
	[RED, WHITE, "NÃO COLE|AQUI"],
	[WHITE, INK, "CARRETO|LIGUE 0-NÃO-ATENDO"],
	[INK, YELLOW, "CAFÉ|É JANTA"],
	[BLUE, WHITE, "PROCURA-SE|VAGA"],
	[ORANGE, WHITE, "CORRE"],
	[WHITE, BLUE, "AULA DE VIOLÃO|3 ACORDES"],
	[GREEN, WHITE, "TÁ RUIM|MAS TÁ BÃO"],
	[WHITE, PURPLE, "ESTE ADESIVO|TAMPA OUTRO"],
	[YELLOW, RED, "DESENTUPO TUDO|MENOS O TRÂNSITO"],
	[INK, WHITE, "GAROA"],
	[PINK, WHITE, "record"],
	[GREEN, YELLOW, "eye"],
	[YELLOW, INK, "mask"],
	[WHITE, INK, "gear"],
]
## The last four are only a drawing, on a round piece.
const DRAWN_STICKERS := 4
const ON_COVERS := [
	"car",
	"gear",
	"record",
	"mask",
	"eye",
	"wheel",
	"ring",
	"dog",
	"speaker",
	"book",
	"truck",
	"drum"
]
const COVER_COLORS := [RED, BLUE, YELLOW, GREEN, PINK, ORANGE, PURPLE, WHITE, INK]
const COVERS := 28

var _canvas := Node2D.new()
var _bold := FontVariation.new()


func _init() -> void:
	size = SHEET
	# What no piece covers stays clear: the shaders cut there.
	transparent_bg = true
	disable_3d = true
	render_target_update_mode = SubViewport.UPDATE_ONCE
	_bold.base_font = ThemeDB.fallback_font
	_bold.variation_embolden = 1.0


func _ready() -> void:
	_canvas.draw.connect(_draw_all)
	add_child(_canvas)
	if DisplayServer.get_name() == "headless":
		return
	await RenderingServer.frame_post_draw
	var image := get_texture().get_image()
	if image != null:
		image.convert(Image.FORMAT_RGBA8)
		image.generate_mipmaps()
		drawn.emit(ImageTexture.create_from_image(image))
	queue_free()


func _draw_all() -> void:
	for i in POSTERS.size():
		_draw_poster(POSTERS[i], Rect2(Vector2(i % 4, i / 4) * POSTER, POSTER))
	for i in COVERS + PAGES.size():
		var cell := Rect2(Vector2(0, COVERS_Y) + Vector2(i % 16, i / 16) * COVER, COVER)
		if i < COVERS:
			_draw_cover(i, cell)
		else:
			_draw_page(i - COVERS, cell)
	for i in STICKERS.size():
		var corner := Vector2(0, STICKERS_Y) + Vector2(i % 8, i / 8) * STICKER
		_draw_sticker(i, Rect2(corner, STICKER))
	_draw_strip(0, "REVISTAS  JORNAIS  BALAS", YELLOW, RED)
	_draw_strip(1, "PONTO DE ÔNIBUS", Color("16357a"), WHITE)
	for i in 3:
		_draw_board(i, Rect2(Vector2(STRIP.x + i * BOARD.x, STRIPS_Y), BOARD))


func _draw_poster(poster: Array, cell: Rect2) -> void:
	var ground: Color = poster[0]
	var letters: Color = poster[1]
	var second: Color = poster[2]
	_canvas.draw_rect(cell, ground)
	# Cheap printing: one band of the second colour and a frame.
	var band := Rect2(cell.position + Vector2(0, 136), Vector2(cell.size.x, 164))
	_canvas.draw_rect(band, second)
	_canvas.draw_rect(cell.grow(-6), letters, false, 3.0)
	var ink := ground if ground.get_luminance() < 0.5 or second.get_luminance() > 0.5 else letters
	if absf(ink.get_luminance() - second.get_luminance()) < 0.12:
		ink = letters
	_shape(poster[3], band.get_center(), 68.0, ink, second)
	var top := Rect2(cell.position + Vector2(14, 14), Vector2(cell.size.x - 28, 114))
	_lines(poster[4], top, letters, 62)
	var foot := Rect2(cell.position + Vector2(16, 308), Vector2(cell.size.x - 32, 60))
	_lines(poster[5], foot, letters, 30)


func _draw_cover(index: int, cell: Rect2) -> void:
	var count := COVER_COLORS.size()
	var ground: Color = COVER_COLORS[index % count]
	var second: Color = COVER_COLORS[(index * 4 + 3 + index / count) % count]
	if second == ground:
		second = PAPER
	_canvas.draw_rect(cell, ground)
	# The name of the magazine, as far as anyone reads it from the sidewalk.
	var light := ground.get_luminance() < 0.5
	var letters := WHITE if light else INK
	var x := cell.position.x + 5.0
	for k in 3 + index % 4:
		var wide := (cell.size.x - 10.0) / (3 + index % 4) - 2.0
		_canvas.draw_rect(Rect2(x, cell.position.y + 5, wide, 13), letters)
		x += wide + 2.0
	var middle := cell.position + Vector2(cell.size.x * 0.5, 54)
	_canvas.draw_circle(middle, 27.0, second, true, -1.0, true)
	_shape(ON_COVERS[(index * 5) % ON_COVERS.size()], middle, 19.0, ground, second)
	_canvas.draw_rect(Rect2(cell.position + Vector2(5, 86), Vector2(30, 4)), letters)


func _draw_page(index: int, cell: Rect2) -> void:
	_canvas.draw_rect(cell, PAPER)
	var top := Rect2(cell.position + Vector2(3, 3), Vector2(cell.size.x - 6, 17))
	_canvas.draw_rect(top, [RED, BLUE, PINK, INK][index])
	_lines(PAGES[index], top.grow(-2), WHITE, 15)
	var photo := Rect2(cell.position + Vector2(4, 34), Vector2(34, 26))
	_canvas.draw_rect(Rect2(cell.position + Vector2(4, 23), Vector2(56, 7)), INK)
	_canvas.draw_rect(photo, Color("8b8a86"))
	_shape(ON_COVERS[index * 3], photo.get_center(), 10.0, INK, PAPER)
	for k in 11:
		var y := cell.position.y + 35.0 + k * 5.0
		var left := 42.0 if y < photo.end.y + 2.0 else 4.0
		_canvas.draw_rect(Rect2(cell.position.x + left, y, 60.0 - left, 2), Color("6c6a66"))


func _draw_sticker(index: int, cell: Rect2) -> void:
	var sticker: Array = STICKERS[index]
	var piece := cell.grow(-2)
	if index >= STICKERS.size() - DRAWN_STICKERS:
		_canvas.draw_circle(cell.get_center(), 30.0, sticker[1], true, -1.0, true)
		_canvas.draw_circle(cell.get_center(), 27.0, sticker[0], true, -1.0, true)
		_shape(sticker[2], cell.get_center(), 18.0, sticker[1], sticker[0])
		return
	_canvas.draw_rect(piece, sticker[0])
	_canvas.draw_rect(piece.grow(-3), sticker[1], false, 2.0)
	_lines(sticker[2], piece.grow(-8), sticker[1], 30)


func _draw_strip(index: int, text: String, ground: Color, letters: Color) -> void:
	var cell := Rect2(Vector2(0, STRIPS_Y + index * STRIP.y), STRIP)
	_canvas.draw_rect(cell, ground)
	_lines(text, cell.grow_individual(-14, -6, -14, -6), letters, 48)


## Three of the lines of traffic_signs.gd, as on the buses.
func _draw_board(index: int, cell: Rect2) -> void:
	_canvas.draw_rect(cell, WHITE)
	var top := Rect2(cell.position, Vector2(cell.size.x, 30))
	_canvas.draw_rect(top, Color("16357a"))
	_lines("LINHAS", top.grow(-5), WHITE, 22)
	for k in 3:
		var line: String = TrafficSigns.ROWS[(index * 2 + k) % 6]
		var words := line.split("  ")
		var y := cell.position.y + 36.0 + k * 36.0
		var tag := Rect2(cell.position.x + 6, y, 62, 18)
		_canvas.draw_rect(tag, [RED, GREEN, ORANGE][k])
		_lines(words[0], tag.grow(-2), WHITE, 15)
		_lines(words[1], Rect2(cell.position.x + 6, y + 19, 132, 14), INK, 13)
	var note: String = ["JÁ PASSOU", "5 MIN, DESDE ONTEM", "LOTADO, MAS CABE"][index]
	var foot := Rect2(cell.position + Vector2(0, 148), Vector2(cell.size.x, 44))
	_canvas.draw_rect(foot, Color("d9d4c6"))
	_lines("PRÓXIMO:|" + note, foot.grow(-6), INK, 16)


## Lines split by "|", as big as they fit in `box` and never above `most`.
func _lines(text: String, box: Rect2, color: Color, most: int) -> void:
	var rows := text.split("|")
	var points := mini(most, int(box.size.y / rows.size() / 0.92))
	for row in rows:
		var wide := _bold.get_string_size(row, HORIZONTAL_ALIGNMENT_LEFT, -1, points).x
		if wide > box.size.x:
			points = maxi(6, int(points * box.size.x / wide))
	var step := points * 1.0
	var first := box.get_center().y - step * rows.size() * 0.5
	for i in rows.size():
		var wide := _bold.get_string_size(rows[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points).x
		var pen := Vector2(box.get_center().x - wide * 0.5, first + step * i + points * 0.86)
		_canvas.draw_string(_bold, pen, rows[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points, color)


# One big thing in two colours, `r` from its middle to its edge.
func _shape(what: String, at: Vector2, r: float, ink: Color, ground: Color) -> void:
	match what:
		"speaker":
			_box(at, Vector2(0.72, 1.0) * r, ink)
			_disc(at + Vector2(0, 0.34) * r, r * 0.5, ground)
			_disc(at + Vector2(0, 0.34) * r, r * 0.2, ink)
			_disc(at + Vector2(0, -0.55) * r, r * 0.24, ground)
		"accordion":
			for k in 5:
				_box(at + Vector2(-0.44 + k * 0.22, 0) * r, Vector2(0.08, 0.6) * r, ink)
			for side: float in [-1.0, 1.0]:
				_box(at + Vector2(side * 0.8, 0) * r, Vector2(0.2, 0.75) * r, ink)
				for k in 4:
					_disc(at + Vector2(side * 0.8, -0.48 + k * 0.32) * r, r * 0.07, ground)
		"drum":
			_disc(at, r * 0.95, ink)
			_disc(at, r * 0.72, ground)
			for k in 6:
				_disc(at + Vector2.from_angle(k * TAU / 6.0) * r * 0.84, r * 0.09, ground)
		"tent":
			_plate(at, r, [-1, 0.2, 0, -0.95, 1, 0.2, 0.8, 0.9, -0.8, 0.9], ink)
			_plate(at, r, [-0.36, 0.2, 0, -0.9, -0.1, 0.2, -0.1, 0.9, -0.4, 0.9], ground)
			_plate(at, r, [0.36, 0.2, 0, -0.9, 0.1, 0.2, 0.1, 0.9, 0.4, 0.9], ground)
		"eye":
			_plate(
				at,
				r,
				[-1, 0, -0.5, -0.45, 0, -0.6, 0.5, -0.45, 1, 0, 0.5, 0.45, 0, 0.6, -0.5, 0.45],
				ink
			)
			_disc(at, r * 0.42, ground)
			_disc(at, r * 0.2, ink)
		"dog":
			_plate(at, r, [-0.75, -0.8, -0.35, -0.55, -0.45, 0.1, -0.85, 0.0], ink)
			_plate(at, r, [0.75, -0.8, 0.35, -0.55, 0.45, 0.1, 0.85, 0.0], ink)
			_disc(at + Vector2(0, -0.1) * r, r * 0.55, ink)
			_disc(at + Vector2(0, 0.4) * r, r * 0.4, ink)
			for side: float in [-1.0, 1.0]:
				_disc(at + Vector2(side * 0.22, -0.2) * r, r * 0.09, ground)
			_disc(at + Vector2(0, 0.25) * r, r * 0.13, ground)
		"mask":
			_plate(at, r, [-0.7, -0.6, 0, -0.95, 0.7, -0.6, 0.6, 0.45, 0, 0.95, -0.6, 0.45], ink)
			for side: float in [-1.0, 1.0]:
				_plate(at, r, [side * 0.12, -0.12, side * 0.55, -0.42, side * 0.42, 0.05], ground)
			_box(at + Vector2(0, 0.45) * r, Vector2(0.26, 0.09) * r, ground)
		"car":
			_plate(at, r, [-0.6, -0.1, -0.35, -0.5, 0.35, -0.5, 0.62, -0.1], ink)
			_box(at + Vector2(0, 0.12) * r, Vector2(1.0, 0.24) * r, ink)
			_plate(at, r, [-0.4, -0.12, -0.25, -0.38, 0.25, -0.38, 0.42, -0.12], ground)
			for side: float in [-1.0, 1.0]:
				_disc(at + Vector2(side * 0.55, 0.36) * r, r * 0.23, ink)
				_disc(at + Vector2(side * 0.55, 0.36) * r, r * 0.1, ground)
		"truck":
			_box(at + Vector2(-0.3, -0.15) * r, Vector2(0.68, 0.45) * r, ink)
			_plate(at, r, [0.45, -0.3, 0.75, -0.3, 1.0, 0.0, 1.0, 0.3, 0.45, 0.3], ink)
			for x: float in [-0.65, -0.1, 0.7]:
				_disc(at + Vector2(x, 0.38) * r, r * 0.19, ink)
				_disc(at + Vector2(x, 0.38) * r, r * 0.08, ground)
		"wheel":
			_disc(at, r * 0.95, ink)
			_disc(at, r * 0.74, ground)
			_box(at, Vector2(0.78, 0.11) * r, ink)
			_box(at + Vector2(0, 0.4) * r, Vector2(0.11, 0.4) * r, ink)
			_disc(at, r * 0.26, ink)
		"microphone":
			_disc(at + Vector2(0.25, -0.5) * r, r * 0.42, ink)
			_plate(at, r, [-0.02, -0.28, 0.42, -0.1, -0.42, 0.95, -0.7, 0.8], ink)
			_plate(at, r, [-0.1, -0.2, 0.4, 0.0, 0.34, 0.1, -0.15, -0.1], ground)
		"record":
			_disc(at, r * 0.95, ink)
			_canvas.draw_arc(at, r * 0.72, 0, TAU, 32, ground, maxf(r * 0.03, 1.0), true)
			_disc(at, r * 0.36, ground)
			_disc(at, r * 0.08, ink)
		"ring":
			_disc(at + Vector2(0, 0.25) * r, r * 0.65, ink)
			_disc(at + Vector2(0, 0.25) * r, r * 0.46, ground)
			_plate(at, r, [-0.35, -0.75, 0.35, -0.75, 0.5, -0.55, 0, -0.1, -0.5, -0.55], ink)
		"gear":
			for k in 8:
				var way := Vector2.from_angle(k * TAU / 8.0)
				var side := way.orthogonal() * 0.15
				var tooth: Array = [
					way * 0.5 + side, way * 0.98 + side, way * 0.98 - side, way * 0.5 - side
				]
				var flat: Array = []
				for corner: Vector2 in tooth:
					flat.append_array([corner.x, corner.y])
				_plate(at, r, flat, ink)
			_disc(at, r * 0.72, ink)
			_disc(at, r * 0.3, ground)
		"book":
			_plate(at, r, [-0.95, -0.5, -0.05, -0.35, -0.05, 0.6, -0.95, 0.42], ink)
			_plate(at, r, [0.95, -0.5, 0.05, -0.35, 0.05, 0.6, 0.95, 0.42], ink)
			for k in 3:
				for side: float in [-1.0, 1.0]:
					_box(
						at + Vector2(side * 0.5, -0.18 + k * 0.2) * r,
						Vector2(0.3, 0.035) * r,
						ground
					)


func _disc(at: Vector2, r: float, color: Color) -> void:
	_canvas.draw_circle(at, r, color, true, -1.0, true)


func _box(at: Vector2, half_size: Vector2, color: Color) -> void:
	_canvas.draw_rect(Rect2(at - half_size, half_size * 2.0), color)


# Corners as x, y, x, y in units of `r`, around `at`.
func _plate(at: Vector2, r: float, corners: Array, color: Color) -> void:
	var points := PackedVector2Array()
	for i in range(0, corners.size(), 2):
		points.append(at + Vector2(corners[i], corners[i + 1]) * r)
	_canvas.draw_colored_polygon(points, color)
