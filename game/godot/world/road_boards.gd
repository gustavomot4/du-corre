# Draws the places written on the green boards and on the brown posts into one
# texture, once: white letters on black. `tools/osm-import/src/boards.rs` reads this
# very list, so the order is the number of each one: new ones go at the end.
extends SubViewport

signal drawn(texture: Texture2D)

## Cells of 8:1, as in trim.gdshader.
const COLUMNS := 4
const ROWS := 48
const CELL := Vector2(512, 64)
const LABELS: Array[String] = [
	"Interlagos",
	"Santo Amaro",
	"Morumbi",
	"Brooklin",
	"Itaim Bibi",
	"Vila Olímpia",
	"Pinheiros",
	"Jardins",
	"Centro",
	"Butantã",
	"Lapa",
	"Ibirapuera",
	"Congonhas",
	"Jabaquara",
	"Diadema",
	"Campo Limpo",
	"Osasco",
	"Jaguaré",
	"Consolação",
	"Perdizes",
	"Pacaembu",
	"Vila Mariana",
	"Vila Madalena",
	"Alto de Pinheiros",
	"Indianópolis",
	"Moema",
	"Real Parque",
	"Cidade Jardim",
	"Cid. Universitária",
	"Lgo. de Pinheiros",
	"Marg. Pinheiros",
	"Marg. Tietê",
	"Av. Faria Lima",
	"Av. Rebouças",
	"Av. Brasil",
	"Av. Nove de Julho",
	"Av. J. Kubitschek",
	"Av. Bandeirantes",
	"Av. R. Marinho",
	"Av. Wash. Luís",
	"Av. L. C. Berrini",
	"Av. João Dias",
	"Av. Santo Amaro",
	"Av. Ibirapuera",
	"Av. Itapaiuna",
	"Av. G. Gronchi",
	"Pte. João Dias",
	"Pte. Morumbi",
	"Pte. E. Matoso",
	"Pte. C. Jardim",
	"Pte. C. Universitária",
	"Pte. Laguna",
	"R. Tavares",
	"R. Bittencourt",
	"C. Branco",
	"Anhanguera",
	"Bandeirantes",
	"Imigrantes",
	"Anchieta",
	"Dutra",
	"Ayrton Senna",
	"CEAGESP",
	"Jóquei Clube",
	"Pq. Burle Marx",
	"Autódromo",
	"Retorno",
	"Pça. Panamericana",
	"Granja Julieta",
	"Rua Augusta",
	"Instituto Butantã",
	"Cerqueira César",
	"Bela Vista",
	"Paraíso",
	"Aclimação",
	"Cambuci",
	"Ipiranga",
	"Aeroporto",
	"Itaim",
	"Paulista",
	"Zona Leste",
	"Pq. Ibirapuera",
	"Av. 23 de Maio",
	"Av. Rubem Berta",
	"Av. P. Á. Cabral",
	"Av. Paulista",
	"R. Sena Madureira",
	"R. Tutóia",
	"Túnel A. Senna",
	"Mooca",
	"Brás",
	"Pari",
	"Penha",
	"Tatuapé",
	"Belém",
	"Belenzinho",
	"Água Rasa",
	"Vila Prudente",
	"Vila Formosa",
	"Vila Carrão",
	"Vila Matilde",
	"Vila Maria",
	"Itaquera",
	"Canindé",
	"Santana",
	"Luz",
	"Bom Retiro",
	"Glicério",
	"Liberdade",
	"Zona Norte",
	"Zona Sul",
	"Zona Oeste",
	"Pq. Dom Pedro II",
	"Lgo. da Concórdia",
	"Mercado Municipal",
	"Radial Leste",
	"Av. do Estado",
	"Av. Salim F. Maluf",
	"Av. Celso Garcia",
	"Av. Aricanduva",
	"Av. Pres. Wilson",
	"Fernão Dias",
	"Viaduto Bresser",
	"R. da Mooca",
	"R. dos Trilhos",
	"MASP",
	"Parque Trianon",
	"Casa das Rosas",
	"Conj. Nacional",
	"Igreja São Luís",
	"Japan House",
	"Sesc Paulista",
	"Pça. do Ciclista",
	"Pq. Mário Covas",
	"Theatro Municipal",
	"Catedral da Sé",
	"Pátio do Colégio",
	"Edifício Copan",
	"Edifício Itália",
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
		image.convert(Image.FORMAT_R8)
		image.generate_mipmaps()
		drawn.emit(ImageTexture.create_from_image(image))
	queue_free()


func _draw_all() -> void:
	_canvas.draw_rect(Rect2(Vector2.ZERO, size), Color.BLACK)
	var font := FontVariation.new()
	font.base_font = ThemeDB.fallback_font
	font.variation_embolden = 0.55
	for i in LABELS.size():
		var cell := Rect2(Vector2(i % COLUMNS, i / COLUMNS) * CELL, CELL)
		var points := 50
		while (
			font.get_string_size(LABELS[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points).x > CELL.x - 16.0
		):
			points -= 2
		var pen := cell.position + Vector2(8.0, CELL.y * 0.5 + font.get_ascent(points) * 0.36)
		_canvas.draw_string(
			font, pen, LABELS[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points, Color.WHITE
		)
