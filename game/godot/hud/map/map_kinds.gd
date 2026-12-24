# The kinds of point the maps know, and their drawings. A new thing in the game
# becomes a point with one line here and a source in city_map/city_map.gd.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
## Shape of a chip in half sizes: the brand's leaning plate.
const LEAN := Vao.SLANT

## From this rank up, a point is where the player is going.
const CALLS := 95

## `tone` paints the chip; a quiet kind is a dark chip with the drawing in that
## colour. `rank` says who stays when two do not fit. `near` shows it on the
## small map too. `own` is for what the player puts there, in this order.
const KINDS := {
	"target": {"title": "SEU CAMINHO", "icon": "target", "tone": Vao.OWN, "rank": 100},
	"job": {"title": "SEU CORRE", "icon": "box", "tone": Vao.PRIMARY, "rank": 95, "near": true},
	"run": {"title": "SEU RACHA", "icon": "flag", "tone": Vao.DANGER, "rank": 95, "near": true},
	"star": {"title": "LUGAR BOM", "icon": "star", "tone": Vao.OWN, "rank": 80, "own": true},
	"race": {"title": "RACHA", "icon": "flag", "tone": Vao.OWN, "rank": 80, "own": true},
	"drift": {"title": "DRIFT", "icon": "drift", "tone": Vao.OWN, "rank": 80, "own": true},
	"food": {"title": "RANGO", "icon": "food", "tone": Vao.OWN, "rank": 80, "own": true},
	"hide": {"title": "ESCONDERIJO", "icon": "moon", "tone": Vao.OWN, "rank": 80, "own": true},
	"care": {"title": "CUIDADO", "icon": "care", "tone": Vao.OWN, "rank": 80, "own": true},
	"offer": {"title": "CORRE CHAMANDO", "icon": "box", "tone": Vao.PRIMARY, "rank": 70},
	"stake": {"title": "RACHA DE HOJE", "icon": "flag", "tone": Vao.DANGER, "rank": 70},
	"meet":
	{"title": "PONTO DE ENCONTRO", "icon": "pump", "tone": Vao.DANGER, "rank": 65, "near": true},
	"police":
	{"title": "BASE DA POLÍCIA", "icon": "shield", "tone": Vao.DANGER, "rank": 40, "quiet": true},
	"landmark":
	{
		"title": "LUGAR FAMOSO",
		"icon": "tower",
		"tone": Vao.SOFT,
		"rank": 50,
		"near": true,
		"quiet": true
	},
	"metro": {"title": "METRÔ", "icon": "metro", "tone": Vao.INK, "rank": 30, "quiet": true},
	"park":
	{"title": "PARQUE E PRAÇA", "icon": "tree", "tone": Vao.FREE, "rank": 20, "quiet": true},
}


static func own() -> Array[String]:
	var out: Array[String] = []
	for kind: String in KINDS:
		if KINDS[kind].get("own", false):
			out.append(kind)
	return out


## The row of the legend a kind belongs to: the player's points share one.
static func row_of(kind: String) -> String:
	return "own" if KINDS[kind].get("own", false) else kind


## The chip of a kind centred at `at`, `half` pixels to each side.
static func paint(on: CanvasItem, kind: String, at: Vector2, half: float, alpha := 1.0) -> void:
	var look: Dictionary = KINDS[kind]
	var tone := Color(look["tone"], alpha)
	var dark := Color(Vao.NIGHT, alpha)
	var quiet: bool = look.get("quiet", false)
	var ground := Color(Vao.CARD, alpha) if quiet else tone
	_chip(on, at, half + maxf(half * 0.16, 1.5), dark)
	_chip(on, at, half, ground)
	draw_icon(on, look["icon"], at, half * 0.62, tone if quiet else dark, ground)


static func _chip(on: CanvasItem, at: Vector2, half: float, color: Color) -> void:
	Vao.plate(
		on, at - Vector2(half * (1.0 + LEAN), half), Vector2(2.0 + LEAN * 2.0, 2.0) * half, color
	)


