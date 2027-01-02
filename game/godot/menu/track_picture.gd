# The circuit from above, as its line, for the cards that lead to it.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
const CircuitBuilder := preload("res://tracks/circuit_builder.gd")

static var _line := PackedVector2Array()
static var _length := 0.0


static func test_track() -> Dictionary:
	if _line.is_empty():
		var builder := CircuitBuilder.new()
		_line = builder.outline()
		_length = builder.length()
		builder.free()
	return {
		"id": "",
		"title": "Pista de teste",
		"zone": "Circuito fechado",
		"length": _length,
		"laps": 3,
		"line": _line,
	}


static func paint(on: CanvasItem, area: Rect2) -> void:
	route(on, area, test_track()["line"], Vao.PRIMARY)


static func route(on: CanvasItem, area: Rect2, line: PackedVector2Array, tone: Color) -> void:
	var box := Rect2(line[0], Vector2.ZERO)
	for point in line:
		box = box.expand(point)
	var fit := minf(area.size.x / box.size.x, area.size.y / box.size.y) * 0.92
	var shape := PackedVector2Array()
	for point in line:
		shape.append(area.get_center() + (point - box.get_center()) * fit)
	on.draw_polyline(shape, tone, maxf(area.size.y * 0.045, 4.0), true)
	on.draw_circle(shape[0], maxf(area.size.y * 0.055, 5.0), Vao.INK, true, -1.0, true)
