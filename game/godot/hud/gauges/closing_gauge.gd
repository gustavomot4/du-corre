# Cerco: no panel. Light enters from both corners and closes on the speed as
# the engine climbs; when the two sides reach the number, it is the cut.
extends "res://hud/gauges/gauge.gd"

const MIDDLE := 960.0
const LINE_Y := 1000.0
const THICK := 15.0
const INNER := 232.0
const MARGIN := 96.0
const GEAR_X := MIDDLE - 190.0
const EXTRAS := Vector2(MIDDLE + 300.0, LINE_Y - 124.0)

var _state: DriveState


func _init() -> void:
	centered = true
	map_lift = 76.0


func _outer() -> float:
	return half_width - MARGIN


func _key(state: DriveState) -> Array:
	return [
		state.kmh,
		state.gear,
		state.automatic,
		state.hot,
		state.high_beam,
		roundi(state.rpm / state.redline * (_outer() - INNER)),
		snappedf(state.shift_flash, 0.1),
		half_width,
		_extras_key(state),
	]


func _redraw(state: DriveState) -> void:
	_state = state
	queue_redraw()


func _draw() -> void:
	if _state == null:
		return
	_shade()
	for side: float in [-1.0, 1.0]:
		draw_set_transform(Vector2(MIDDLE, LINE_Y), 0.0, Vector2(side, 1))
		_side()
	draw_set_transform(Vector2.ZERO)
	# A lane marking is about as wide as the number, so the shade alone would let
	# white digits sit on white paint. Two passes keep the middle nearly solid.
	for i in 2:
		Vao.glow(self, Rect2(MIDDLE - 300, LINE_Y - 270, 600, 400), Color(Vao.SHADE, 0.9))
	var center := HORIZONTAL_ALIGNMENT_CENTER
	var tone := Vao.HOT if _state.hot else Vao.PRIMARY.lerp(Color.WHITE, _state.shift_flash)
	Vao.text(self, str(_state.kmh), Vector2(MIDDLE, LINE_Y + 14), 184, Vao.INK, center, 0.9)
	Vao.text(self, "KM/H", Vector2(MIDDLE, LINE_Y + 50), 33, Vao.INK, center, 0.8)
	Vao.text(self, _state.gear, Vector2(GEAR_X, LINE_Y + 14), 104, tone, center, 0.9)
	if not _state.automatic:
		Vao.text(self, "MANUAL", Vector2(GEAR_X, LINE_Y + 50), 33, Vao.INK, center, 0.8)
	_paint_extras(self, EXTRAS, _state)
	if _state.high_beam:
		_paint_high_beam(self, Vector2(MIDDLE + 190.0, LINE_Y - 24.0), 27.0)


func _shade() -> void:
	# Past the frame's edges, because the HUD keeps a margin around it.
	var reach := half_width + MARGIN
	var stops := [Vector2(760, 0.0), Vector2(960, 0.66), Vector2(1080, 0.88), Vector2(1200, 0.88)]
	for i in 3:
		var top := Color(Vao.SHADE, stops[i].y)
		var bottom := Color(Vao.SHADE, stops[i + 1].y)
		_gradient(
			MIDDLE - reach, stops[i].x, MIDDLE + reach, stops[i + 1].x, [top, top, bottom, bottom]
		)


## Rectangle with one colour per corner, clockwise from the top left.
func _gradient(x0: float, y0: float, x1: float, y1: float, corners: Array) -> void:
	draw_polygon(
		PackedVector2Array([Vector2(x0, y0), Vector2(x1, y0), Vector2(x1, y1), Vector2(x0, y1)]),
		PackedColorArray(corners)
	)


func _bar(from: float, to: float) -> PackedVector2Array:
	return PackedVector2Array(
		[Vector2(from, 0), Vector2(from + 6, -THICK), Vector2(to + 6, -THICK), Vector2(to, 0)]
	)


## One side, drawn outwards from the middle: x grows towards the corner.
func _side() -> void:
	var outer := _outer()
	var span := outer - INNER
	var tone := Vao.HOT if _state.hot else Vao.PRIMARY
	var core := Color("ffd3d6") if _state.hot else Color("dbe8ff")
	var tip := outer - span * clampf(_state.rpm / _state.redline, 0.0, 1.0)
	Vao.fill(self, _bar(INNER, outer), Color(Vao.INK, 0.17))
	var warn := INNER + span * (1.0 - _state.warn_rpm / _state.redline)
	Vao.fill(self, _bar(INNER, warn), Color(Vao.HOT, 0.42))
	if tip < outer - 8.0:
		_streak(tip, minf(300.0, outer - tip), tone)
		Vao.glow(self, Rect2(tip - 84, -THICK * 0.5 - 39, 184, 78), Color(tone, 0.7))
		var knee := lerpf(outer, tip, 0.75)
		var dim := Color(tone, 0.35)
		draw_polygon(_bar(knee, outer), PackedColorArray([tone, tone, dim, dim]))
		draw_polygon(_bar(tip, knee), PackedColorArray([core, core, tone, tone]))
		Vao.fill(self, _bar(tip, tip + 7), Color.WHITE)
	for k in range(1, int(_state.redline / 1000.0) + 1):
		var x := outer - span * k * 1000.0 / _state.redline
		draw_line(Vector2(x, 1), Vector2(x + 6, -THICK - 1), Color(Vao.SHADE, 0.85), 3.0, true)


## Wet-road reflection under the tip, gone before the corner.
func _streak(tip: float, reach: float, tone: Color) -> void:
	var bright := Color(tone, 0.34)
	var mid := Color(tone, 0.09)
	var none := Color(tone, 0.0)
	var peak := tip + 20.0
	var end := maxf(tip + reach, peak + 1.0)
	_gradient(tip - 70, 4, peak, 28, [none, bright, mid, none])
	_gradient(tip - 70, 28, peak, 64, [none, mid, none, none])
	_gradient(peak, 4, end, 28, [bright, none, none, mid])
	_gradient(peak, 28, end, 64, [mid, none, none, none])
