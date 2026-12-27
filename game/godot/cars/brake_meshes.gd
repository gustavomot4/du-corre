# The brakes of the shop, drawn by code for the size of the wheel they sit in: discs that
# turn with it and calipers that do not. They face +X, centred on the axle, for a wheel on
# the right; `side` -1 is for the left.
extends RefCounted

const Shapes := preload("res://cars/shapes.gd")
const Lettering := preload("res://cars/lettering.gd")

const AROUND := 56
## Radius of the hole of the tyre everything here was drawn for.
const RIM := 0.192
## Radius of each disc, front and rear, and how thick it is. The front face is at FACE.
const FACE := 0.002
const DISCS := {
	"pads": [0.134, 0.134, 0.012],
	"vented-discs": [0.146, 0.138, 0.024],
	"race-kit": [0.152, 0.134, 0.028],
}
const HAT := 0.058
## Half of the arc each caliper covers.
const FLOATING := 0.36
const RACING := 0.50
const BRONZE := Color("b98a3c")
## What a caliper is sold in, when nobody chose a colour for it.
const PAINTS := {"race-kit": Color("d3201c")}
const MAKER := "PARA-TUDO"

static var _made := {}


## Whether a style changes what can be seen at an end of the car.
static func has_look(style: String, front: bool) -> bool:
	return DISCS.has(style) or style == "hydraulic-handbrake" and not front


## The disc; null leaves the original.
static func disc(style: String, front: bool, rim: float) -> ArrayMesh:
	if not DISCS.has(style):
		return null
	var key := "disc %s %s %.4f" % [style, front, rim]
	if not _made.has(key):
		_made[key] = _build_disc(style, front, rim / RIM)
	return _made[key]


## The caliper, whose first surface takes the colour the player picked. `at` is the side of
## the axle it is on: -1 is towards the front of the car.
static func caliper(style: String, front: bool, rim: float, side: float, at: float) -> ArrayMesh:
	if not has_look(style, front):
		return null
	var key := "caliper %s %s %.4f %s %s" % [style, front, rim, side, at]
	if not _made.has(key):
		_made[key] = _turned(_build_caliper(style, front, rim / RIM, at * side), side)
	return _made[key]


## What holds the wheel, only in sight without it.
static func hub() -> ArrayMesh:
	if not _made.has("hub"):
		var metal := Shapes.start()
		var bright := Shapes.start()
		var rows := [[0.050, FACE - 0.004], [0.050, 0.010], [0.046, 0.014], [0.032, 0.014]]
		rows.append_array([[0.030, 0.034], [0.024, 0.038], [0.0, 0.039]])
		Shapes.lathe(metal, rows, 40, false)
		for i in 4:
			var bolt := Vector2.from_angle(TAU * (i + 0.5) / 4.0) * 0.040
			Shapes.stud(bright, bolt, 0.0052, 0.010, 0.040)
		var mesh := ArrayMesh.new()
		Shapes.add(mesh, metal, Shapes.metal(Color("5b5d60"), 0.5, 0.7))
		Shapes.add(mesh, bright, Shapes.metal(Color("c9cdd2"), 0.25, 0.9))
		_made["hub"] = mesh
	return _made["hub"]


# Around to the other side of the car, where the wheel looks the other way.
static func _turned(mesh: ArrayMesh, side: float) -> ArrayMesh:
	if side > 0.0:
		return mesh
	var turn := Transform3D(Basis(Vector3.UP, PI), Vector3.ZERO)
	var out := ArrayMesh.new()
	for i in mesh.get_surface_count():
		var arrays := mesh.surface_get_arrays(i)
		for what: int in [Mesh.ARRAY_VERTEX, Mesh.ARRAY_NORMAL]:
			arrays[what] = turn * (arrays[what] as PackedVector3Array)
		out.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
		out.surface_set_material(i, mesh.surface_get_material(i))
	return out


# --- Discs


