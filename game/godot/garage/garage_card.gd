# The plate along the bottom of the garage: what there is to say about the part in sight,
# the class of the car, what it does now and what it would do. Above it, the curves of
# the engine or the reach of each gear.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
const Guide := preload("res://garage/garage_guide.gd")

const AT := Vector2(612, 838)
const SIZE := Vector2(1268, 192)
const WORDS_X := 206.0
const WORDS_WIDE := 372.0
const FIGURES_X := 636.0
const CELL := Vector2(156, 86)
const CHART_AT := Vector2(1322, 520)
const CHART_SIZE := Vector2(542, 296)
## Key, name with its unit, decimals, and whether more is better.
const FIGURES := [
	["power_cv", "POTÊNCIA CV", 0, true],
	["torque_nm", "TORQUE KGFM", 1, true],
	["mass_kg", "PESO KG", 0, false],
	["sprint_s", "0 A 100 S", 1, false],
	["top_kmh", "FINAL KM/H", 0, true],
	["stop_m", "100 A 0 M", 1, false],
	["corner_dry_g", "CURVA SECA G", 2, true],
	["corner_wet_g", "NA CHUVA G", 2, true],
]
const NM_PER_KGFM := 9.80665
const GEAR_NAMES := "%dª"

## What the car does, and what it would do with the part in sight.
var now := {}
var then := {}
## The title over the words, the words, and whether they are bad news.
var head := ""
var about := ""
var alarm := false
## Without figures the plate is only as wide as the words.
var with_figures := true
## "dyno", "gears" or nothing, and the data of before and after.
var chart := ""
var chart_now: Variant
var chart_then: Variant


func paint(on: Control) -> void:
	if with_figures:
		Vao.plate(on, AT, SIZE, Color(Vao.NIGHT, 0.9))
		_paint_class(on)
		_paint_words(on, AT + Vector2(WORDS_X, 0), WORDS_WIDE)
		for i in FIGURES.size():
			var row := i / 4
			var x := FIGURES_X + (i % 4) * CELL.x - row * CELL.y * Vao.SLANT
			_paint_figure(on, AT + Vector2(x, 38 + row * CELL.y), FIGURES[i])
		if not chart.is_empty():
			_paint_chart(on)
	elif not (head + about).is_empty():
		var tall := 78.0 if about.is_empty() else 142.0
		var at := AT + Vector2(0, SIZE.y - tall)
		Vao.plate(on, at, Vector2(660, tall), Color(Vao.NIGHT, 0.9))
		_paint_words(on, at + Vector2(62, 4), 540)


func _paint_words(on: Control, at: Vector2, wide: float) -> void:
	var y := at.y + 44.0
	if not head.is_empty():
		var title := Vao.shorten(head.to_upper(), 27, wide)
		Vao.text(on, title, Vector2(at.x, y), 27, Vao.DANGER if alarm else Vao.SOFT)
		y += 16.0
	else:
		y -= 18.0
	Vao.paragraph(on, about, Vector2(at.x - 4.0, y), wide, 23, Vao.INK)


func _paint_class(on: Control) -> void:
	var rating := int(then.get("rating", 0))
	var before := int(now.get("rating", 0))
	var found := Guide.class_of(rating)
	var at := AT + Vector2(48, 22)
	var badge := Vector2(104, 96)
	Vao.plate(on, at, badge, Vao.PRIMARY)
	var center := HORIZONTAL_ALIGNMENT_CENTER
	Vao.text(on, found[0], at + Vector2(52, 78), 88, Vao.ON_PRIMARY, center)
	var line := at + Vector2(-6, badge.y + 34)
	Vao.text(on, str(rating), line, 34, Vao.INK)
	if rating != before:
		var tone := Vao.PRIMARY if rating > before else Vao.DANGER
		var x := Vao.width(str(rating), 34) + 8.0
		Vao.text(on, "%+d" % (rating - before), line + Vector2(x, 0), 24, tone)
	Vao.text(on, found[1], line + Vector2(-5, 26), 21, Vao.MUTED)


func _paint_figure(on: Control, at: Vector2, figure: Array) -> void:
	var digits: int = figure[2]
	var before := _reading(now, figure)
	var after := _reading(then, figure)
	Vao.text(on, figure[1], at, 18, Vao.MUTED)
	var value := number(after, digits)
	Vao.text(on, value, at + Vector2(0, 42), 40, Vao.INK)
	var change := snappedf(after - before, pow(10.0, -digits))
	if is_zero_approx(change):
		return
	var tone := Vao.PRIMARY if (change > 0.0) == bool(figure[3]) else Vao.DANGER
	var sign := "+" if change > 0.0 else "-"
	var x := Vao.width(value, 40) + 7.0
	Vao.text(on, sign + number(absf(change), digits), at + Vector2(x, 42), 23, tone)


func _reading(figures: Dictionary, figure: Array) -> float:
	var value: float = figures.get(figure[0], 0.0)
	return value / NM_PER_KGFM if figure[0] == "torque_nm" else value


