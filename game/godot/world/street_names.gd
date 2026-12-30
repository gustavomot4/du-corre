# Writes the names of the plates at the corners into one texture, once, white on
# black. `texts` is DcWorld.sign_texts(), whose order the labels of the posts
# follow; name_post.gdshader finds the cells by the same count of columns.
extends "res://shared/graphics/drawn_sheet.gd"

const Vao := preload("res://shared/ui/vao.gd")
const CELL := Vector2(256, 96)
const COLUMNS := 32
## 8192 pixels across and 12288 down; past 16384 cards refuse the texture.
const MOST_ROWS := 128
## Rows painted per frame.
const STRIP := 2
const MARGIN := 15.0
const ONE_LINE := 54
const TWO_LINES := 40
## Before a name written up a column (tools/osm-import, props.rs): one line that
## fills the width of its cell, which column.gdshader cuts to its middle band.
const UPRIGHT := "|"
const UPRIGHT_MOST := 46
const UPRIGHT_MARGIN := 5.0

var _font := FontVariation.new()
var _texts: PackedStringArray


func _init(texts := PackedStringArray()) -> void:
	_texts = texts
	if _texts.size() > COLUMNS * MOST_ROWS:
		push_error("street_names: %d names and room for %d" % [_texts.size(), COLUMNS * MOST_ROWS])
		_texts.resize(COLUMNS * MOST_ROWS)
	var rows := ceili(_texts.size() / float(COLUMNS * STRIP)) * STRIP
	_set_up(
		Vector2i(int(CELL.x) * COLUMNS, int(CELL.y) * rows), Image.FORMAT_R8, int(CELL.y) * STRIP
	)
	_font.base_font = Vao.body()
	var tags := TextServerManager.get_primary_interface()
	_font.variation_opentype = {tags.name_to_tag("wght"): 700, tags.name_to_tag("wdth"): 82}


func _paint(from: int, to: int) -> void:
	var first := from / int(CELL.y) * COLUMNS
	for i in range(first, mini(to / int(CELL.y) * COLUMNS, _texts.size())):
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
