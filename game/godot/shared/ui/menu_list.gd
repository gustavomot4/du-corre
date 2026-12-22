# Vertical menu in the Vão look, driven by keyboard, controller or mouse. The
# focused row wears the brand's slanted band. Rows are plain buttons, so focus
# order, clicks and screen readers work as in any Godot interface.
extends VBoxContainer

const Vao := preload("res://shared/ui/vao.gd")
const ROW := Vector2(700, 60)
const TEXT_SIZE := 40
const NOTE_SIZE := 27

var _refreshers: Array[Callable] = []


## Row that runs `action` when confirmed. A `tone` in the row's metadata paints
## its band in another colour: `Vao.DANGER` is for races and risks.
func add_action(title: String, action: Callable) -> Button:
	var row := _row(title)
	row.pressed.connect(action)
	return row


## Row that opens or picks something and shows a short note on its right.
## `read` returns a String, or a Color to show as a swatch.
func add_entry(title: String, read: Callable, action: Callable) -> Button:
	var row := add_action(title, action)
	var reread := func() -> void:
		var note: Variant = read.call()
		row.set_meta("note", note)
		row.text = title if note is Color else "%s: %s" % [title, note]
		row.queue_redraw()
	reread.call()
	_refreshers.append(reread)
	return row


## Row that swaps between named options with left and right, or on confirm.
## `read` returns the current name; `step` receives -1 or 1.
func add_choice(title: String, read: Callable, step: Callable) -> Button:
	var row := _row(title)
	var reread := func() -> void:
		row.set_meta("value", read.call())
		row.text = "%s: %s" % [title, read.call()]
		row.queue_redraw()
	var change := func(direction: int) -> void:
		step.call(direction)
		reread.call()
	row.pressed.connect(change.bind(1))
	row.gui_input.connect(_on_choice_input.bind(change))
	reread.call()
	_refreshers.append(reread)
	return row


## Reads every choice again, for values that changed somewhere else.
func refresh() -> void:
	for reread in _refreshers:
		reread.call()


## Removes every row, to fill the list again.
func clear() -> void:
	_refreshers.clear()
	for child in get_children():
		remove_child(child)
		child.queue_free()


func focus_row(index: int) -> void:
	if index >= 0 and index < get_child_count():
		(get_child(index) as Button).grab_focus()


func focus_title(title: String) -> void:
	for child in get_children():
		if child.get_meta("title", "") == title:
			(child as Button).grab_focus()
			return


func focus_first() -> void:
	for child in get_children():
		if child is Button:
			(child as Button).grab_focus()
			return


func _on_choice_input(event: InputEvent, change: Callable) -> void:
	for pair: Array in [["ui_left", -1], ["ui_right", 1]]:
		if event.is_action_pressed(pair[0], true):
			change.call(pair[1])
			accept_event()


func _row(title: String) -> Button:
	var row := Button.new()
	row.name = title.to_pascal_case().validate_node_name()
	row.text = title
	row.set_meta("title", title)
	row.custom_minimum_size = ROW
	# The label is painted by _paint_row; the text stays for screen readers.
	for state: String in ["normal", "hover", "pressed", "focus", "disabled", "hover_pressed"]:
		row.add_theme_stylebox_override(state, StyleBoxEmpty.new())
	for tint: String in [
		"font_color", "font_hover_color", "font_pressed_color", "font_focus_color"
	]:
		row.add_theme_color_override(tint, Color.TRANSPARENT)
	row.add_theme_color_override("font_hover_pressed_color", Color.TRANSPARENT)
	row.draw.connect(_paint_row.bind(row))
	row.mouse_entered.connect(row.grab_focus)
	row.focus_entered.connect(row.queue_redraw)
	row.focus_exited.connect(row.queue_redraw)
	add_child(row)
	return row


func _paint_row(row: Button) -> void:
	var focused := row.has_focus()
	var tone := Vao.ON_PRIMARY if focused else Vao.INK
	var high := row.size.y
	var lean := high * Vao.SLANT
	if focused:
		var band := PackedVector2Array(
			[
				Vector2(lean, 0),
				Vector2(row.size.x, 0),
				Vector2(row.size.x - lean, high),
				Vector2(0, high)
			]
		)
		Vao.fill(row, band, row.get_meta("tone", Vao.PRIMARY))
	var base := high * 0.5 + TEXT_SIZE * 0.35
	Vao.text(row, row.get_meta("title"), Vector2(28, base), TEXT_SIZE, tone)
	if row.has_meta("note"):
		_paint_note(row, base, Vao.ON_PRIMARY if focused else Vao.MUTED)
		return
	if not row.has_meta("value"):
		if focused:
			_paint_arrow(row, Vector2(row.size.x - 36.0, high * 0.5), 1.0, tone)
		return
	var middle := row.size.x - 170.0
	var center := HORIZONTAL_ALIGNMENT_CENTER
	Vao.text(row, row.get_meta("value"), Vector2(middle, base), TEXT_SIZE, tone, center)
	for side: float in [-1.0, 1.0]:
		var tip := Vector2(middle + side * 134.0, high * 0.5)
		_paint_arrow(row, tip, side, tone if focused else Vao.MUTED)


func _paint_note(row: Button, base: float, tone: Color) -> void:
	var note: Variant = row.get_meta("note")
	var right := row.size.x - 36.0
	if note is Color:
		var high := row.size.y
		var lean := high * 0.5 * Vao.SLANT
		var swatch := PackedVector2Array(
			[
				Vector2(right - 110 + lean, high * 0.25),
				Vector2(right, high * 0.25),
				Vector2(right - lean, high * 0.75),
				Vector2(right - 110, high * 0.75)
			]
		)
		Vao.fill(row, swatch, note)
		# The darkest paints would vanish against the panel.
		swatch.append(swatch[0])
		row.draw_polyline(swatch, Color(tone, 0.5), 1.5, true)
		return
	var align := HORIZONTAL_ALIGNMENT_RIGHT
	Vao.text(row, note, Vector2(right, base - 3.0), NOTE_SIZE, tone, align)


func _paint_arrow(row: Button, tip: Vector2, side: float, tone: Color) -> void:
	var back := tip - Vector2(side * 12.0, 0)
	Vao.fill(row, PackedVector2Array([tip, back - Vector2(0, 11), back + Vector2(0, 11)]), tone)
