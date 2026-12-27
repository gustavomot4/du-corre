# What the garage draws on a card when there is nothing to photograph: the curve of the
# engine, the reach of each gear, one figure or the turn of a regulation. And what a
# part changes, in as few words as it takes.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
const NM_PER_KGFM := 9.80665
const BEFORE := Color("7d8796")
## A picture wider than this is of the card in turn, with room for the details.
const LARGE := 380.0
## The figure that says the most about each of these parts: key, unit, decimals.
const FIGURE_OF := {
	"diet": ["mass_kg", "KG", 0],
	"differential": ["sprint_s", "S DE 0 A 100", 1],
	"suspension": ["corner_dry_g", "G NA CURVA", 2],
	"brakes": ["stop_m", "M PRA PARAR", 1],
	"tires": ["corner_dry_g", "G NA CURVA", 2],
	"nitro": ["sprint_s", "S DE 0 A 100", 1],
}
## Figure, how much of it counts as one, and how to say more and less of it.
const CHANGES := [
	["power_cv", 5.0, "+%s CV", "-%s CV", 0],
	["mass_kg", 6.0, "%s KG MAIS PESADO", "%s KG MAIS LEVE", 0],
	["sprint_s", 0.25, "0 A 100: %s S A MAIS", "0 A 100: %s S A MENOS", 1],
	["stop_m", 0.9, "PARA %s M DEPOIS", "PARA %s M ANTES", 1],
	["corner_dry_g", 0.018, "GRUDA MAIS NA CURVA", "GRUDA MENOS NA CURVA", -1],
	["corner_wet_g", 0.022, "MELHOR NA CHUVA", "PIOR NA CHUVA", -1],
	["top_kmh", 5.0, "FINAL %s KM/H MAIOR", "FINAL %s KM/H MENOR", 0],
	["torque_nm", 9.0, "+%s KGFM", "-%s KGFM", 1],
]
const LEAST_SCORE := 0.3
const MOST_WORDS := 2


static func number(value: float, digits: int) -> String:
	# Adding zero turns -0 into 0.
	var rounded := snappedf(value, pow(10.0, -digits)) + 0.0
	return String.num(rounded, digits).pad_decimals(digits).replace(".", ",")


## The one or two changes that matter most between two sets of figures.
static func change(now: Dictionary, then: Dictionary) -> String:
	var found := []
	for row: Array in CHANGES:
		var by := float(then.get(row[0], 0.0)) - float(now.get(row[0], 0.0))
		var score := absf(by) / float(row[1])
		if row[0] == "torque_nm":
			by /= NM_PER_KGFM
		var digits: int = row[4]
		if score < LEAST_SCORE or digits >= 0 and is_zero_approx(snappedf(by, pow(10.0, -digits))):
			continue
		var words: String = row[2] if by > 0.0 else row[3]
		found.append([score, words % number(absf(by), digits) if digits >= 0 else words])
	found.sort_custom(func(a: Array, b: Array) -> bool: return a[0] > b[0])
	return "   ".join(found.slice(0, MOST_WORDS).map(func(row: Array) -> String: return row[1]))


## Power against engine speed: the car as it is in grey, with the part in blue. On a
## small card, the best figure alone.
static func dyno(
	on: CanvasItem, area: Rect2, now: PackedVector3Array, then: PackedVector3Array
) -> void:
	var best := Vector3.ZERO
	var top := Vector2(1000.0, 60.0)
	for point: Vector3 in then:
		best = point if point.z > best.z else best
	if area.size.x < LARGE:
		_figure(on, area, str(roundi(best.z)), "CV")
		return
	for point: Vector3 in now + then:
		top = top.max(Vector2(point.x, point.z * 1.1))
	for i in 4:
		var y := area.end.y - area.size.y * i / 3.0
		var from := Vector2(area.position.x, y)
		on.draw_line(from, Vector2(area.end.x, y), Color(Vao.INK, 0.12), 1.0)
	for pair: Array in [[now, BEFORE, 3.0], [then, Vao.PRIMARY, 6.0]]:
		var line := PackedVector2Array()
		for point: Vector3 in pair[0]:
			var at := Vector2(point.x / top.x, 1.0 - point.z / top.y)
			line.append(area.position + at * area.size)
		if line.size() > 1:
			on.draw_polyline(line, pair[1], pair[2], true)
	var peak := Vector2(best.x / top.x, 1.0 - best.z / top.y) * area.size + area.position
	on.draw_circle(peak, 8.0, Vao.INK, true, -1.0, true)
	var right := HORIZONTAL_ALIGNMENT_RIGHT
	var foot := area.end - Vector2(26.0, 46.0)
	Vao.text(on, "%d CV" % roundi(best.z), foot, 54, Vao.INK, right)
	var speed := "A %d RPM" % (roundi(best.x / 100.0) * 100)
	Vao.text(on, speed, foot + Vector2(-6.0, 34.0), 26, Vao.BESIDE, right)


