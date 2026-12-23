# How much the police wants the player: a row of five skulls whose eyes flash
# red and blue, what it means in plain words and what is left to do about it.
# The marks can also be stars or the lights of a patrol car, in the settings.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://police/police_texts.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const RED := Color("ff1136")
const BLUE := Color("176aff")
const AT := Vector2(440, 36)
const SIZE := Vector2(1040, 112)
const MOST := 5
## Middle of the first mark, the way to the next one, and half its size.
const FIRST := Vector2(516, 92)
const PITCH := 74.0
const HALF := 27.0
const WORDS_X := 868.0
const BAR := Rect2(520, 172, 420, 14)
## A new mark drops in, this many times its size, for this long, s.
const DROP := 2.6
const DROP_S := 0.38
## Flashes per second of the eyes, and blinks while they search.
const BEAT_HZ := 1.9
const BLINK_HZ := 1.3
const COUNT_S := 1.1

## What is shown: {level, title, about, big, small, searching, bar, bar_label,
## alert}. `bar` goes from 0 to 1 and is negative for none.
var _shown := {}
var _marks := "skulls"
var _level := 0
var _drop_left := 0.0
var _clock := 0.0
var _word := ""
var _word_left := 0.0

var _plate: Control
var _row: Control
var _middle: Control


func _ready() -> void:
	layer = 2
	_plate = Vao.layer(self, _paint)
	_row = Vao.layer(self, _paint_row)
	_middle = Vao.layer(self, _paint_word)
	get_viewport().size_changed.connect(_fit)
	_fit()
	clear()


func clear() -> void:
	_shown = {}
	_level = 0
	_plate.visible = false
	_row.visible = false


## Repaints the words only when something in `content` changed.
func present(content: Dictionary) -> void:
	_plate.visible = true
	_row.visible = true
	var level: int = content["level"]
	if level > _level:
		_marks = GameSettings.shared().call("value", GameSettings.WANTED)
		_drop_left = DROP_S
	_level = level
	if content != _shown:
		_shown = content
		_plate.queue_redraw()


## A word in the middle of the screen, for a second.
func call_out(text: String) -> void:
	_word = text
	_word_left = COUNT_S
	_middle.queue_redraw()


func _process(delta: float) -> void:
	if _word_left > 0.0:
		_word_left -= delta
		_middle.modulate.a = clampf(_word_left / 0.3, 0.0, 1.0)
	if _shown.is_empty():
		return
	_clock += delta
	_drop_left = maxf(_drop_left - delta, 0.0)
	_row.queue_redraw()


func _fit() -> void:
	for piece: Control in [_plate, _row, _middle]:
		Vao.fit(piece)
	# They hang from the top edge at any window shape.
	_plate.position.y = 0.0
	_row.position.y = 0.0


# --- Words


func _paint(on: Control) -> void:
	if _shown.is_empty():
		return
	var searching: bool = _shown["searching"]
	var tone := Vao.PRIMARY if searching else Vao.DANGER
	Vao.plate(on, AT, SIZE, Color(Vao.NIGHT, 0.9))
	Vao.plate(on, AT + Vector2(0, SIZE.y), Vector2(SIZE.x - SIZE.y * Vao.SLANT, 4), tone)
	Vao.text(on, _shown["title"], Vector2(WORDS_X + 6, AT.y + 44), 25, tone)
	var about: String = _shown["about"]
	var size := 40
	while size > 22 and Vao.width(about, size) > 410.0:
		size -= 2
	Vao.text(on, about, Vector2(WORDS_X, AT.y + 88), size, Vao.INK)
	var right := AT.x + SIZE.x - 44.0
	var align := HORIZONTAL_ALIGNMENT_RIGHT
	Vao.text(on, _shown["big"], Vector2(right, AT.y + 60), 54, Vao.INK, align)
	Vao.text(on, _shown["small"], Vector2(right - 8, AT.y + 92), 24, Vao.MUTED, align)
	var bar: float = _shown["bar"]
	if bar >= 0.0:
		Vao.plate(
			on, BAR.position - Vector2(80, 12), BAR.size + Vector2(120, 24), Color(Vao.NIGHT, 0.86)
		)
		Vao.text(on, _shown["bar_label"], BAR.position + Vector2(-54, 13), 22, Vao.MUTED)
		var from := BAR.position + Vector2(50, 0)
		var long := BAR.size.x - 50.0
		Vao.plate(on, from, Vector2(long, BAR.size.y), Color(Vao.INK, 0.16))
		if bar > 0.02:
			Vao.plate(on, from, Vector2(long * bar, BAR.size.y), tone)
	var alert: String = _shown["alert"]
	if not alert.is_empty():
		var under := AT + Vector2(SIZE.x * 0.5, SIZE.y + (52.0 if bar < 0.0 else 88.0))
		Vao.text(on, alert, under, 34, Vao.INK, HORIZONTAL_ALIGNMENT_CENTER, 0.9)


func _paint_word(on: Control) -> void:
	if _word_left > 0.0:
		Vao.text(on, _word, Vector2(960, 480), 230, Vao.INK, HORIZONTAL_ALIGNMENT_CENTER, 1.0)


# --- Marks