static func _build_disc(style: String, front: bool, share: float) -> ArrayMesh:
	var radius: float = DISCS[style][0 if front else 1] * share
	var thick: float = DISCS[style][2]
	var iron := Shapes.start()
	var dark := Shapes.start()
	var hat := Shapes.start()
	var mesh := ArrayMesh.new()
	var back := FACE - thick
	var inner := HAT + 0.012
	if style == "pads":
		_plate(iron, radius, inner, back, FACE)
	else:
		# Two plates with the air going out between them.
		var gap := thick * 0.28
		_plate(iron, radius, inner, FACE - (thick - gap) * 0.5, FACE)
		_plate(iron, radius, inner, back, back + (thick - gap) * 0.5)
		var deep := radius - 0.010
		Shapes.lathe(dark, [[deep, back], [deep, FACE]], AROUND, false)
		for i in 44:
			var way := TAU * i / 44.0
			var stations := [[deep - 0.004, 0.0020, 0.0, way], [radius - 0.001, 0.0020, 0.0, way]]
			for station: Array in stations:
				station[2] = FACE - (thick - gap) * 0.5
			Shapes.spoke(iron, stations, gap)
	_holes(dark, style, radius, inner)
	var bell := [[inner + 0.003, FACE - 0.004], [inner + 0.001, FACE + 0.004]]
	bell.append_array([[HAT, FACE + 0.006], [HAT - 0.004, 0.012], [0.026, 0.012], [0.024, 0.008]])
	Shapes.lathe(hat, bell, 48, false)
	Shapes.add(mesh, iron, Shapes.metal(Color("b4b7bb"), 0.26, 0.92))
	Shapes.add(mesh, dark, Shapes.metal(Color("0c0c0d"), 0.8, 0.2))
	var is_racing := style == "race-kit"
	var bell_paint := Shapes.metal(Color("17181a"), 0.45, 0.4)
	Shapes.add(mesh, hat, bell_paint if is_racing else Shapes.metal(Color("6b6d70"), 0.5, 0.7))
	if is_racing:
		var pins := Shapes.start()
		for i in 10:
			var at := Vector2.from_angle(TAU * i / 10.0) * (inner - 0.004)
			Shapes.stud(pins, at, 0.0062, FACE, FACE + 0.0085)
		Shapes.add(mesh, pins, Shapes.metal(BRONZE, 0.25, 0.9))
	if style == "pads":
		_scorch(mesh, radius, inner)
	return mesh


static func _plate(iron: SurfaceTool, radius: float, inner: float, back: float, top: float) -> void:
	const EDGE := 0.0012
	var rows := [[inner, back], [radius - EDGE, back], [radius, back + EDGE], [radius, top - EDGE]]
	rows.append_array([[radius - EDGE, top], [inner, top]])
	Shapes.lathe(iron, rows, AROUND, false)


# Flush with the face: from this far a hole is only its colour.
static func _holes(dark: SurfaceTool, style: String, radius: float, inner: float) -> void:
	const PROUD := 0.0004
	if style == "vented-discs":
		for i in 14:
			for k in 3:
				var way := TAU * (i + k * 0.30) / 14.0
				var at := Vector2.from_angle(way) * lerpf(inner, radius, 0.22 + k * 0.28)
				Shapes.stud(dark, at, 0.0058, FACE - 0.002, FACE + PROUD)
	elif style == "race-kit":
		for i in 10:
			var way := TAU * i / 10.0
			var stations := []
			for k in 5:
				var step := k / 4.0
				var out := lerpf(inner + 0.010, radius - 0.006, step)
				stations.append([out, 0.0021, FACE + PROUD, way + 0.42 * step * step])
			Shapes.spoke(dark, stations, 0.001)


# The colours that steel takes when it gets as hot as a racing pad asks for.
static func _scorch(mesh: ArrayMesh, radius: float, inner: float) -> void:
	var tones := [["8f7a55", 0.10, 0.30], ["a8693a", 0.30, 0.46], ["6d4a78", 0.46, 0.62]]
	tones.append_array([["3f5a96", 0.62, 0.80], ["7b8ea3", 0.80, 0.92]])
	for tone: Array in tones:
		var ring := Shapes.start()
		var from := lerpf(inner, radius, tone[2])
		var to := lerpf(inner, radius, tone[1])
		Shapes.lathe(ring, [[from, FACE + 0.0004], [to, FACE + 0.0004]], AROUND, false)
		Shapes.add(mesh, ring, Shapes.metal(Color(tone[0]), 0.3, 0.85))


