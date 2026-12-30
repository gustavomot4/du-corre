# Builds the planes of the airport in metres, over the ground, facing -Z, with the wheels
# they turn around at the origin: the plane of the airlines, a turboprop and a small jet.
# COLOR.r says what a face is, in tenths, as plane.gdshader reads it; the livery, the
# windows and the doors are drawn there from the place on the plane. UV.x goes around the
# fuselage, from the belly, and UV2 opens the lamps towards the camera.
extends RefCounted

const JET := 0
const PROP := 1
const SMALL := 2
## What a face is, in tenths of COLOR.r.
const BODY := 0.0
const WING := 0.1
const NACELLE := 0.2
const FIN := 0.3
const GEAR := 0.4
const LAMP := 0.5
const DARK := 0.6
const PROPELLER := 0.7

## How each one is: the nose and the tail from the wheels, the radius and the middle of
## the fuselage, the wing (z of its root, chords, half span, sweep, height, rise), the
## tail (z, chord, height) and its small wing, and the engines.
const SHAPES := [
	{
		"nose": -17.7,
		"tail": 19.9,
		"radius": 1.98,
		"middle": 3.72,
		"cone": 6.2,
		"taper": 11.5,
		"wing": [-6.4, 6.6, 1.5, 17.0, 8.4, 2.75, 1.5],
		"sharklet": 2.3,
		"fin": [12.6, 5.7, 2.1, 6.3, 4.6],
		"plate": [14.6, 3.5, 1.3, 6.2, 2.9, 4.5],
		"engines": [5.75, -9.6, 4.6, 1.18, 1.95],
		"wheels": [3.8, 0.57, -12.64, 0.38],
	},
	{
		"nose": -11.0,
		"tail": 14.6,
		"radius": 1.43,
		"middle": 2.15,
		"cone": 4.4,
		"taper": 9.0,
		"wing": [-1.9, 2.6, 1.5, 13.4, 0.5, 3.45, 0.35],
		"sharklet": 0.0,
		"fin": [9.4, 4.2, 2.4, 4.9, 2.6],
		"plate": [12.4, 2.2, 1.4, 3.7, 0.7, 7.95],
		"engines": [4.05, -4.6, 4.4, 0.62, 3.05],
		"wheels": [2.05, 0.42, -9.6, 0.30],
	},
	{
		"nose": -8.2,
		"tail": 7.4,
		"radius": 0.92,
		"middle": 1.75,
		"cone": 3.0,
		"taper": 5.2,
		"wing": [-2.2, 2.9, 0.9, 7.6, 2.5, 1.15, 0.5],
		"sharklet": 0.7,
		"fin": [3.6, 3.0, 1.4, 2.7, 2.2],
		"plate": [5.9, 1.7, 0.8, 2.6, 1.0, 5.1],
		"engines": [1.75, 1.3, 2.7, 0.52, 2.2],
		"wheels": [1.4, 0.30, -5.9, 0.22],
	},
]
const SIDES := [22, 10]
const RINGS := [9, 4]


## One plane; `far` has a tenth of the faces.
static func build(kind: int, far: bool) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var s: Dictionary = SHAPES[kind]
	_body(tool, s, far)
	for side: float in [-1.0, 1.0]:
		_wing(tool, s, side, far)
		_engine(tool, s, side, kind, far)
		_plate(tool, s, side)
	_fin(tool, s)
	if not far:
		_wheels(tool, s)
	_lamps(tool, s)
	tool.index()
	return tool.commit()


static func _body(tool: SurfaceTool, s: Dictionary, far: bool) -> void:
	var r: float = s["radius"]
	var nose: float = s["nose"]
	var tail: float = s["tail"]
	var middle: float = s["middle"]
	var n: int = RINGS[int(far)]
	# Each ring: z, height of its middle, radius.
	var rings: Array[Vector3] = [Vector3(nose, middle - r * 0.30, 0.0)]
	for i in range(1, n + 1):
		var t := float(i) / n
		var full := sqrt(1.0 - pow(1.0 - t, 2.1))
		var z := nose + float(s["cone"]) * t * t
		rings.append(Vector3(z, middle - r * 0.30 * pow(1.0 - t, 1.6), r * full))
	for i in n + 1:
		var t := float(i) / n
		var z := lerpf(tail - float(s["taper"]), tail, t)
		var thin := lerpf(1.0, 0.13, t * t * (1.6 - 0.6 * t))
		rings.append(Vector3(z, middle + r * (1.0 - thin) * 0.72, r * thin))
	var sides: int = SIDES[int(far)]
	for i in rings.size() - 1:
		var a := rings[i]
		var b := rings[i + 1]
		for k in sides:
			var quad: Array[Vector3] = []
			var out: Array[Vector3] = []
			var uv: Array[Vector2] = []
			var slope := (a.z - b.z) / maxf(b.x - a.x, 0.01)
			for pick: Vector2i in [
				Vector2i(0, k), Vector2i(1, k), Vector2i(1, k + 1), Vector2i(0, k + 1)
			]:
				var ring := a if pick.x == 0 else b
				var turn := TAU * pick.y / sides
				var way := Vector3(sin(turn), -cos(turn), 0.0)
				quad.append(Vector3(0, ring.y, ring.x) + way * ring.z)
				out.append((way + Vector3(0, 0, slope)).normalized())
				uv.append(Vector2(float(pick.y) / sides, ring.x))
			_quad(tool, quad, out, uv, BODY)


