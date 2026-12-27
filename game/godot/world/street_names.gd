# Writes the names of the plates at the corners into one texture, once, white on
# black. `texts` is DcWorld.sign_texts(), whose order the labels of the posts
# follow; name_post.gdshader finds the cells by the same count of columns.
extends SubViewport

signal drawn(texture: Texture2D)

const Vao := preload("res://shared/ui/vao.gd")
const CELL := Vector2(256, 96)
const COLUMNS := 32
## 8192 pixels across and 12288 down; past 16384 cards refuse the texture.
const MOST_ROWS := 128
const MARGIN := 15.0
const ONE_LINE := 54
const TWO_LINES := 40
## Before a name written up a column (tools/osm-import, props.rs): one line that
## fills the width of its cell, which column.gdshader cuts to its middle band.
const UPRIGHT := "|"
const UPRIGHT_MOST := 46
const UPRIGHT_MARGIN := 5.0

var _canvas := Node2D.new()
var _font := FontVariation.new()
var _texts: PackedStringArray


func _init(texts := PackedStringArray()) -> void:
	_texts = texts
	if _texts.size() > COLUMNS * MOST_ROWS:
		push_error("street_names: %d names and room for %d" % [_texts.size(), COLUMNS * MOST_ROWS])
		_texts.resize(COLUMNS * MOST_ROWS)
	add_child(_canvas)
	var rows := maxi(ceili(_texts.size() / float(COLUMNS)), 1)
	size = Vector2i(int(CELL.x) * COLUMNS, int(CELL.y) * rows)
	transparent_bg = false
	disable_3d = true
	render_target_update_mode = SubViewport.UPDATE_ONCE
	_font.base_font = Vao.body()
	var tags := TextServerManager.get_primary_interface()
	_font.variation_opentype = {tags.name_to_tag("wght"): 700, tags.name_to_tag("wdth"): 82}


func _ready() -> void:
	_canvas.draw.connect(_draw_all)
	if _texts.is_empty() or DisplayServer.get_name() == "headless":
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
	for i in _texts.size():
		_write(_texts[i], Rect2(Vector2(i % COLUMNS, i / COLUMNS) * CELL, CELL))


## The largest size at which all the lines fit across a plate.
func fit(lines: PackedStringArray, most: int) -> int:
	var points := most
	for line in lines:
		var margin := UPRIGHT_MARGIN if line.begins_with(UPRIGHT) else MARGIN
		var text := line.trim_prefix(UPRIGHT)
		var wide := _font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, most).x
		points = mini(points, int(most * (CELL.x - 2.0 * margin) / maxf(wide, 1.0)))
	return points


## One line, or the two that can be written largest.
func lines_of(text: String) -> PackedStringArray:
	var best := PackedStringArray([text])
	if text.begins_with(UPRIGHT):
		return best
	var points := fit(best, ONE_LINE)
	var words := text.split(" ", false)
	for cut in range(1, words.size()):
		var two := PackedStringArray([" ".join(words.slice(0, cut)), " ".join(words.slice(cut))])
		var larger := fit(two, TWO_LINES)
		if larger > points:
			points = larger
			best = two
	return best


func _write(text: String, cell: Rect2) -> void:
	var lines := lines_of(text)
	if text.begins_with(UPRIGHT):
		_write_upright(text.trim_prefix(UPRIGHT), fit(lines, UPRIGHT_MOST), cell)
		return
	var points := fit(lines, ONE_LINE if lines.size() == 1 else TWO_LINES)
	# From one baseline to the next; capitals are 0.7 of the size.
	var step := points * 0.98
	var first := cell.get_center().y + points * 0.35 - step * (lines.size() - 1) * 0.5
	for i in lines.size():
		var wide := _font.get_string_size(lines[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points).x
		var pen := Vector2(cell.get_center().x - wide * 0.5, first + step * i)
		_canvas.draw_string(_font, pen, lines[i], HORIZONTAL_ALIGNMENT_LEFT, -1, points)


func _write_upright(text: String, points: int, cell: Rect2) -> void:
	# From the foot of the column, where all of them start.
	var pen := Vector2(cell.position.x + UPRIGHT_MARGIN, cell.get_center().y + points * 0.35)
	_canvas.draw_string(_font, pen, text, HORIZONTAL_ALIGNMENT_LEFT, -1, points)
