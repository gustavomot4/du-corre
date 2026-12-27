# Copo, the default speedometer: an add-on tach with a shift light, the part
# people bolt to a tuned hatch, with the gear in a smaller pod beside it and two more
# for the turbo and the bottle of a car that has them.
extends "res://hud/gauges/gauge.gd"

const POD := preload("res://hud/gauges/pod.gdshader")
const NEEDLE := preload("res://hud/gauges/needle.gdshader")
const CENTER := Vector2(1600, 800)
const RADIUS := 224.0
const RIM := 19.0
const FACE := RADIUS - RIM
const GEAR_CENTER := Vector2(1324, 922)
const GEAR_RADIUS := 92.0
const GEAR_RIM := 12.0
## Where the turbo goes, and the bottle after it.
const SMALL_AT: Array[Vector2] = [Vector2(1322, 738), Vector2(1172, 834)]
const SMALL_RADIUS := 78.0
const SMALL_RIM := 10.0
const START := PI * 0.75
const SWEEP := PI * 1.5
const LAMP := CENTER + Vector2(-0.7071, -0.7071) * (RADIUS + 10.0)
const BEAM := CENTER + Vector2(0.7071, -0.7071) * (RADIUS + 10.0)

## On a quarter of the window: without the smallest words, and with the others bigger.
var compact := false

var _state: DriveState
var _needle: ShaderMaterial
var _gear: Control
var _ticks: Control
var _speed: Control
var _lamp: Control
var _dial_max := 0.0
var _small: Control
## Turbo and bottle the pods were made for.
var _fitted := [false, false]


func _init() -> void:
	_small = Control.new()
	_small.size = Vao.FRAME
	_small.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_small)
	_pod(GEAR_CENTER, GEAR_RADIUS, GEAR_RIM, false)
	_gear = Vao.layer(self, _paint_gear)
	_pod(GEAR_CENTER, GEAR_RADIUS, GEAR_RIM, true)
	_pod(CENTER, RADIUS, RIM, false)
	_ticks = Vao.layer(self, _paint_ticks)
	_speed = Vao.layer(self, _paint_speed)
	_needle = Vao.disc(self, NEEDLE, CENTER, FACE + 20.0)
	_needle.set_shader_parameter("reach", FACE - 22.0)
	Vao.layer(self, _paint_hub)
	_pod(CENTER, RADIUS, RIM, true)
	_lamp = Vao.layer(self, _paint_lamp)


func _pod(at: Vector2, radius: float, rim: float, glass: bool, on: Control = self) -> void:
	var material := Vao.disc(on, POD, at, radius if glass else radius + 64.0)
	material.set_shader_parameter("radius", radius)
	material.set_shader_parameter("rim", rim)
	material.set_shader_parameter("glass", glass)


func _angle(rpm: float) -> float:
	return START + SWEEP * clampf(rpm / _state.dial_max, 0.0, 1.0)


func _move(state: DriveState) -> void:
	_state = state
	_needle.set_shader_parameter("angle", _angle(state.rpm))


func _key(state: DriveState) -> Array:
	return [
		state.kmh,
		state.gear,
		state.automatic,
		state.hot,
		state.high_beam,
		snappedf(state.shift_flash, 0.1),
		_extras_key(state),
	]


func _redraw(state: DriveState) -> void:
	_gear.queue_redraw()
	_speed.queue_redraw()
	_lamp.queue_redraw()
	if _fitted != [state.has_turbo, state.has_nitro]:
		_fit_small(state)
	for face in _small.get_children():
		face.queue_redraw()
	if state.dial_max != _dial_max:
		_dial_max = state.dial_max
		_ticks.queue_redraw()


func _fit_small(state: DriveState) -> void:
	_fitted = [state.has_turbo, state.has_nitro]
	for old in _small.get_children():
		old.queue_free()
	var place := 0
	for i in 2:
		if not _fitted[i]:
			continue
		var at := SMALL_AT[place]
		place += 1
		_pod(at, SMALL_RADIUS, SMALL_RIM, false, _small)
		Vao.layer(_small, [_paint_turbo, _paint_bottle][i].bind(at))
		_pod(at, SMALL_RADIUS, SMALL_RIM, true, _small)


func _paint_turbo(on: Control, at: Vector2) -> void:
	var share := clampf(_state.boost_bar / BOOST_TOP, 0.0, 1.0)
	_paint_ring(on, at, share, Vao.SOFT)
	var center := HORIZONTAL_ALIGNMENT_CENTER
	var value := ("%.1f" % maxf(_state.boost_bar, 0.0)).replace(".", ",")
	Vao.text(on, value, at + Vector2(0, 17), 54, Vao.INK, center)
	Vao.text(on, "BAR", at + Vector2(0, 52), 38 if compact else 33, Vao.MUTED, center)