## A thin wing between two chords: [front, middle of its thickness, chord, thickness].
static func _blade(
	tool: SurfaceTool, a: Array, b: Array, across: Vector3, part: float, close: bool
) -> void:
	# The outline of a section, from the front over the top and back under it.
	const SECTION: Array[Vector2] = [
		Vector2(0.0, 0.0),
		Vector2(0.10, 0.42),
		Vector2(0.38, 0.52),
		Vector2(1.0, 0.0),
		Vector2(0.45, -0.36),
		Vector2(0.10, -0.34)
	]
	var up := across.cross(Vector3.BACK).normalized()
	if up.y < -0.01 or (absf(up.y) < 0.01 and up.x < 0.0):
		up = -up
	var at := func(end: Array, k: int) -> Vector3:
		var q := SECTION[k % SECTION.size()]
		var front: Vector3 = end[0]
		return front + Vector3(0, 0, q.x * float(end[1])) + up * q.y * float(end[2])
	for k in SECTION.size():
		var quad: Array[Vector3] = [
			at.call(a, k), at.call(a, k + 1), at.call(b, k + 1), at.call(b, k)
		]
		var out := (quad[1] - quad[0]).cross(quad[3] - quad[0])
		var middle := SECTION[k] + SECTION[(k + 1) % SECTION.size()]
		var away := up * (1.0 if middle.y > 0.0 else -1.0)
		if out.dot(away) < 0.0:
			out = -out
		out = out.normalized()
		_quad(tool, quad, [out, out, out, out], [], part)
	if close:
		var points: Array[Vector3] = []
		for k in SECTION.size():
			points.append(at.call(b, k))
		for k in range(1, points.size() - 1):
			_triangle(tool, [points[0], points[k], points[k + 1]], across, part)


static func _wing(tool: SurfaceTool, s: Dictionary, side: float, far: bool) -> void:
	var w: Array = s["wing"]
	var span: float = w[3]
	var place := func(t: float) -> Vector3:
		return Vector3(side * span * t, w[5] + w[6] * t, w[0] + w[4] * t)
	var kink := 0.36
	var chord: float = lerpf(w[1], w[2], 0.50)
	var across := Vector3(side * span, w[6], 0.0).normalized()
	var root: Array = [place.call(0.0), w[1], float(w[1]) * 0.125]
	var bend: Array = [place.call(kink), chord, chord * 0.12]
	var tip: Array = [place.call(1.0), w[2], float(w[2]) * 0.11]
	_blade(tool, root, bend, across, WING, false)
	_blade(tool, bend, tip, across, WING, not s["sharklet"])
	if s["sharklet"]:
		var top: Vector3 = tip[0] + Vector3(side * 0.55, s["sharklet"], 1.5)
		_blade(
			tool, tip, [top, float(w[2]) * 0.42, 0.06], Vector3(side * 0.24, 0.97, 0.0), FIN, true
		)
	if far or span < 10.0:
		return
	# What covers the rails of the flaps.
	for t: float in [0.24, 0.42, 0.62]:
		var p: Vector3 = place.call(t)
		var back := lerpf(float(w[1]), float(w[2]), t * 1.1)
		_pod(tool, p + Vector3(0, -0.22, back * 0.55), 0.17, back * 0.62, WING)


static func _pod(tool: SurfaceTool, from: Vector3, radius: float, long: float, part: float) -> void:
	for k in 6:
		var a := Vector3(sin(TAU * k / 6), cos(TAU * k / 6), 0.0)
		var b := Vector3(sin(TAU * (k + 1) / 6), cos(TAU * (k + 1) / 6), 0.0)
		var wide := from + Vector3(0, 0, long * 0.35)
		var tail := from + Vector3(0, 0.1, long)
		_triangle(tool, [from, wide + a * radius, wide + b * radius], (a + b).normalized(), part)
		_triangle(tool, [tail, wide + a * radius, wide + b * radius], (a + b).normalized(), part)


