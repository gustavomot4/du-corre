# The colour chart of the paint shop: one leaning chip for each colour, in rows, driven by
# arrows, controller or mouse.
extends GridContainer

const Vao := preload("res://shared/ui/vao.gd")
const CHIP := Vector2(82, 60)
const COLUMNS := 6
const GAP := 2


func _init() -> void:
	columns = COLUMNS
	add_theme_constant_override("h_separation", GAP)
	add_theme_constant_override("v_separation", GAP + 4)


func clear() -> void:
	for child in get_children():
		remove_child(child)
		child.queue_free()


## `color` null is the bare material. `is_on` says whether it is the one on the car.
func add_chip(title: String, color: Variant, is_on: Callable, pick: Callable) -> Button:
	var chip := Button.new()
	chip.text = title
	chip.custom_minimum_size = CHIP
	for state: String in ["normal", "hover", "pressed", "focus", "disabled", "hover_pressed"]:
		chip.add_theme_stylebox_override(state, StyleBoxEmpty.new())
	for tint: String in [
		"font_color",
		"font_hover_color",
		"font_pressed_color",
		"font_focus_color",
		"font_hover_pressed_color"
	]:
		chip.add_theme_color_override(tint, Color.TRANSPARENT)
	chip.clip_text = true
	chip.draw.connect(_paint_chip.bind(chip, color, is_on))
	chip.mouse_entered.connect(chip.grab_focus)
	chip.focus_entered.connect(chip.queue_redraw)
	chip.focus_exited.connect(chip.queue_redraw)
	chip.pressed.connect(pick)
	add_child(chip)
	return chip


func focus_chip(index: int) -> void:
	(get_child(index) as Button).grab_focus()


func refresh() -> void:
	for chip: Button in get_children():
		chip.queue_redraw()


func _paint_chip(chip: Button, color: Variant, is_on: Callable) -> void:
	var inset := 4.0
	if chip.has_focus():
		Vao.plate(chip, Vector2.ZERO, chip.size, Vao.INK)
		inset = 5.0
	var margin := Vector2(inset + inset * Vao.SLANT, inset)
	var area := chip.size - margin * 2.0
	var tone: Color = color if color is Color else Vao.CARD
	if chip.has_focus():
		Vao.plate(chip, margin * 0.55, chip.size - margin * 1.1, Vao.NIGHT)
	Vao.plate(chip, margin, area, tone)
	var pale := tone.get_luminance() > 0.45
	if color == null:
		var lean := area.y * Vao.SLANT
		var from := margin + Vector2(lean, area.y - 6.0)
		chip.draw_line(from, margin + Vector2(area.x - lean, 6.0), Vao.MUTED, 3.0, true)
	elif tone.get_luminance() < 0.05:
		# The darkest paints would vanish against the panel.
		var lean := area.y * Vao.SLANT
		var edge := PackedVector2Array(
			[
				margin + Vector2(lean, 0),
				margin + Vector2(area.x, 0),
				margin + Vector2(area.x - lean, area.y),
				margin + Vector2(0, area.y),
				margin + Vector2(lean, 0)
			]
		)
		chip.draw_polyline(edge, Color(Vao.MUTED, 0.5), 1.5, true)
	if bool(is_on.call()):
		var middle := chip.size * 0.5
		var mark := Vao.NIGHT if pale else Vao.INK
		var tick := PackedVector2Array(
			[middle + Vector2(-13, 0), middle + Vector2(-4, 9), middle + Vector2(14, -10)]
		)
		chip.draw_polyline(tick, mark, 5.0, true)
