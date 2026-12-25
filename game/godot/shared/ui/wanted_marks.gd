# The marks that say how much the police wants the player: skulls whose eyes flash,
# stars or the lights of a patrol car. The band of the chase and the settings draw them.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
const RED := Color("ff1136")
const BLUE := Color("176aff")


## One mark of the look `marks`: `size` is half of it, `shine` how bright it is and
## `light` how hard its red and its blue flash.
static func paint(
	on: CanvasItem, marks: String, at: Vector2, size: float, lit: bool, shine: float, light: Vector2
) -> void:
	match marks:
		"stars":
			_star(on, at, size, lit, shine, light)
		"sirens":
			_siren(on, at, size, lit, shine, light)
		_:
			_skull(on, at, size, lit, shine, light)


static func _place(shape: Array, at: Vector2, size: float, mirror := false) -> PackedVector2Array:
	var out := PackedVector2Array()
	for p: Vector2 in shape:
		out.append(at + Vector2(-p.x if mirror else p.x, p.y) * size)
	return out


static func _skull(
	on: CanvasItem, at: Vector2, size: float, lit: bool, shine: float, light: Vector2
) -> void:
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


static func _star(
	on: CanvasItem, at: Vector2, size: float, lit: bool, shine: float, light: Vector2
) -> void:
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


static func _siren(
	on: CanvasItem, at: Vector2, size: float, lit: bool, shine: float, light: Vector2
) -> void:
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