static func _engine(tool: SurfaceTool, s: Dictionary, side: float, kind: int, far: bool) -> void:
	var e: Array = s["engines"]
	var middle := Vector3(side * float(e[0]), e[4], e[1])
	var long: float = e[2]
	var r: float = e[3]
	var sides := 8 if far else 18
	# From the lip to the nozzle: how far along and how wide.
	var line: Array[Vector2] = [
		Vector2(0.06, 0.80),
		Vector2(0.0, 0.92),
		Vector2(0.10, 1.0),
		Vector2(0.45, 1.0),
		Vector2(0.80, 0.80),
		Vector2(0.82, 0.55),
		Vector2(1.0, 0.36)
	]
	for i in line.size() - 1:
		var a := line[i]
		var b := line[i + 1]
		for k in sides:
			var quad: Array[Vector3] = []
			var out: Array[Vector3] = []
			for pick: Vector2i in [
				Vector2i(0, k), Vector2i(1, k), Vector2i(1, k + 1), Vector2i(0, k + 1)
			]:
				var p := a if pick.x == 0 else b
				var turn := TAU * pick.y / sides
				var way := Vector3(sin(turn), cos(turn), 0.0)
				quad.append(middle + Vector3(0, 0, p.x * long) + way * p.y * r)
				out.append(
					(
						(way * maxf(b.x - a.x, 0.02) * long + Vector3(0, 0, (a.y - b.y) * r))
						. normalized()
					)
				)
			_quad(tool, quad, out, [], NACELLE if i < 4 else DARK)
	var disc := middle + Vector3(0, 0, 0.10 * long)
	for k in sides:
		var a := Vector3(sin(TAU * k / sides), cos(TAU * k / sides), 0.0) * r * 0.86
		var b := Vector3(sin(TAU * (k + 1) / sides), cos(TAU * (k + 1) / sides), 0.0) * r * 0.86
		_triangle(tool, [disc, disc + a, disc + b], Vector3.FORWARD, DARK)
		var cone := middle + Vector3(0, 0, -0.02 * long)
		_triangle(
			tool,
			[cone, disc + a * 0.3, disc + b * 0.3],
			(a + b).normalized() + Vector3.FORWARD,
			NACELLE
		)
	if kind == PROP:
		# A disc that plane.gdshader fills with blades, still or turning.
		var hub := middle + Vector3(0, 0, -0.16)
		var half := 1.96
		var quad: Array[Vector3] = [
			hub + Vector3(-half, -half, 0),
			hub + Vector3(half, -half, 0),
			hub + Vector3(half, half, 0),
			hub + Vector3(-half, half, 0)
		]
		var uv: Array[Vector2] = [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]
		_quad(
			tool,
			quad,
			[Vector3.FORWARD, Vector3.FORWARD, Vector3.FORWARD, Vector3.FORWARD],
			uv,
			PROPELLER
		)
	# The arm that holds it.
	var inner := middle + Vector3(0, r * 0.8, long * 0.22)
	var top := Vector3(middle.x, middle.y + r + 0.5, middle.z + long * 0.75)
	var across := Vector3.UP
	if kind == SMALL:
		inner = middle + Vector3(-side * r * 0.8, 0.0, long * 0.25)
		top = middle + Vector3(-side * 1.1, -0.1, long * 0.25)
		across = Vector3(-side, 0, 0)
	_blade(tool, [inner, long * 0.7, 0.34], [top, long * 0.6, 0.34], across, NACELLE, false)


static func _plate(tool: SurfaceTool, s: Dictionary, side: float) -> void:
	var p: Array = s["plate"]
	var across := Vector3(side, 0.09, 0.0).normalized()
	_blade(
		tool,
		[Vector3(side * 0.05, p[5], p[0]), p[1], float(p[1]) * 0.10],
		[Vector3(side * float(p[3]), float(p[5]) + 0.45, float(p[0]) + float(p[4])), p[2], 0.10],
		across,
		WING,
		true
	)


static func _fin(tool: SurfaceTool, s: Dictionary) -> void:
	var f: Array = s["fin"]
	var foot := float(s["middle"]) + float(s["radius"]) * 0.80
	_blade(
		tool,
		[Vector3(0, foot, f[0]), f[1], float(f[1]) * 0.11],
		[Vector3(0, foot + float(f[3]), float(f[0]) + float(f[4])), f[2], 0.16],
		Vector3.UP,
		FIN,
		true
	)