# --- Calipers


static func _build_caliper(style: String, front: bool, share: float, at: float) -> ArrayMesh:
	var middle := PI if at < 0.0 else 0.0
	var paint: Color = PAINTS.get(style, Color("8d9094"))
	var mesh := ArrayMesh.new()
	var is_racing := style == "race-kit"
	if DISCS.has(style):
		var size: Array = DISCS[style]
		var radius: float = size[0 if front else 1] * share
		if is_racing:
			_racing(mesh, radius, size[2], share, middle, front)
		else:
			var pads := Color("ff6a00") if style == "pads" else Color("2a2a2c")
			_floating(mesh, radius, size[2], share, middle, pads, style == "pads")
	else:
		# The factory one, and another that only the lever moves.
		var own := RIM * 0.7 * share
		_floating(mesh, own, 0.012, share, middle, Color("2a2a2c"), false)
		var second := ArrayMesh.new()
		_racing(second, own, 0.012, share, middle + PI, false, 0.30)
		for i in second.get_surface_count():
			mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, second.surface_get_arrays(i))
			var own_paint := second.surface_get_material(i) if i > 0 else null
			if own_paint == null:
				own_paint = Shapes.metal(Color("1f5fd0"), 0.3, 0.5)
			mesh.surface_set_material(mesh.get_surface_count() - 1, own_paint)
	mesh.surface_set_material(0, Shapes.metal(paint, 0.38, 0.35 if is_racing else 0.7))
	return mesh


# One piston behind and a claw in front, as most cars have.
static func _floating(
	mesh: ArrayMesh,
	radius: float,
	thick: float,
	share: float,
	middle: float,
	pads: Color,
	is_proud: bool
) -> void:
	var top := minf(radius + 0.016, (RIM - 0.020) * share)
	var low := radius - 0.046
	var front := FACE + 0.024
	var back := FACE - thick - 0.034
	var iron := Shapes.start()
	var claw := [[FACE + 0.009, low], [front - 0.004, low], [front, low + 0.005]]
	claw.append_array([[front, top - 0.007], [front - 0.006, top], [FACE + 0.009, top]])
	# The claw is open in the middle, where the pad can be seen.
	arc(iron, claw, middle - FLOATING, middle - FLOATING * 0.34)
	arc(iron, claw, middle + FLOATING * 0.34, middle + FLOATING)
	var over := [[back, top - 0.012], [front - 0.001, top - 0.012], [front - 0.001, top - 0.004]]
	over.append_array([[front - 0.006, top], [back + 0.006, top], [back, top - 0.005]])
	arc(iron, over, middle - FLOATING * 0.98, middle + FLOATING * 0.98)
	var rear := [[back, low], [FACE - thick - 0.010, low], [FACE - thick - 0.010, top - 0.004]]
	rear.append([back, top - 0.004])
	arc(iron, rear, middle - FLOATING * 0.8, middle + FLOATING * 0.8)
	Shapes.add(mesh, iron, null)
	var lining := Shapes.start()
	var reach := FLOATING * (1.26 if is_proud else 0.86)
	var foot := low - (0.004 if is_proud else -0.004)
	_pads(lining, radius, thick, foot, middle, reach)
	Shapes.add(mesh, lining, Shapes.metal(pads, 0.75, 0.0))
	var steel := Shapes.start()
	for way: float in [-1.0, 1.0]:
		var bolt := Vector2.from_angle(middle + way * FLOATING * 0.72) * ((low + top) * 0.5)
		Shapes.stud(steel, bolt, 0.0062, front - 0.002, front + 0.004)
	Shapes.add(mesh, steel, Shapes.metal(Color("c9cdd2"), 0.25, 0.9))


static func _pads(
	lining: SurfaceTool, radius: float, thick: float, foot: float, middle: float, reach: float
) -> void:
	var near := [[FACE + 0.0008, foot], [FACE + 0.0085, foot], [FACE + 0.0085, radius - 0.002]]
	near.append([FACE + 0.0008, radius - 0.002])
	arc(lining, near, middle - reach, middle + reach)
	var far := []
	for corner: Array in near:
		far.append([2.0 * FACE - thick - corner[0], corner[1]])
	arc(lining, far, middle - reach, middle + reach)


