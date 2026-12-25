# The names of the pages beside this one, on top of the screen: a click, Q and E or the
# shoulder buttons. The open one is written large.
extends Control

signal picked(key: String)

const Vao := preload("res://shared/ui/vao.gd")
const AT := Vector2(96, 58)
const TALL := 64.0
const TEXT := Vector2i(34, 62)
const LEAST_TEXT := 23
const GAP := 40.0
const LEAST_GAP := 22.0
## The balance starts here.
const WIDE := 1320.0
const KEY := Vector2(38, 36)

var _tabs := {}
var _here := ""
## Letters beside and here: smaller when the names are many.
var _tall := TEXT


func _init() -> void:
	position = AT
	size = Vector2(WIDE, TALL)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## -1 for the page before and 1 for the next one, when `event` asks for it.
static func side_of(event: InputEvent) -> int:
	if not event.is_pressed() or event.is_echo():
		return 0
	var key := event as InputEventKey
	if key != null:
		return int(key.physical_keycode == KEY_E) - int(key.physical_keycode == KEY_Q)
	var button := event as InputEventJoypadButton
	if button == null:
		return 0
	var index := button.button_index
	return int(index == JOY_BUTTON_RIGHT_SHOULDER) - int(index == JOY_BUTTON_LEFT_SHOULDER)


## Name of each page by key, and which one is open.
func show_tabs(tabs: Dictionary, here: String) -> void:
	_tabs = tabs
	_here = here
	for child in get_children():
		remove_child(child)
		child.queue_free()
	var alone := tabs.size() < 2
	var edge := 0.0 if alone else KEY.x + 34.0
	var room := WIDE - edge * 2.0
	_tall = TEXT
	var words := _wide_of_all()
	while words + LEAST_GAP * (tabs.size() - 1) > room and _tall.x > LEAST_TEXT:
		_tall -= Vector2i(1, 1)
		words = _wide_of_all()
	var gap := GAP
	if not alone:
		gap = clampf((room - words) / (tabs.size() - 1), LEAST_GAP, GAP)
	var x := edge
	for key: String in tabs:
		var wide := _wide_of(key)
		var tab := Button.new()
		tab.name = key.validate_node_name()
		tab.text = tabs[key]
		tab.flat = true
		tab.focus_mode = Control.FOCUS_NONE
		tab.clip_text = true
		tab.position = Vector2(x - gap * 0.5, 0)
		tab.size = Vector2(wide + gap, TALL)
		for state: String in ["normal", "hover", "pressed", "focus", "hover_pressed"]:
			tab.add_theme_stylebox_override(state, StyleBoxEmpty.new())
		for tint: String in [
			"font_color", "font_hover_color", "font_pressed_color", "font_hover_pressed_color"
		]:
			tab.add_theme_color_override(tint, Color.TRANSPARENT)
		tab.draw.connect(_paint_tab.bind(tab, key, gap * 0.5))
		tab.pressed.connect(func() -> void: picked.emit(key))
		add_child(tab)
		x += wide + gap
	set_meta("end", x - gap)
	queue_redraw()


func _wide_of(key: String) -> float:
	return Vao.width(_tabs[key], _tall.y if key == _here else _tall.x)


func _wide_of_all() -> float:
	return _tabs.keys().reduce(
		func(sum: float, key: String) -> float: return sum + _wide_of(key), 0.0
	)


## The page `step` places to the side, going around.
func beside(step: int) -> String:
	var keys := _tabs.keys()
	return keys[posmod(keys.find(_here) + step, keys.size())] if not keys.is_empty() else ""


func _draw() -> void:
	if _tabs.size() < 2:
		return
	for pair: Array in [["Q", 0.0], ["E", float(get_meta("end")) + 34.0]]:
		Vao.key_cap(self, pair[0], Vector2(pair[1], (TALL - KEY.y) * 0.5))


func _paint_tab(tab: Button, key: String, inset: float) -> void:
	var here := key == _here
	var tone := Vao.INK if here or tab.is_hovered() else Vao.BESIDE
	var tall := _tall.y if here else _tall.x
	Vao.text(tab, _tabs[key], Vector2(inset, TALL * 0.5 + tall * 0.35), tall, tone)
