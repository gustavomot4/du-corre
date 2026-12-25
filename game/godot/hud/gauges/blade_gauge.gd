# Lâmina: the slanted selection band of the Vão menu turned into a tach that
# thickens towards the redline, with the gear riding the band.
extends "res://hud/gauges/gauge.gd"

const ORIGIN := Vector2(1812, 996)
const LENGTH := 780.0
const GEAR_BOX := Rect2(-596, -206, 118, 158)
const EXTRAS := Vector2(-800, -132)

var _state: DriveState


func _key(state: DriveState) -> Array:
	return [
		state.kmh,
		state.gear,
		state.automatic,
		state.hot,
		state.high_beam,
		# One step per pixel of blade is as fine as the eye can tell.
		roundi(state.rpm / state.dial_max * LENGTH),
		snappedf(state.shift_flash, 0.1),
		_extras_key(state),
	]


func _redraw(state: DriveState) -> void:
	_state = state
	queue_redraw()


func _edge(t: float) -> Vector2:
	return Vector2(-LENGTH + LENGTH * t, -(7.0 + 63.0 * pow(t, 2.1)))


func _blade(from: float, to: float, color: Color) -> void:
	var shape := PackedVector2Array([Vector2(_edge(from).x, 0)])
	var steps := maxi(2, ceili((to - from) * 80.0))
	for i in steps + 1:
		shape.append(_edge(lerpf(from, to, float(i) / steps)))
	shape.append(Vector2(_edge(to).x, 0))
	Vao.fill(self, shape, color)


func _draw() -> void:
	if _state == null:
		return
	Vao.glow(self, Rect2(860, 480, 1400, 1120), Color(Vao.SHADE, 0.78))
	draw_set_transform_matrix(Transform2D(Vector2(1, 0), Vector2(-Vao.SLANT, 1), ORIGIN))
	var center := HORIZONTAL_ALIGNMENT_CENTER
	var tone := Vao.HOT if _state.hot else Vao.PRIMARY
	var filled := clampf(_state.rpm / _state.dial_max, 0.0, 1.0)
	var thousands := int(_state.dial_max / 1000.0)
	for k in thousands:
		var from := float(k) / thousands + (0.0035 if k else 0.0)
		var to := float(k + 1) / thousands - 0.0035
		var red := (k + 1) * 1000.0 > _state.redline
		_blade(from, to, Color("4a181c", 0.88) if red else Color("1a1e25", 0.88))
		if filled > from + 0.002:
			_blade(from, minf(to, filled), tone)
		if k:
			var mark := Vector2(-LENGTH + LENGTH * k / thousands, 33)
			var near_red := (k + 1) * 1000.0 > _state.redline
			Vao.text(self, str(k), mark, 33, Vao.DANGER if near_red else Vao.INK, center, 0.8)
	if filled > 0.01:
		_blade(filled - 0.008, filled, Color.WHITE)

	var band := tone if _state.hot else tone.lerp(Color.WHITE, _state.shift_flash)
	var box := GEAR_BOX
	Vao.fill(
		self,
		PackedVector2Array(
			[
				box.position,
				box.position + Vector2(box.size.x, 0),
				box.end,
				Vector2(box.position.x, box.end.y)
			]
		),
		band
	)
	var at := Vector2(box.get_center().x, box.end.y - 22)
	Vao.text(self, _state.gear, at, 162, Vao.ON_PRIMARY, center)
	if not _state.automatic:
		var above := box.position + Vector2(0, -14)
		Vao.text(self, "MANUAL", above, 33, Vao.INK, HORIZONTAL_ALIGNMENT_LEFT, 0.8)
	var speed := Vector2(-92, -84)
	Vao.text(self, str(_state.kmh), speed, 224, Vao.INK, HORIZONTAL_ALIGNMENT_RIGHT, 0.8)
	Vao.text(self, "KM/H", Vector2(-80, -84), 33, Vao.INK, HORIZONTAL_ALIGNMENT_LEFT, 0.95)
	# The canvas already leans here.
	_paint_extras(self, EXTRAS, _state, 0.0)
	if _state.high_beam:
		_paint_high_beam(self, Vector2(-44, -152), 27.0)
