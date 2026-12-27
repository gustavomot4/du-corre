# The sun and the moon in line, for the card of the pager that lets the hours go by.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
const RAYS := 8


## What comes next: the morning or the night.
static func paint(on: CanvasItem, area: Rect2, is_morning: bool) -> void:
	var radius := minf(area.size.y * 0.3, area.size.x * 0.2)
	var middle := area.get_center()
	var thick := maxf(radius * 0.14, 3.0)
	if is_morning:
		on.draw_arc(middle, radius * 0.72, 0.0, TAU, 48, Vao.INK, thick, true)
		for i in RAYS:
			var ray := Vector2.from_angle(TAU * i / RAYS)
			on.draw_line(middle + ray * radius * 1.12, middle + ray * radius * 1.5, Vao.INK, thick)
		return
	# Two arcs that share their ends.
	var half := deg_to_rad(68.0)
	var inner := radius * sin(half) / sin(deg_to_rad(50.0))
	var back := radius * cos(half) + inner * cos(deg_to_rad(50.0))
	var tilt := deg_to_rad(-28.0)
	var line := PackedVector2Array()
	for i in 41:
		line.append(Vector2.from_angle(lerpf(half, TAU - half, i / 40.0)) * radius)
	var from := deg_to_rad(180.0 + 50.0)
	for i in 25:
		var turn := lerpf(from, from - deg_to_rad(100.0), i / 24.0)
		line.append(Vector2(back, 0) + Vector2.from_angle(turn) * inner)
	for i in line.size():
		line[i] = middle + line[i].rotated(tilt)
	on.draw_polyline(line, Vao.SOFT, thick, true)
