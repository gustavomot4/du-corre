# Draws the shop signs and the wall tags of the city into one texture, once:
# red = letters, green = trim. facade.gdshader picks a cell and its colours for
# each shop. All names are invented.
extends SubViewport

signal drawn(texture: Texture2D)

const Vao := preload("res://shared/ui/vao.gd")
## Cells of 8:1, two columns; the last TAG_ROWS rows hold square tags instead.
const COLUMNS := 2
const ROWS := 46
const TAG_ROWS := 2
const CELL := Vector2(1024, 128)
const NAMES := [
	"PADARIA PÃO DURO",
	"LANCHES DO TICO",
	"FARMÁCIA SANTO REMÉDIO",
	"CHAVEIRO MÃO LEVE",
	"PASTELARIA PASTEL DE VENTO",
	"SEBO NAS CANELAS",
	"RESTAURANTE COMI E SAÍ",
	"ÓTICA OLHO GORDO",
	"AUTOPEÇAS PARAFUSO SOLTO",
	"CABELEIREIRO CORTA ESSA",
	"LOTÉRICA QUASE DEU",
	"MERCADINHO FIADO SÓ AMANHÃ",
	"SAPATARIA PÉ NA JACA",
	"LAVANDERIA ROUPA SUJA",
	"CANTINA MASSA DEMAIS",
	"LIVRARIA CONTO DO VIGÁRIO",
	"CAFÉ COM FOFOCA",
	"DISCOS VIRA O LADO",
	"HOTEL ENTRA E SAI",
	"ESTACIONAMENTO CABE MAIS UM",
	"PAPELARIA PAPEL DE TROUXA",
	"DOCERIA ADEUS DIETA",
	"ACADEMIA SEGUNDA EU COMEÇO",
	"TATUAGEM NOME DA EX",
	"PIZZARIA ACABOU EM PIZZA",
	"RELOJOARIA TÔ ATRASADO",
	"FLORICULTURA FIZ BESTEIRA",
	"GALERIA ATÉ EU FAÇO",
	# Each of these ten has its place: landmarks.rs, station.rs, and three bars.
	"BANCO EU JURO",
	"TICO MIL",
	"RÁDIO E TV GAROA",
	"METRÔ",
	"BANCA NOTÍCIA VELHA",
	"BOTECO SÓ MAIS UMA",
	"KARAOKÊ DESAFINADOS",
	"INFERNINHO DA VOVÓ",
	"POSTO CARAMELO",
	"CONVENIÊNCIA 24 E POUCO",
	# More shops, whose trades are in facade.gdshader.
	"AÇOUGUE BOI NA LINHA",
	"PEIXARIA HISTÓRIA DE PESCADOR",
	"PET SHOP BOM PRA CACHORRO",
	"BORRACHARIA TÔ MURCHO",
	"ELÉTRICA CHOQUE DE REALIDADE",
	"COLCHÕES SÓ MAIS 5 MINUTINHOS",
	"COSTUREIRA SAIA JUSTA",
	"DENTISTA BOCA ABERTA",
	"DEPILAÇÃO AI AI AI",
	"DESPACHANTE JEITINHO",
	"VIDRAÇARIA NÃO FUI EU",
	"CELULAR CAIU NA PRIVADA",
	"BRECHÓ JÁ FOI DE ALGUÉM",
	"LINGERIE LIGA PRA MIM",
	"MÓVEIS PÉ QUEBRADO",
	"ADVOCACIA FOI SEM QUERER",
	"IMOBILIÁRIA CHAVE DE CADEIA",
	"CONTABILIDADE CAIXA DOIS",
	"AUTOESCOLA SAI DA FRENTE",
	"TUDO POR 1,99 QUASE TUDO",
	"LAN HOUSE CAIU A NET",
	"SORVETERIA ENTREI NUMA FRIA",
	"BARBEARIA DE BIGODE EM PÉ",
	"TRAGO A PESSOA AMADA",
	"CHURROS RECHEIO DUPLO",
	"SALGADOS COXA GROSSA",
	"FUNILARIA BATEU GAMOU",
	"TEMPEROS PIMENTA NO DOS OUTROS",
	"PERUCAS PERDI A CABEÇA",
	"COLCHOARIA DORMIU NO PONTO",
	"FERRAGENS ENTROU PELO CANO",
	"ANTIQUÁRIO DA SOGRA",
	# And more bars.
	"BAR O ESCRITÓRIO",
	"BAR REUNIÃO ATÉ TARDE",
	"BAR DO JÁ TÔ INDO",
	"AMANHÃ EU PARO",
	"CHOPERIA COLARINHO BRANCO",
	"CACHAÇARIA ÁGUA BENTA",
	"ESPETINHO MIAU",
	"CERVEJARIA LOIRA GELADA",
	"FORRÓ COXA COM COXA",
	"PAGODE LAIÁ LAIÁ",
	"CLUBE PULA A CERCA",
	"BOATE NÃO LEMBRO",
	"SINUCA TACO TORTO",
	"KARAOKÊ MEU VIZINHO ODEIA",
	"BAR SEM SINAL",
	"ROCK BAR HEIN",
	"PIZZARIA A SAIDEIRA",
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
# strokes are random and spell nothing. None of them may look like a bolt, and no
# two in a row are the same: side by side they would draw a hateful sign.
func _draw_tag(index: int, cell: Rect2) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 900 + index * 17
	var count := rng.randi_range(4, 6)
	var step := (cell.size.x - 40.0) / count
	var shape := index
	for i in count:
		var left := cell.position.x + 22.0 + i * step
		var right := left + step * 0.66
		var top := cell.position.y + rng.randf_range(24, 52)
		var low := cell.end.y - rng.randf_range(24, 58)
		var mid := lerpf(top, low, rng.randf_range(0.35, 0.65))
		var strokes: Array = [
			[Vector2(left, low), Vector2(left, top), Vector2(right, mid), Vector2(right, low)],
			[Vector2(right, top), Vector2(left, top), Vector2(left, low), Vector2(right, low)],
			[Vector2(left, top), Vector2(left, low), Vector2(right, low - 18), Vector2(right, top)],
			[Vector2(left, low), Vector2((left + right) * 0.5, top), Vector2(right, low)],
			[
				Vector2(left, low),
				Vector2(left, top),
				Vector2(right, top),
				Vector2(right, mid),
				Vector2(left, mid)
			],
		]
		shape = (shape + rng.randi_range(1, strokes.size() - 1)) % strokes.size()
		var line: Array = strokes[shape]
		_canvas.draw_polyline(PackedVector2Array(line), Color.RED, 9.0, true)
		if rng.randf() < 0.5:
			_canvas.draw_line(Vector2(left, mid), Vector2(right, mid - 14), Color.RED, 8.0, true)