# Pistons on both sides and a window over the pads: four of them in front, two behind.
static func _racing(
	mesh: ArrayMesh,
	radius: float,
	thick: float,
	share: float,
	middle: float,
	front: bool,
	narrow := 0.0
) -> void:
	var half := narrow if narrow > 0.0 else RACING if front else RACING * 0.72
	var top := minf(radius + 0.020, (RIM - 0.018) * share)
	var low := radius - (0.056 if front else 0.044)
	var out := FACE + 0.024
	var back := FACE - thick - 0.022
	var body := Shapes.start()
	for side: Array in [[FACE + 0.009, out], [FACE - thick - 0.009, back]]:
		var edge := signf(side[1] - side[0]) * 0.006
		var wall := [[side[0], low], [side[1] - edge, low], [side[1], low + 0.007]]
		wall.append_array([[side[1], top - 0.009], [side[1] - edge, top], [side[0], top]])
		arc(body, wall, middle - half, middle + half)
	var bridge := [[back + 0.004, radius + 0.003], [out - 0.004, radius + 0.003]]
	bridge.append_array([[out - 0.006, top], [back + 0.006, top]])
	for piece: Vector2 in [Vector2(-1.0, -0.74), Vector2(-0.10, 0.10), Vector2(0.74, 1.0)]:
		arc(body, bridge, middle + half * piece.x, middle + half * piece.y)
	Shapes.add(mesh, body, null)
	var lining := Shapes.start()
	_pads(lining, radius, thick, low + 0.006, middle, half * 0.70)
	Shapes.add(mesh, lining, Shapes.metal(Color("26272a"), 0.8, 0.0))
	var steel := Shapes.start()
	var level := (low + top) * 0.5
	for way: float in [-0.9, 0.9]:
		var bolt := Vector2.from_angle(middle + way * half) * (level + 0.004)
		Shapes.stud(steel, bolt, 0.0050, out - 0.002, out + 0.003)
	Shapes.add(mesh, steel, Shapes.metal(Color("c9cdd2"), 0.22, 0.95))
	if narrow > 0.0:
		return
	var tall := (top - low) * (0.25 if front else 0.22)
	var ink := Shapes.metal(Color("f6f4ee"), 0.6, 0.0)
	Lettering.write(mesh, MAKER, tall, level, out + 0.0005, middle, 1, ink)


## A bar with this section, a closed line of [x, radius], bent around the axle.
static func arc(tool: SurfaceTool, section: Array, from: float, to: float) -> void:
	var steps := maxi(ceili(absf(to - from) / 0.10), 1)
	var core := Vector2.ZERO
	for corner: Array in section:
		core += Vector2(corner[0], corner[1]) / section.size()
	var put := func(corner: Array, angle: float) -> Vector3:
		return Vector3(corner[0], sin(angle) * corner[1], cos(angle) * corner[1])
	for i in section.size():
		var a: Array = section[i]
		var b: Array = section[(i + 1) % section.size()]
		var out := Vector2(b[1] - a[1], a[0] - b[0]).normalized()
		if out.dot(Vector2(a[0] + b[0], a[1] + b[1]) * 0.5 - core) < 0.0:
			out = -out
		for k in steps:
			var near := lerpf(from, to, float(k) / steps)
			var far := lerpf(from, to, float(k + 1) / steps)
			var corners := [
				put.call(a, near), put.call(b, near), put.call(b, far), put.call(a, far)
			]
			var ways := []
			for angle: float in [near, near, far, far]:
				ways.append(Vector3(out.x, sin(angle) * out.y, cos(angle) * out.y))
			Shapes.quad(tool, corners, ways)
	for end: Array in [[from, -1.0], [to, 1.0]]:
		var ring := PackedVector3Array()
		for corner: Array in section:
			ring.append(put.call(corner, end[0]))
		var way: Vector3 = Vector3(0, cos(end[0]), -sin(end[0])) * float(end[1])
		Shapes.cap(tool, ring, way * signf(to - from))