static func number(value: float, digits: int) -> String:
	# Adding zero turns -0 into 0.
	var rounded := snappedf(value, pow(10.0, -digits)) + 0.0
	return String.num(rounded, digits).pad_decimals(digits).replace(".", ",")


func _paint_chart(on: Control) -> void:
	Vao.plate(on, CHART_AT, CHART_SIZE, Color(Vao.NIGHT, 0.88))
	var area := Rect2(CHART_AT + Vector2(76, 56), CHART_SIZE - Vector2(134, 96))
	if chart == "dyno":
		_paint_dyno(on, area)
	else:
		_paint_gears(on, area)


# Power against engine speed: the car of now in grey, the other in blue. Torque is the
# thin line.
func _paint_dyno(on: Control, area: Rect2) -> void:
	var curves: Array = [chart_now, chart_then]
	var top := Vector2(1000.0, 60.0)
	for curve: PackedVector3Array in curves:
		for point in curve:
			top.x = maxf(top.x, point.x)
			top.y = maxf(top.y, point.z)
	top.x = ceilf(top.x / 1000.0) * 1000.0
	top.y = ceilf(top.y * 1.06 / 50.0) * 50.0
	Vao.text(on, "POTÊNCIA CV", area.position - Vector2(6, 20), 20, Vao.MUTED)
	var lines := int(top.y / 50.0)
	for i in lines + 1:
		if lines > 6 and i % 2 == 1:
			continue
		var y := area.end.y - area.size.y * i / lines
		on.draw_line(Vector2(area.position.x, y), Vector2(area.end.x, y), Color(Vao.INK, 0.1), 1.0)
		var label := Vector2(area.position.x - 10, y + 6)
		Vao.text(on, str(i * 50), label, 17, Vao.MUTED, HORIZONTAL_ALIGNMENT_RIGHT)
	for thousand in range(1, int(top.x / 1000.0) + 1):
		var x := area.position.x + area.size.x * thousand * 1000.0 / top.x
		var label := Vector2(x, area.end.y + 24)
		Vao.text(on, str(thousand), label, 17, Vao.MUTED, HORIZONTAL_ALIGNMENT_CENTER)
	for i in 2:
		var tone: Color = [Color(Vao.MUTED, 0.75), Vao.PRIMARY][i]
		var power := PackedVector2Array()
		var torque := PackedVector2Array()
		var best := Vector3.ZERO
		for point: Vector3 in curves[i]:
			var at := Vector2(point.x / top.x, 1.0) * area.size
			power.append(area.position + Vector2(at.x, at.y * (1.0 - point.z / top.y)))
			# In kgfm times five, so that both fit the same scale.
			var pull := point.y / NM_PER_KGFM * 5.0 / top.y
			torque.append(area.position + Vector2(at.x, at.y * (1.0 - pull)))
			if point.z > best.z:
				best = point
		if power.size() < 2:
			continue
		on.draw_polyline(torque, Color(tone, 0.45), 2.0, true)
		on.draw_polyline(power, tone, 4.5 if i == 1 else 3.0, true)
		if i == 1:
			var peak := Vector2(best.x / top.x, 1.0 - best.z / top.y) * area.size + area.position
			on.draw_circle(peak, 6.0, Vao.INK, true, -1.0, true)
			var words := "%d CV A %d" % [roundi(best.z), roundi(best.x / 100.0) * 100]
			var end := Vector2(area.end.x, area.position.y - 20)
			Vao.text(on, words, end, 22, Vao.INK, HORIZONTAL_ALIGNMENT_RIGHT)


# How far each gear goes.
func _paint_gears(on: Control, area: Rect2) -> void:
	var before: PackedFloat32Array = chart_now
	var after: PackedFloat32Array = chart_then
	var top := 60.0
	for speed in before + after:
		top = maxf(top, speed)
	Vao.text(on, "FINAL DE CADA MARCHA KM/H", area.position - Vector2(6, 20), 20, Vao.MUTED)
	var tall := (area.size.y + 28.0) / maxi(after.size(), 1)
	var wide := area.size.x - 52.0
	for i in after.size():
		var y := area.position.y + tall * i
		Vao.text(on, GEAR_NAMES % (i + 1), Vector2(area.position.x - 26, y + 21), 22, Vao.MUTED)
		if i < before.size():
			var was := Vector2(wide * before[i] / top, 5.0)
			on.draw_rect(Rect2(Vector2(area.position.x + 8, y + 22), was), Color(Vao.MUTED, 0.6))
		var from := after[i - 1] if i > 0 else 0.0
		var start := area.position.x + 8 + wide * from / top
		var reach := wide * (after[i] - from) / top
		Vao.plate(on, Vector2(start, y + 4), Vector2(maxf(reach, 6.0), 16.0), Vao.PRIMARY)
		var label := Vector2(area.position.x + 18 + wide * after[i] / top, y + 21)
		Vao.text(on, str(roundi(after[i])), label, 22, Vao.INK)
