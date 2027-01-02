# A short list in the middle of the window that anybody in the race can walk through: the
# pause and the result. Takes intents (seats.gd) instead of events.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const ROW := 62.0
const WIDE := 620.0

## Title, rows of `[name, value, tint]` above the choices, and the choices.
var title := ""
var table: Array = []
var _names: PackedStringArray = []
var _actions: Array[Callable] = []
var _at := 0


func _init() -> void:
	size = Vao.FRAME
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	visible = false


func _ready() -> void:
	get_viewport().size_changed.connect(_fit)


func _fit() -> void:
	Vao.fit(self)


## `choices` is `[name, action]` for each.
func open(name_now: String, choices: Array, rows: Array = []) -> void:
	title = name_now
	table = rows
	_names.clear()
	_actions.clear()
	for choice: Array in choices:
		_names.append(choice[0])
		_actions.append(choice[1])
	_at = 0
	visible = true
	Vao.fit(self)


func close() -> void:
	visible = false


## The choice in turn.
func current() -> String:
	return _names[_at] if visible and not _names.is_empty() else ""


func take(intent: String) -> void:
	match intent:
		"up":
			_at = posmod(_at - 1, _names.size())
		"down":
			_at = posmod(_at + 1, _names.size())
		"ok":
			_actions[_at].call()
	queue_redraw()


func _draw() -> void:
	var over := position / scale
	draw_rect(Rect2(-over, Vao.FRAME + over * 2.0), Color(Vao.SHADE, 0.66))
	var tall := 150.0 + table.size() * 56.0 + _names.size() * ROW
	var at := Vector2((Vao.FRAME.x - WIDE) * 0.5, (Vao.FRAME.y - tall) * 0.5)
	draw_rect(Rect2(at - Vector2(60, 30), Vector2(WIDE + 120, tall + 40)), Color(Vao.NIGHT, 0.94))
	Vao.text(self, title, at + Vector2(0, 62), 58, Vao.INK)
	at.y += 104.0
	for row: Array in table:
		draw_rect(Rect2(at + Vector2(0, 8), Vector2(6, 36)), row[2])
		Vao.text(self, row[0], at + Vector2(24, 38), 32, Vao.INK)
		var end := at + Vector2(WIDE, 38)
		Vao.text(self, row[1], end, 30, Vao.BESIDE, HORIZONTAL_ALIGNMENT_RIGHT)
		at.y += 56.0
	at.y += 18.0
	for i in _names.size():
		var on := i == _at
		if on:
			Vao.plate(self, at + Vector2(-22, 0), Vector2(WIDE + 44, ROW - 6), Vao.PRIMARY)
		var tone := Vao.ON_PRIMARY if on else Vao.BESIDE
		Vao.text(self, _names[i], at + Vector2(12, 41), 36, tone)
		at.y += ROW