static func _wheels(tool: SurfaceTool, s: Dictionary) -> void:
	var w: Array = s["wheels"]
	var belly := float(s["middle"]) - float(s["radius"]) * 0.7
	var small := float(w[1]) < 0.4
	var places: Array[Vector3] = []
	for side: float in [-1.0, 1.0]:
		var gap := 0.42 if not small else 0.0
		for twin: float in [-gap, gap] if gap > 0.0 else [0.0]:
			places.append(Vector3(side * float(w[0]) + twin, w[1], 0.0))
		_tube(
			tool,
			Vector3(side * float(w[0]), w[1], 0),
			Vector3(side * float(w[0]), belly + 0.5, 0.1),
			0.13
		)
	for twin: float in [-0.24, 0.24]:
		places.append(Vector3(twin, w[3], w[2]))
	_tube(tool, Vector3(0, w[3], w[2]), Vector3(0, belly + 0.3, w[2] + 0.2), 0.09)
	for p in places:
		var r: float = w[1] if p.z == 0.0 else w[3]
		var half := r * 0.34
		for k in 10:
			var a := Vector3(0, cos(TAU * k / 10), sin(TAU * k / 10))
			var b := Vector3(0, cos(TAU * (k + 1) / 10), sin(TAU * (k + 1) / 10))
			var aside := Vector3(half, 0, 0)
			var tread: Array[Vector3] = [
				p + a * r - aside, p + b * r - aside, p + b * r + aside, p + a * r + aside
			]
			_quad(tool, tread, [a, b, b, a], [], GEAR)
			for way: float in [-1.0, 1.0]:
				_triangle(
					tool,
					[p + aside * way, p + a * r + aside * way, p + b * r + aside * way],
					Vector3(way, 0, 0),
					GEAR
				)


static func _tube(tool: SurfaceTool, a: Vector3, b: Vector3, r: float) -> void:
	for k in 6:
		var m := Vector3(cos(TAU * k / 6), 0, sin(TAU * k / 6))
		var n := Vector3(cos(TAU * (k + 1) / 6), 0, sin(TAU * (k + 1) / 6))
		_quad(tool, [a + m * r, a + n * r, b + n * r, b + m * r], [m, n, n, m], [], GEAR)


# COLOR.g: 0 white at the tail, 1 red, 2 green, 3 the red one that flashes, 4 the white
# ones that flash, 5 the lamps for landing, in tenths.
static func _lamps(tool: SurfaceTool, s: Dictionary) -> void:
	var w: Array = s["wing"]
	var high: float = s["middle"]
	var r: float = s["radius"]
	var tip := Vector3(w[3], float(w[5]) + float(w[6]), float(w[0]) + float(w[4]) + 0.1)
	var left := Vector3(-tip.x, tip.y, tip.z)
	for one: Array in [
		[Vector3(0, high + r * 0.75, float(s["tail"]) + 0.05), 0.0],
		[left, 0.1],
		[tip, 0.2],
		[Vector3(0, high + r + 0.12, -0.8), 0.3],
		[Vector3(0, high - r - 0.12, 0.8), 0.3],
		[left + Vector3(0, 0, 0.5), 0.4],
		[tip + Vector3(0, 0, 0.5), 0.4],
		[
			Vector3(
				-float(w[3]) * 0.16, float(w[5]) + 0.05, float(w[0]) + float(w[4]) * 0.16 - 0.1
			),
			0.5
		],
		[
			Vector3(float(w[3]) * 0.16, float(w[5]) + 0.05, float(w[0]) + float(w[4]) * 0.16 - 0.1),
			0.5
		],
		[Vector3(0, high - r * 1.15, float((s["wheels"] as Array)[2]) - 0.25), 0.5],
	]:
		for corner: Vector2 in [
			Vector2(-1, -1),
			Vector2(1, 1),
			Vector2(1, -1),
			Vector2(-1, -1),
			Vector2(-1, 1),
			Vector2(1, 1)
		]:
			tool.set_color(Color(LAMP, one[1], 0))
			tool.set_normal(Vector3.FORWARD)
			tool.set_uv(Vector2.ZERO)
			tool.set_uv2(corner)
			tool.add_vertex(one[0])


static func _quad(tool: SurfaceTool, c: Array, out: Array, uv: Array, part: float) -> void:
	var flat: Vector3 = (c[1] - c[0]).cross(c[2] - c[0]) + (c[2] - c[0]).cross(c[3] - c[0])
	var turned := flat.dot(out[0] + out[2]) > 0.0
	for i: int in [0, 2, 1, 0, 3, 2] if turned else [0, 1, 2, 0, 2, 3]:
		tool.set_color(Color(part, 0, 0))
		tool.set_normal(out[i])
		tool.set_uv(uv[i] if not uv.is_empty() else Vector2.ZERO)
		tool.set_uv2(Vector2.ZERO)
		tool.add_vertex(c[i])


static func _triangle(tool: SurfaceTool, c: Array, out: Vector3, part: float) -> void:
	var turned: bool = (c[1] - c[0]).cross(c[2] - c[0]).dot(out) > 0.0
	for i: int in [0, 2, 1] if turned else [0, 1, 2]:
		tool.set_color(Color(part, 0, 0))
		tool.set_normal(out.normalized())
		tool.set_uv(Vector2.ZERO)
		tool.set_uv2(Vector2.ZERO)
		tool.add_vertex(c[i])
