# What a job or a race left: the money line by line, for a few seconds and
# without stopping the car. Losing takes as much room as winning.
extends CanvasLayer

signal closed

const Vao := preload("res://shared/ui/vao.gd")
const WIDE := 780.0
const TOP := 190.0
const ROW := 46.0
const LASTS_S := 6.0
const FADE_S := 0.35

var _title := ""
var _about := ""
var _tone := Vao.PRIMARY
## Pairs of label and value; the last one is the sum.
var _rows: Array = []
var _left := 0.0
var _panel: Control


func _ready() -> void:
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
	_left = LASTS_S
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
	_panel.modulate.a = clampf(minf(_left, LASTS_S - _left) / FADE_S, 0.0, 1.0)
	if _left <= 0.0:
		_panel.visible = false
		closed.emit()


func _paint(on: Control) -> void:
	var tall := 126.0 + (44.0 if not _about.is_empty() else 0.0) + _rows.size() * ROW + 26.0
	var at := Vector2(960.0 - WIDE * 0.5, TOP)
	Vao.plate(on, at, Vector2(WIDE, tall), Color(Vao.NIGHT, 0.94))
	Vao.plate(on, at + Vector2(tall * Vao.SLANT, -6), Vector2(WIDE - tall * Vao.SLANT, 6), _tone)
	# Every line starts where the leaning edge is at its height.
	var left := func(y: float) -> float: return at.x + (tall - y) * Vao.SLANT + 44.0
	Vao.text(on, _title, Vector2(left.call(84.0), at.y + 84), 68, _tone)
	var y := 126.0
	if not _about.is_empty():
		Vao.paragraph(on, _about, Vector2(left.call(y), at.y + y - 24), 640, 25, Vao.INK)
		y += 44.0
	for i in _rows.size():
		var row: Array = _rows[i]
		var last := i == _rows.size() - 1
		var base := at.y + y + ROW * (i + 0.6)
		var x: float = left.call(y + ROW * i)
		Vao.text(on, row[0], Vector2(x, base), 30, Vao.MUTED)
		var right := at.x + WIDE - (y + ROW * i) * Vao.SLANT - 44.0
		var size := 40 if last else 32
		Vao.text(on, row[1], Vector2(right, base), size, Vao.INK, HORIZONTAL_ALIGNMENT_RIGHT)