## Drawings on a square from -1 to 1, `half` pixels each way. `gap` is the colour
## of the holes.
static func draw_icon(
	on: CanvasItem, icon: String, at: Vector2, half: float, ink: Color, gap: Color
) -> void:
	match icon:
		"target":
			on.draw_circle(at, half * 0.95, ink, false, half * 0.34, true)
			on.draw_circle(at, half * 0.34, ink, true, -1.0, true)
		"box":
			_box(on, at, half, Rect2(-0.9, -0.62, 1.8, 1.44), ink)
			_box(on, at, half, Rect2(-0.9, -0.3, 1.8, 0.14), gap)
			_box(on, at, half, Rect2(-0.18, -0.62, 0.36, 0.7), gap)
		"flag":
			_box(on, at, half, Rect2(-0.86, -0.95, 0.2, 1.9), ink)
			_box(on, at, half, Rect2(-0.66, -0.9, 1.56, 1.08), ink)
			for i in 3:
				var low := 0.54 if i % 2 == 0 else 0.0
				_box(on, at, half, Rect2(-0.56 + i * 0.48, -0.9 + low, 0.44, 0.5), gap)
		"star":
			var points := PackedVector2Array()
			for i in 10:
				var reach := 1.05 if i % 2 == 0 else 0.46
				points.append(at + Vector2.from_angle(-PI * 0.5 + PI * i / 5.0) * reach * half)
			Vao.fill(on, points, ink)
		"drift":
			for side: float in [-0.3, 0.3]:
				var line := PackedVector2Array()
				for i in 17:
					var down := i / 8.0 - 1.0
					line.append(at + Vector2(sin(down * PI) * 0.5 + side, down * 0.9) * half)
				on.draw_polyline(line, ink, half * 0.28, true)
		"food":
			var bun := PackedVector2Array()
			for i in 13:
				bun.append(
					at + Vector2(-cos(PI * i / 12.0), -sin(PI * i / 12.0) * 0.72 - 0.16) * half
				)
			Vao.fill(on, bun, ink)
			_box(on, at, half, Rect2(-1.0, 0.0, 2.0, 0.26), ink)
			_box(on, at, half, Rect2(-0.92, 0.44, 1.84, 0.4), ink)
		"moon":
			on.draw_circle(at + Vector2(-0.1, 0) * half, half * 0.95, ink, true, -1.0, true)
			on.draw_circle(at + Vector2(0.32, -0.24) * half, half * 0.78, gap, true, -1.0, true)
		"care":
			_shape(on, at, half, [[-0.26, -0.98], [0.26, -0.98], [0.15, 0.3], [-0.15, 0.3]], ink)
			on.draw_circle(at + Vector2(0, 0.72) * half, half * 0.24, ink, true, -1.0, true)
		"pump":
			_box(on, at, half, Rect2(-0.82, -0.92, 1.1, 1.84), ink)
			_box(on, at, half, Rect2(-0.58, -0.66, 0.62, 0.46), gap)
			var hose := PackedVector2Array()
			for p: Array in [
				[0.28, 0.1], [0.58, 0.1], [0.58, 0.62], [0.88, 0.62], [0.88, -0.4], [0.56, -0.76]
			]:
				hose.append(at + Vector2(p[0], p[1]) * half)
			on.draw_polyline(hose, ink, half * 0.18, true)
		"shield":
			var shape := [
				[-0.8, -0.72], [0, -1.0], [0.8, -0.72], [0.7, 0.24], [0, 1.0], [-0.7, 0.24]
			]
			_shape(on, at, half, shape, ink)
			_box(on, at, half, Rect2(-0.1, -0.52, 0.2, 0.96), gap)
			_box(on, at, half, Rect2(-0.4, -0.2, 0.8, 0.2), gap)
		"tower":
			_shape(on, at, half, [[-1.0, -0.3], [0, -1.0], [1.0, -0.3]], ink)
			for x: float in [-0.78, -0.14, 0.5]:
				_box(on, at, half, Rect2(x, -0.18, 0.28, 0.76), ink)
			_box(on, at, half, Rect2(-1.0, 0.68, 2.0, 0.26), ink)
		"tree":
			_shape(on, at, half, [[-0.72, -0.1], [0, -1.05], [0.72, -0.1]], ink)
			_shape(on, at, half, [[-0.92, 0.52], [0, -0.6], [0.92, 0.52]], ink)
			_box(on, at, half, Rect2(-0.16, 0.5, 0.32, 0.5), ink)
		"metro":
			var size := maxi(int(half * 2.7), 1)
			Vao.text(on, "M", at + Vector2(0, half * 0.95), size, ink, HORIZONTAL_ALIGNMENT_CENTER)


static func _box(on: CanvasItem, at: Vector2, half: float, box: Rect2, color: Color) -> void:
	on.draw_rect(Rect2(at + box.position * half, box.size * half), color)


static func _shape(on: CanvasItem, at: Vector2, half: float, points: Array, color: Color) -> void:
	var shape := PackedVector2Array()
	for p: Array in points:
		shape.append(at + Vector2(p[0], p[1]) * half)
	Vao.fill(on, shape, color)
