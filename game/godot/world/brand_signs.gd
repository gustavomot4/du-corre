# Draws the adverts of the city's brands into one texture, once: symbol, name and
# slogan. The words and colours come from game/data/shops.toml, the symbols from
# brands/<id>.svg, and brands.gdshaderinc cuts a cell for each front or panel.
extends SubViewport

signal drawn(texture: Texture2D)

const Vao := preload("res://shared/ui/vao.gd")
## Cells of 4:1, as in brands.gdshaderinc.
const COLUMNS := 2
const ROWS := 10
const CELL := Vector2(1024, 256)
## Width and lean of the letters, so that no two neighbours look like the same
## company. Brands that are not here use the game's own lettering.
const LETTERS := {
	"big-benga": [0.8, 0.0, 6],
	"dona-penosa": [1.0, 0.24, 0],
	"trinta-centimetros": [1.2, 0.0, 4],
	"lambe-duas": [1.3, 0.12, 2],
	"cafe-na-cama": [0.5, 0.2, 0],
	"leva-e-chora": [1.2, 0.0, 0],
	"toma-que-passa": [1.2, 0.0, 2],
	"eu-juro": [0.7, 0.0, 10],
	"ta-mudo": [1.2, 0.0, 26],
	"casa-do-carne": [1.1, 0.16, 0],
	"tira-facil": [0.3, 0.0, 16],
	"rapidinha": [0.8, 0.28, 2],
	"desce-quadrada": [1.4, 0.0, 6],
}

var _brands: Array[Dictionary]
var _canvas := Node2D.new()


func _init() -> void:
	size = Vector2i(int(CELL.x) * COLUMNS, int(CELL.y) * ROWS)
	transparent_bg = false
	disable_3d = true
	render_target_update_mode = SubViewport.UPDATE_ONCE


func _ready() -> void:
	_brands = brands()
	_canvas.draw.connect(_draw_all)
	add_child(_canvas)
	if DisplayServer.get_name() == "headless":
		return
	await RenderingServer.frame_post_draw
	var image := get_texture().get_image()
	if image != null:
		image.convert(Image.FORMAT_RGB8)
		image.generate_mipmaps()
		drawn.emit(ImageTexture.create_from_image(image))
	queue_free()


func _draw_all() -> void:
	for i in _brands.size():
		var at := Vector2(i % COLUMNS, i / COLUMNS) * CELL
		draw_brand(_canvas, _brands[i], at)


## The brands of the sheet with their `symbol`. Whoever draws them keeps this list
## until the frame is done: a texture let go before that comes out white.
static func brands() -> Array[Dictionary]:
	var all := DcShops.brands()
	for brand in all:
		brand["symbol"] = load("res://world/brands/%s.svg" % brand["id"])
	return all


## One advert of 1024 x 256 with its corner at `at`.
static func draw_brand(on: CanvasItem, brand: Dictionary, at: Vector2) -> void:
	var board: Color = brand["board"]
	var accent: Color = brand["accent"]
	on.draw_rect(Rect2(at, CELL), board)
	var symbol: Texture2D = brand["symbol"]
	if symbol != null:
		on.draw_texture_rect(symbol, Rect2(at + Vector2(14, 14), Vector2(228, 228)), false)
	var band := Rect2(at + Vector2(CELL.y, 184), Vector2(CELL.x - CELL.y, 72))
	on.draw_rect(band, accent)
	var name_area := Rect2(at + Vector2(CELL.y + 10, 10), Vector2(CELL.x - CELL.y - 34, 164))
	_fit(on, _letters(brand["id"]), brand["name"], name_area, 134, brand["ink"])
	var slogan := Color("101010") if accent.get_luminance() > 0.42 else Color.WHITE
	_fit(
		on, _bold(0.7, 0.0, 1), brand["slogan"], band.grow_individual(-16, -8, -16, -8), 44, slogan
	)


static func _letters(id: String) -> Font:
	if not LETTERS.has(id):
		return Vao.font()
	var shape: Array = LETTERS[id]
	return _bold(shape[0], shape[1], shape[2])


static func _bold(weight: float, lean: float, gap: int) -> Font:
	var font := FontVariation.new()
	font.base_font = Vao.body()
	font.variation_embolden = weight
	font.variation_transform = Transform2D(Vector2(1, lean), Vector2(0, 1), Vector2.ZERO)
	font.spacing_glyph = gap
	return font


# The biggest letters that fit, in the middle of `area`.
static func _fit(
	on: CanvasItem, font: Font, text: String, area: Rect2, most: int, color: Color
) -> void:
	var points := most
	var left := HORIZONTAL_ALIGNMENT_LEFT
	while points > 12 and font.get_string_size(text, left, -1, points).x > area.size.x:
		points -= 2
	var wide := font.get_string_size(text, left, -1, points).x
	var tall := font.get_ascent(points) - font.get_descent(points)
	var middle := area.get_center()
	on.draw_string(font, middle + Vector2(-wide * 0.5, tall * 0.42), text, left, -1, points, color)
