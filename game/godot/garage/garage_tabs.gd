# The pages of the garage, side by side on top of the screen: a click, Q and E or the
# shoulder buttons.
extends HBoxContainer

signal picked(key: String)

const Vao := preload("res://shared/ui/vao.gd")
const TALL := 54.0
const TEXT := 29
const KEYS_WIDE := 46.0

var _here := ""
## Pages with something wrong in them.
var _alarms := {}


func _init() -> void:
	add_theme_constant_override("separation", -4)
	draw.connect(_paint_ground)


func fill(tabs: Dictionary) -> void:
	for key: String in tabs:
		var title: String = tabs[key]
		var tab := Button.new()
		tab.name = key
		tab.text = title
		tab.focus_mode = Control.FOCUS_NONE
		tab.custom_minimum_size = Vector2(Vao.width(title, TEXT) + 56.0, TALL)
		for state: String in ["normal", "hover", "pressed", "focus", "hover_pressed"]:
			tab.add_theme_stylebox_override(state, StyleBoxEmpty.new())
		for tint: String in [
			"font_color", "font_hover_color", "font_pressed_color", "font_hover_pressed_color"
		]:
			tab.add_theme_color_override(tint, Color.TRANSPARENT)
		tab.draw.connect(_paint_tab.bind(tab, title))
		tab.pressed.connect(func() -> void: picked.emit(key))
		add_child(tab)


func show_tab(key: String, alarms: Dictionary) -> void:
	_here = key
	_alarms = alarms
	queue_redraw()
	for tab: Button in get_children():
		tab.queue_redraw()


## The tab `step` places to the side, going around.
func beside(step: int) -> String:
	var place := get_node(_here).get_index()
	return get_child(posmod(place + step, get_child_count())).name


func _paint_ground() -> void:
	var edge := Vector2(KEYS_WIDE, 0.0)
	Vao.plate(self, -edge, size + edge * 2.0, Color(Vao.NIGHT, 0.9))
	var base := TALL * 0.5 + 9.0
	Vao.text(self, "Q", Vector2(-20, base), 24, Vao.MUTED)
	Vao.text(self, "E", Vector2(size.x + 8, base), 24, Vao.MUTED)


func _paint_tab(tab: Button, title: String) -> void:
	var here := tab.name == _here
	if here:
		Vao.plate(tab, Vector2.ZERO, tab.size, Vao.PRIMARY)
	var tone := Vao.ON_PRIMARY if here else (Vao.INK if tab.is_hovered() else Vao.MUTED)
	var at := Vector2(tab.size.x * 0.5, TALL * 0.5 + TEXT * 0.35)
	Vao.text(tab, title, at, TEXT, tone, HORIZONTAL_ALIGNMENT_CENTER)
	if _alarms.has(String(tab.name)):
		var spot := Vector2(tab.size.x - 18.0, 13.0)
		tab.draw_circle(spot, 5.0, Vao.ON_PRIMARY if here else Vao.HOT, true, -1.0, true)