## How far each gear goes, km/h.
static func gears(
	on: CanvasItem, area: Rect2, now: PackedFloat32Array, then: PackedFloat32Array
) -> void:
	var top := 60.0
	for speed in now + then:
		top = maxf(top, speed)
	var large := area.size.x > LARGE
	var wide := area.size.x - (76.0 if large else 0.0)
	var tall := area.size.y / maxi(then.size(), 1)
	for i in then.size():
		var y := area.position.y + tall * i
		var from := then[i - 1] if i > 0 else 0.0
		var start := Vector2(area.position.x + wide * from / top, y + tall * 0.12)
		var reach := maxf(wide * (then[i] - from) / top, 8.0)
		Vao.plate(on, start, Vector2(reach, tall * 0.6), Vao.PRIMARY)
		if i < now.size():
			var was := Vector2(wide * now[i] / top, maxf(tall * 0.1, 2.0))
			on.draw_rect(Rect2(Vector2(area.position.x, y + tall * 0.78), was), BEFORE)
		if large:
			var at := Vector2(area.position.x + 10.0 + wide * then[i] / top, y + tall * 0.68)
			Vao.text(on, str(roundi(then[i])), at, 27, Vao.INK)


## One figure, as large as it fits, over what it counts.
static func figure(on: CanvasItem, area: Rect2, slot: String, figures: Dictionary) -> void:
	var row: Array = FIGURE_OF[slot]
	_figure(on, area, number(figures.get(row[0], 0.0), row[2]), row[1])


static func _figure(on: CanvasItem, area: Rect2, words: String, unit: String) -> void:
	var tall := int(minf(area.size.y * (0.62 if area.size.x > LARGE else 0.54), 140.0))
	while tall > 20 and Vao.width(words, tall) > area.size.x:
		tall -= 2
	var small := int(clampf(tall * 0.3, 20.0, 32.0))
	while small > 18 and Vao.width(unit, small) > area.size.x:
		small -= 1
	var center := HORIZONTAL_ALIGNMENT_CENTER
	# Both together sit in the middle of a large card, and high on a small one, whose
	# name may take two lines.
	var spare := area.size.y - tall * 0.74 - small * 1.3
	var share := 0.5 if area.size.x > LARGE else 0.06
	var foot := Vector2(area.get_center().x, area.position.y + spare * share + tall * 0.74)
	Vao.text(on, words, foot, tall, Vao.INK, center)
	Vao.text(on, unit, foot + Vector2(0, small * 1.3), small, Vao.BESIDE, center)


## A regulation: where it is between its ends, and a mark where the part came from.
## `read` returns `{at, home, ready}`, the first two 0..1.
static func knob(on: CanvasItem, area: Rect2, read: Callable) -> void:
	var state: Dictionary = read.call()
	var ready: bool = state["ready"]
	var radius := minf(area.size.y * 0.56, area.size.x * 0.4)
	var middle := Vector2(area.get_center().x, area.position.y + radius * 1.06)
	var from := PI * 0.85
	var sweep := PI * 1.3
	var thick := radius * 0.17
	on.draw_arc(middle, radius * 0.9, from, from + sweep, 48, Color(Vao.INK, 0.18), thick, true)
	if not ready:
		_lock(on, middle, radius * 0.42)
		return
	var home := from + sweep * float(state["home"])
	var turn := from + sweep * float(state["at"])
	if absf(turn - home) > 0.01:
		var ends := Vector2(minf(home, turn), maxf(home, turn))
		on.draw_arc(middle, radius * 0.9, ends.x, ends.y, 48, Vao.PRIMARY, thick, true)
	var mark := Vector2.from_angle(home)
	on.draw_line(middle + mark * radius * 0.76, middle + mark * radius * 1.04, Vao.INK, 3.0, true)
	var hand := Vector2.from_angle(turn)
	on.draw_line(middle, middle + hand * radius * 0.86, Vao.INK, radius * 0.085, true)
	on.draw_circle(middle, radius * 0.14, Vao.INK, true, -1.0, true)


static func _lock(on: CanvasItem, middle: Vector2, half: float) -> void:
	var tone := Vao.MUTED
	on.draw_arc(middle - Vector2(0, half * 0.25), half * 0.5, PI, TAU, 24, tone, half * 0.2, true)
	var box := Vector2(half * 1.5, half * 1.1)
	on.draw_rect(Rect2(middle - Vector2(box.x * 0.5, half * 0.25), box), tone)


## No colour of its own: a stroke across the chip.
static func bare(on: CanvasItem, area: Rect2) -> void:
	var middle := area.get_center()
	var half := Vector2(area.size.y * 0.22, -area.size.y * 0.42)
	on.draw_line(middle - half, middle + half, Vao.BESIDE, 5.0, true)