func _paint_row(on: Control) -> void:
	var searching: bool = _shown.get("searching", false)
	for i in MOST:
		var at := FIRST + Vector2(PITCH * i, 0)
		var on_now := i < _level
		var size := HALF
		if on_now and i == _level - 1 and _drop_left > 0.0:
			var left := _drop_left / DROP_S
			size *= lerpf(1.0, DROP, left * left)
		var shine := 1.0
		if searching:
			# They fade in and out together: nobody knows where the player is.
			shine = 0.35 + 0.65 * (0.5 + 0.5 * cos(_clock * TAU * BLINK_HZ))
		var light := Vector2.ZERO
		if on_now and not searching:
			var shift := 0.0 if i % 2 == 0 else 0.25
			light = Vector2(_flash(shift), _flash(shift + 0.5))
		match _marks:
			"stars":
				_star(on, at, size, on_now, shine, light)
			"sirens":
				_siren(on, at, size, on_now, shine, light)
			_:
				_skull(on, at, size, on_now, shine, light)


# Two quick flashes and a rest, as on the roof of the cars.
func _flash(shift: float) -> float:
	var beat := fposmod(_clock * BEAT_HZ + shift, 1.0) * 4.0
	return exp(-3.2 * fposmod(beat, 1.0)) if beat < 2.0 else 0.0


func _place(shape: Array, at: Vector2, size: float, mirror := false) -> PackedVector2Array:
	var out := PackedVector2Array()
	for p: Vector2 in shape:
		out.append(at + Vector2(-p.x if mirror else p.x, p.y) * size)
	return out


func _skull(on: Control, at: Vector2, size: float, lit: bool, shine: float, light: Vector2) -> void:
	var bone := Color(Vao.INK, shine) if lit else Color(Vao.INK, 0.15)
	var hollow := Color(Vao.NIGHT, 1.0 if lit else 0.75)
	var head := PackedVector2Array()
	for i in 21:
		var turn := lerpf(PI * 0.84, PI * 2.16, i / 20.0)
		head.append(at + Vector2(cos(turn) * 0.98, sin(turn) * 0.92 - 0.14) * size)
	for p: Vector2 in [
		Vector2(0.60, 0.58), Vector2(0.52, 1.0), Vector2(-0.52, 1.0), Vector2(-0.60, 0.58)
	]:
		head.append(at + p * size)
	Vao.fill(on, head, bone)
	# Eyes that frown.
	var eye := [
		Vector2(0.14, 0.14),
		Vector2(0.68, -0.16),
		Vector2(0.76, 0.12),
		Vector2(0.58, 0.36),
		Vector2(0.26, 0.36)
	]
	for side in 2:
		Vao.fill(on, _place(eye, at, size, side == 0), hollow)
		var level := light[side]
		if level > 0.02:
			var tint := RED if side == 0 else BLUE
			var middle := at + Vector2(-0.46 if side == 0 else 0.46, 0.13) * size
			on.draw_circle(
				middle, size * 0.17, Color(tint.lightened(0.25), level), true, -1.0, true
			)
			Vao.glow(
				on,
				Rect2(middle - Vector2.ONE * size * 1.5, Vector2.ONE * size * 3.0),
				Color(tint, level * 0.75)
			)
	Vao.fill(
		on, _place([Vector2(0, 0.34), Vector2(0.13, 0.58), Vector2(-0.13, 0.58)], at, size), hollow
	)
	for x: float in [-0.26, 0.0, 0.26]:
		var top := at + Vector2(x, 0.74) * size
		on.draw_line(top, top + Vector2(0, 0.27) * size, hollow, maxf(size * 0.09, 1.0), true)


func _star(on: Control, at: Vector2, size: float, lit: bool, shine: float, light: Vector2) -> void:
	var shape := PackedVector2Array()
	for i in 10:
		var reach := 1.1 if i % 2 == 0 else 0.5
		shape.append(at + Vector2.from_angle(-PI * 0.5 + TAU * i / 10.0) * size * reach)
	if light != Vector2.ZERO:
		var tint := RED if light.x > light.y else BLUE
		var area := Rect2(at - Vector2.ONE * size * 2.0, Vector2.ONE * size * 4.0)
		Vao.glow(on, area, Color(tint, maxf(light.x, light.y) * 0.8))
	# Concave: five kites round the middle.
	var tone := Color(Vao.INK, shine) if lit else Color(Vao.INK, 0.15)
	for i in 5:
		var tip := i * 2
		var kite := PackedVector2Array(
			[at, shape[posmod(tip - 1, 10)], shape[tip], shape[posmod(tip + 1, 10)]]
		)
		on.draw_colored_polygon(kite, tone)


func _siren(on: Control, at: Vector2, size: float, lit: bool, shine: float, light: Vector2) -> void:
	var level := maxf(light.x, light.y)
	var tint := RED if light.x > light.y else BLUE
	var dome := PackedVector2Array()
	for i in 13:
		var turn := PI + PI * i / 12.0
		dome.append(at + Vector2(cos(turn) * 0.72, sin(turn) * 0.9 + 0.42) * size)
	var glass := (
		Color(tint.lerp(Vao.INK, 0.25), 0.45 + 0.55 * level) if lit else Color(Vao.INK, 0.13)
	)
	if lit and level < 0.02:
		glass = Color(Vao.MUTED, 0.8 * shine)
	Vao.fill(on, dome, glass)
	Vao.fill(
		on,
		_place(
			[Vector2(-0.95, 0.5), Vector2(0.95, 0.5), Vector2(0.95, 0.82), Vector2(-0.95, 0.82)],
			at,
			size
		),
		Color(Vao.INK, shine if lit else 0.15)
	)
	if level > 0.02:
		var area := Rect2(at - Vector2.ONE * size * 2.0, Vector2.ONE * size * 4.0)
		Vao.glow(on, area, Color(tint, level))
