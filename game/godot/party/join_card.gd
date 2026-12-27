# What a piece of the window says before the race: come in, pick a car, ready. The car
# itself is behind it, on the grid.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://party/party_texts.gd")
const TALL := 540.0
const EDGE := 34.0

var tint := Color.WHITE
var number := 1
## On the right of the window the number goes to the right edge, away from the board.
var mirrored := false
## `{brand, name, year, rating, power, sprint, paint, ready}`, or empty with nobody here.
var shown := {}

var _sheet: Control
var _wide := 960.0


func _ready() -> void:
	_sheet = Vao.layer(self, _paint)
	get_viewport().size_changed.connect(_fit)
	_fit()


func present(content: Dictionary) -> void:
	shown = content
	_sheet.queue_redraw()


func _fit() -> void:
	var piece := get_viewport().get_visible_rect().size
	var share := piece.y / TALL
	_wide = piece.x / share
	_sheet.size = Vector2(_wide, TALL)
	_sheet.scale = Vector2.ONE * share
	_sheet.queue_redraw()


func _paint(on: Control) -> void:
	var middle := HORIZONTAL_ALIGNMENT_CENTER
	var half := _wide * 0.5
	if shown.is_empty():
		on.draw_rect(Rect2(0, 0, _wide, TALL), Vao.NIGHT)
		on.draw_rect(Rect2(half - 40, 196, 80, 6), Color(tint, 0.7))
		Vao.text(on, Texts.JOIN, Vector2(half, 268), 40, Vao.INK, middle)
		Vao.text(on, Texts.JOIN_KEYS, Vector2(half, 310), 23, Vao.MUTED, middle)
		return
	on.draw_rect(Rect2(0, 356, _wide, 184), Color(Vao.NIGHT, 0.86))
	on.draw_rect(Rect2(0, 356, _wide, 5), tint)
	var right := HORIZONTAL_ALIGNMENT_RIGHT
	var end := right if mirrored else HORIZONTAL_ALIGNMENT_LEFT
	var edge := _wide - EDGE if mirrored else EDGE
	Vao.text(on, "J%d" % number, Vector2(edge, 82), 62, tint, end, 0.7)
	if not shown["ready"]:
		Vao.text(on, Texts.PICK, Vector2(edge, 120), 24, Vao.INK, end, 0.7)
	Vao.text(on, shown["name"], Vector2(EDGE, 412), 42, Vao.INK)
	var line := "%s  %d  %s" % [shown["brand"], shown["year"], shown["paint"]]
	Vao.text(on, line, Vector2(EDGE, 450), 23, Vao.BESIDE)
	Vao.text(on, str(shown["rating"]), Vector2(_wide - EDGE, 416), 48, Vao.INK, right)
	var numbers := "%d CV   0 A 100 EM %s S" % [shown["power"], shown["sprint"]]
	Vao.text(on, numbers, Vector2(_wide - EDGE, 450), 23, Vao.BESIDE, right)
	if shown["ready"]:
		var wide := Vao.width(Texts.READY, 40) + 70.0
		Vao.plate(on, Vector2(half - wide * 0.5, 282), Vector2(wide, 60), tint)
		Vao.text(on, Texts.READY, Vector2(half, 326), 40, Vao.ON_PRIMARY, middle)
		return
	for side: float in [-1.0, 1.0]:
		var at := Vector2(half + side * (half - 46.0), 226)
		var tip := Vector2(16.0 * side, 0)
		var arrow := PackedVector2Array([at + tip, at + Vector2(-8 * side, -24)])
		arrow.append(at + Vector2(-8 * side, 24))
		Vao.fill(on, arrow, Color(Vao.INK, 0.85))
