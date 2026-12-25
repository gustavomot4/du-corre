# What the buttons do here, along the bottom right of a menu. Each hint is a button too,
# so that a mouse alone can go back.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const RIGHT := 1824.0
const BASE := 1010.0
const TALL := 46.0
const TEXT := 25
const GAP := 34.0

var _shown := []


func _init() -> void:
	size = Vao.FRAME
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Rows of `[key, button, what it does, action]`, from left to right.
func show_hints(hints: Array) -> void:
	var words := hints.map(func(hint: Array) -> Array: return hint.slice(0, 3))
	if words == _shown:
		return
	_shown = words
	for child in get_children():
		remove_child(child)
		child.queue_free()
	var x := RIGHT
	for i in range(hints.size() - 1, -1, -1):
		var hint: Array = hints[i]
		var wide := _wide_of(hint)
		x -= wide
		var button := Button.new()
		button.text = hint[2]
		button.clip_text = true
		button.focus_mode = Control.FOCUS_NONE
		button.position = Vector2(x, BASE)
		button.size = Vector2(wide, TALL)
		for state: String in ["normal", "hover", "pressed", "focus", "hover_pressed"]:
			button.add_theme_stylebox_override(state, StyleBoxEmpty.new())
		for tint: String in [
			"font_color", "font_hover_color", "font_pressed_color", "font_hover_pressed_color"
		]:
			button.add_theme_color_override(tint, Color.TRANSPARENT)
		button.draw.connect(_paint_hint.bind(button, hint))
		if (hint[3] as Callable).is_valid():
			button.pressed.connect(hint[3])
		else:
			button.mouse_filter = Control.MOUSE_FILTER_IGNORE
		add_child(button)
		x -= GAP


func _wide_of(hint: Array) -> float:
	var wide := Vao.width(hint[2], TEXT)
	if not (hint[0] as String).is_empty():
		wide += Vao.key_wide(hint[0]) + 9.0
	if not (hint[1] as String).is_empty():
		wide += Vao.key_wide(hint[1], true) + 9.0
	return wide


func _paint_hint(button: Button, hint: Array) -> void:
	var x := 0.0
	for i in 2:
		var words: String = hint[i]
		if words.is_empty():
			continue
		Vao.key_cap(button, words, Vector2(x, (TALL - 36.0) * 0.5), i == 1)
		x += Vao.key_wide(words, i == 1) + 9.0
	var tone := Vao.SOFT if button.is_hovered() else Vao.INK
	Vao.text(button, hint[2], Vector2(x, TALL * 0.5 + TEXT * 0.36), TEXT, tone)