func _paint_bottle(on: Control, at: Vector2) -> void:
	var tone := Vao.PRIMARY.lerp(Color.WHITE, _state.nitro_flow * 0.7)
	if _state.nitro_flow > 0.0:
		var glow := Vector2(150, 150)
		Vao.glow(on, Rect2(at - glow * 0.5, glow), Color(Vao.PRIMARY, 0.7 * _state.nitro_flow))
	_paint_ring(on, at, _state.nitro_left, tone)
	var center := HORIZONTAL_ALIGNMENT_CENTER
	var value := str(roundi(_state.nitro_left * 100.0))
	Vao.text(on, value, at + Vector2(0, 17), 54, Vao.INK, center)
	Vao.text(on, "NITRO", at + Vector2(0, 52), 38 if compact else 33, Vao.MUTED, center)


func _paint_ring(on: Control, at: Vector2, share: float, tone: Color) -> void:
	var radius := SMALL_RADIUS - SMALL_RIM - 9.0
	on.draw_arc(at, radius, START, START + SWEEP, 48, Color(Vao.INK, 0.16), 9.0, true)
	if share > 0.01:
		on.draw_arc(at, radius, START, START + SWEEP * share, 48, tone, 9.0, true)


func _paint_gear(on: Control) -> void:
	if _state == null:
		return
	var flash := _state.shift_flash
	var tone := Vao.SOFT.lerp(Color.WHITE, flash)
	var center := HORIZONTAL_ALIGNMENT_CENTER
	# In manual the number steps up to leave room for the word inside the pod.
	var at := GEAR_CENTER + Vector2(0, 43 if _state.automatic else 21)
	var size := 124 if _state.automatic else 96
	Vao.text(on, _state.gear, at, size, tone, center, 0.35 + 0.5 * flash, Vao.PRIMARY)
	if not _state.automatic:
		Vao.text(on, "MANUAL", GEAR_CENTER + Vector2(0, 56), 38 if compact else 33, Vao.INK, center)


func _paint_ticks(on: Control) -> void:
	if _state == null:
		return
	var red_from := _angle(_state.redline - 400.0)
	on.draw_arc(
		CENTER, FACE - 12.0, red_from, _angle(_state.dial_max), 40, Color("d3263c"), 14, true
	)
	var center := HORIZONTAL_ALIGNMENT_CENTER
	for step in int(_state.dial_max / 250.0) + 1:
		var rpm := step * 250.0
		var ray := Vector2.from_angle(_angle(rpm))
		var whole := step % 4 == 0
		var long := 29.0 if whole else (20.0 if step % 2 == 0 else 14.0)
		on.draw_line(
			CENTER + ray * (FACE - 5.0),
			CENTER + ray * (FACE - long),
			Vao.INK if whole else Vao.MUTED,
			5.0 if whole else 2.0,
			true
		)
		if whole:
			var tone := Vao.DANGER if rpm >= _state.redline - 400.0 else Vao.INK
			var at := CENTER + ray * (FACE - 53.0) + Vector2(0, 15)
			Vao.text(on, str(step / 4), at, 43, tone, center)
	if not compact:
		Vao.text(on, "RPM X1000", CENTER + Vector2(0, -54), 33, Vao.MUTED, center)


func _paint_speed(on: Control) -> void:
	if _state == null:
		return
	var center := HORIZONTAL_ALIGNMENT_CENTER
	var at := CENTER + Vector2(0, 143)
	var size := 104 if compact and _state.kmh > 99 else 122
	Vao.text(on, str(_state.kmh), at, size, Color("f2f5fa"), center, 0.3, Vao.PRIMARY)
	Vao.text(on, "KM/H", CENTER + Vector2(0, 180), 42 if compact else 33, Vao.MUTED, center)


func _paint_hub(on: Control) -> void:
	on.draw_circle(CENTER, 28.0, Color("0a0c10"), true, -1.0, true)
	on.draw_circle(CENTER, 24.0, Color("1d2128"), true, -1.0, true)
	Vao.glow(on, Rect2(CENTER - Vector2(30, 34), Vector2(44, 44)), Color("7c8696"))


func _paint_lamp(on: Control) -> void:
	if _state == null:
		return
	var lit := _state.hot
	if lit:
		Vao.glow(on, Rect2(LAMP - Vector2(110, 110), Vector2(220, 220)), Color("ff1136", 0.85))
	else:
		Vao.glow(on, Rect2(LAMP - Vector2(52, 46), Vector2(104, 104)), Color(0, 0, 0, 0.6))
	on.draw_circle(LAMP, 34.0, Color("565f6d"), true, -1.0, true)
	on.draw_circle(LAMP, 30.0, Color("14171c"), true, -1.0, true)
	on.draw_circle(LAMP, 24.0, Color("ff1136") if lit else Color("2c0c10"), true, -1.0, true)
	var shine := Rect2(LAMP - Vector2(24, 26), Vector2(36, 36))
	Vao.glow(on, shine, Color("fff3ee") if lit else Color("a34a52", 0.8))
	if _state.high_beam:
		_paint_high_beam(on, BEAM, 24.0)
