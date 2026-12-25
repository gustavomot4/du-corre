# What a job or a race left: the money line by line, for a few seconds and
# without stopping the car. Losing takes as much room as winning.
extends CanvasLayer

signal closed

const Vao := preload("res://shared/ui/vao.gd")
const WIDE := 780.0
const TOP := 190.0
const ROW := 46.0
## Time to read the title, and each line under it.
const LASTS_S := 4.5
const ROW_S := 0.5
const FADE_S := 0.35
const ABOUT_SIZE := 25
const ABOUT_WIDE := 610.0

var _title := ""
var _about := ""
var _tone := Vao.PRIMARY
## Pairs of label and value; the last one is the sum.
var _rows: Array = []
var _left := 0.0
var _lasts := 0.0
var _panel: Control


func _ready() -> void:
	# Out of sight while a menu is open (menu/pause_menu.gd).
	add_to_group(&"glass")
	layer = 60
	_panel = Vao.layer(self, _paint)
	_panel.visible = false
	get_viewport().size_changed.connect(func() -> void: Vao.fit(_panel))
	Vao.fit(_panel)


func present(title: String, about: String, rows: Array, tone: Color) -> void:
	_title = title
	_about = about
	_rows = rows
	_tone = tone
	_lasts = LASTS_S + rows.size() * ROW_S
	_left = _lasts
	_panel.visible = true
	_panel.queue_redraw()


## Out of the way of what comes next.
func dismiss() -> void:
	_left = minf(_left, FADE_S)


func is_up() -> bool:
	return _left > 0.0


func _process(delta: float) -> void:
	if _left <= 0.0:
		return
	_left -= delta
	_panel.modulate.a = clampf(minf(_left, _lasts - _left) / FADE_S, 0.0, 1.0)
	if _left <= 0.0:
		_panel.visible = false
		closed.emit()


func _paint(on: Control) -> void:
	var about := 0.0
	if not _about.is_empty():
		about = Vao.paragraph_height(_about, ABOUT_WIDE, ABOUT_SIZE) + 14.0
	var tall := 126.0 + about + _rows.size() * ROW + 26.0
	var at := Vector2(960.0 - WIDE * 0.5, TOP)
	Vao.plate(on, at, Vector2(WIDE, tall), Color(Vao.NIGHT, 0.94))
	Vao.plate(on, at + Vector2(tall * Vao.SLANT, -6), Vector2(WIDE - tall * Vao.SLANT, 6), _tone)
	# Every line starts where the leaning edge is at its height.
	var left := func(y: float) -> float: return at.x + (tall - y) * Vao.SLANT + 44.0
	Vao.text(on, _title, Vector2(left.call(84.0), at.y + 84), 68, _tone)
	var y := 126.0
	if not _about.is_empty():
		var words := Vector2(left.call(y), at.y + y - 24)
		Vao.paragraph(on, _about, words, ABOUT_WIDE, ABOUT_SIZE, Vao.INK)
		y += about
	for i in _rows.size():
		var row: Array = _rows[i]
		var last := i == _rows.size() - 1
		var base := at.y + y + ROW * (i + 0.6)
		var x: float = left.call(y + ROW * i)
		Vao.text(on, row[0], Vector2(x, base), 30, Vao.MUTED)
		var right := at.x + WIDE - (y + ROW * i) * Vao.SLANT - 44.0
		var size := 40 if last else 32
		Vao.text(on, row[1], Vector2(right, base), size, Vao.INK, HORIZONTAL_ALIGNMENT_RIGHT)
