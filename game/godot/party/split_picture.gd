# The window in four, each piece in the colour of its person, for the card that leads there.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
const Seats := preload("res://party/seats.gd")


static func paint(on: CanvasItem, area: Rect2) -> void:
	var gap := area.size.y * 0.035
	var piece := (area.size * 0.8 - Vector2.ONE * gap) * 0.5
	var from := area.get_center() - area.size * 0.4
	for i in Seats.MOST:
		var at := from + Vector2(i % 2, floorf(i * 0.5)) * (piece + Vector2.ONE * gap)
		on.draw_rect(Rect2(at, piece), Color(Seats.TINTS[i], 0.26))
		on.draw_rect(Rect2(at, Vector2(piece.x, piece.y * 0.07)), Seats.TINTS[i])
		# A road into the distance.
		var foot := at + Vector2(piece.x * 0.5, piece.y)
		var road := PackedVector2Array(
			[
				foot + Vector2(-piece.x * 0.34, 0),
				foot + Vector2(-piece.x * 0.04, -piece.y * 0.6),
				foot + Vector2(piece.x * 0.04, -piece.y * 0.6),
				foot + Vector2(piece.x * 0.34, 0),
			]
		)
		Vao.fill(on, road, Color(Seats.TINTS[i], 0.75))
