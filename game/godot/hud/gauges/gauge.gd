# Base of the speedometers. Each one draws in a 1920 x 1080 frame that the HUD
# scales and pins to the bottom of the window.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const DriveState := preload("res://hud/drive_state.gd")

const BEAM_BLUE := Color("5b9bff")
## Top of the boost scale, bar.
const BOOST_TOP := 2.0
## A bar of a turbo or of a bottle.
const EXTRA := Vector2(176, 13)
const EXTRA_STEP := 62.0

## Where the frame is pinned when the window is not 16:9.
var centered := false
## How far the box maps rise to clear this gauge, in frame pixels.
var map_lift := 0.0
## Distance from the middle to the window's edge, in frame pixels.
var half_width := 960.0

var _shown := []


## Shows the state, drawing again only when `_key(state)` changed.
func show_state(state: DriveState) -> void:
	_move(state)
	var key := _key(state)
	if key != _shown:
		_shown = key
		_redraw(state)


## What the turbo and the bottle add to `_key`, as fine as the eye can tell.
func _extras_key(state: DriveState) -> Array:
	return [
		state.has_turbo,
		snappedf(state.boost_bar, 0.05),
		state.has_nitro,
		snappedf(state.nitro_left, 0.01),
		snappedf(state.nitro_flow, 0.2),
	]


func _key(_state: DriveState) -> Array:
	return []


## Cheap per-frame motion, such as a needle angle.
func _move(_state: DriveState) -> void:
	pass


func _redraw(_state: DriveState) -> void:
	pass


## One bar for each of turbo and bottle, from `at` down, only if the car has them.
func _paint_extras(on: CanvasItem, at: Vector2, state: DriveState, slant := Vao.SLANT) -> void:
	var rows := []
	if state.has_turbo:
		rows.append(["TURBO", state.boost_bar / BOOST_TOP, Vao.SOFT])
	if state.has_nitro:
		var tone := Vao.PRIMARY.lerp(Color.WHITE, state.nitro_flow * 0.7)
		rows.append(["NITRO", state.nitro_left, tone])
	for row: Array in rows:
		Vao.text(on, row[0], at, 33, Vao.INK, HORIZONTAL_ALIGNMENT_LEFT, 0.9)
		var from := at + Vector2(0, 9)
		_band(on, from, EXTRA.x, slant, Color("1a1e25", 0.9))
		_band(on, from, EXTRA.x * clampf(row[1], 0.0, 1.0), slant, row[2])
		at.y += EXTRA_STEP


func _band(on: CanvasItem, at: Vector2, wide: float, slant: float, color: Color) -> void:
	var lean := EXTRA.y * slant
	if wide < lean + 2.0:
		return
	var shape := PackedVector2Array(
		[
			at + Vector2(lean, 0),
			at + Vector2(wide, 0),
			at + Vector2(wide - lean, EXTRA.y),
			at + Vector2(0, EXTRA.y)
		]
	)
	Vao.fill(on, shape, color)


## The blue lamp of every dashboard: a headlight and its level rays. Drawn only
## while the high beam is on.
func _paint_high_beam(on: CanvasItem, at: Vector2, size: float) -> void:
	# On a dark disc: behind it there may be a lit wall.
	Vao.glow(on, Rect2(at - Vector2(3, 3) * size, Vector2(6, 6) * size), Color(Vao.PRIMARY, 0.7))
	on.draw_circle(at, 1.42 * size, Color("565f6d"), true, -1.0, true)
	on.draw_circle(at, 1.3 * size, Color("0b1220"), true, -1.0, true)
	var lamp := PackedVector2Array([at + Vector2(0.05, -0.62) * size])
	for i in 13:
		var turn := lerpf(-PI * 0.5, PI * 0.5, i / 12.0)
		lamp.append(at + Vector2(0.12 + 0.72 * cos(turn), 0.62 * sin(turn)) * size)
	lamp.append(at + Vector2(0.05, 0.62) * size)
	Vao.fill(on, lamp, BEAM_BLUE)
	for i in 4:
		var y := lerpf(-0.5, 0.5, i / 3.0) * size
		var from := at + Vector2(-0.95 * size, y)
		on.draw_line(from, at + Vector2(-0.18 * size, y), BEAM_BLUE, 0.15 * size, true)
