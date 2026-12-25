# Builds the one body everybody on the sidewalks shares, in a standing pose,
# facing -Z, with every garment and bag any of them may have. people.gdshader
# hides what a person does not wear, picks the colours and moves the limbs.
#
# There are two of it, from the same rings: one for who is next to the car, with
# round limbs, fingers and a face, and a plain one for everybody further away.
extends RefCounted

## Which limb a vertex follows, in COLOR.r.
const TRUNK := 0
const LEG := 1
const ARM := 3
const HEAD := 5
## What it is made of, in COLOR.g.
const SKIN := 0
const TOP := 1
const TROUSERS := 2
const SHOE := 3
const HAIR := 4
const BAG := 5
const CANOPY := 6
const STEEL := 7
## A bottle, or the wood of a guitar.
const WARE := 8
const CAP_CLOTH := 9
const LEATHER := 10
const SCREEN := 11
const SHIRT := 12
## What only some have, in COLOR.b.
const ALWAYS := 0
const BACKPACK := 1
const LONG_HAIR := 2
const UMBRELLA := 3
const HANDBAG := 4
const SKIRT := 5
const DRINK := 6
const GUITAR := 7
const BUN := 8
const CURLS := 9
const CAP := 10
const BRIEFCASE := 11
const BOX := 12
const BLAZER := 13
const PHONE := 14
const COLLAR := 15
const PONYTAIL := 16
const SHORT_HAIR := 17
const STEPS := 32.0
const RIBS := 8
## How long a stretch of skin may be before the fine body splits it, m.
const FINE_M := 0.03
const FINE_FACE_M := 0.012

var material := ShaderMaterial.new()
var ground := ShaderMaterial.new()

var _tool := SurfaceTool.new()
var _fine := true


func _init() -> void:
	material.shader = preload("res://world/people.gdshader")
	ground.shader = preload("res://world/people_ground.gdshader")


func set_look(dark: float, wet: float) -> void:
	material.set_shader_parameter("wet", wet)
	ground.set_shader_parameter("night", dark)


## Surface 0 is the body, surface 1 the shade it leaves on the ground.
func build(fine := true) -> Mesh:
	_fine = fine
	_tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for side: float in [-1.0, 1.0]:
		_leg(side)
		_arm(side)
	_trunk()
	_head()
	_locks()
	_backpack()
	_handbag()
	_umbrella()
	_bottle()
	_guitar()
	_hairstyles()
	_cap()
	_work_things()
	_tool.index()
	_tool.generate_normals()
	_tool.set_material(material)
	var mesh := _tool.commit()
	_tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		_tool.set_uv(corner)
		_tool.set_normal(Vector3.UP)
		_tool.add_vertex(Vector3((corner.x - 0.5) * 1.1, 0.012, (corner.y - 0.5) * 1.1))
	_tool.set_material(ground)
	return _tool.commit(mesh)


func _mark(limb: int, stuff: int, option := ALWAYS) -> Color:
	return Color(limb / STEPS, stuff / STEPS, option / STEPS)


# Stretches a skin over rings of [centre, half width along `u`, along `v`].
# `square` above 1 flattens the sides. The fine body gets rounder and has rings of
# its own between these, no further apart than `finest`.
func _loft(
	given: Array, u: Vector3, v: Vector3, sides: int, mark: Color, square := 1.0, finest := FINE_M
) -> void:
	# Boxes keep their edges.
	var rings := _smooth(given, finest) if _fine and square < 3.0 else given
	if _fine:
		sides = int(sides * (2.6 if finest < FINE_M else 1.75))
	var rows: Array[PackedVector3Array] = []
	for ring: Array in rings:
		var row := PackedVector3Array()
		for i in sides + 1:
			var turn := TAU * i / sides
			var c := Vector2(cos(turn), sin(turn))
			c = Vector2(
				signf(c.x) * pow(absf(c.x), 1.0 / square), signf(c.y) * pow(absf(c.y), 1.0 / square)
			)
			var at: Vector3 = ring[0] + u * c.x * ring[1] + v * c.y * ring[2]
			row.append(_sculpted(at) if finest == FINE_FACE_M and _fine else at)
		rows.append(row)
	_tool.set_color(mark)
	for r in rows.size() - 1:
		for i in sides:
			_face(rows[r][i], rows[r + 1][i], rows[r + 1][i + 1], rows[r][i + 1])
	for cap: int in [0, rows.size() - 1]:
		var middle: Vector3 = rings[cap][0]
		for i in sides:
			if cap == 0:
				_triangle(middle, rows[cap][i + 1], rows[cap][i])
			else:
				_triangle(middle, rows[cap][i], rows[cap][i + 1])


# Rings on a smooth curve through the given ones, closer where those are far apart.
func _smooth(given: Array, finest: float) -> Array:
	var points: Array[Vector3] = []
	var sizes: Array[Vector3] = []
	for ring: Array in given:
		points.append(ring[0])
		sizes.append(Vector3(ring[1], ring[2], 0))
	var last := given.size() - 1
	var gaps := PackedFloat32Array()
	for i in last:
		var step := (points[i + 1] - points[i]).length() + (sizes[i + 1] - sizes[i]).length()
		gaps.append(maxf(step, 1e-5))
	var out := []
	for i in last:
		var pieces := clampi(ceili(gaps[i] / finest), 1, 5)
		for k in pieces:
			var t := float(k) / pieces
			var size := _between(sizes, gaps, i, t)
			out.append([_between(points, gaps, i, t), maxf(size.x, 0.0), maxf(size.y, 0.0)])
	out.append(given[last])
	return out


# The curve `t` of the way from one of `of` to the next.
func _between(of: Array[Vector3], gaps: PackedFloat32Array, i: int, t: float) -> Vector3:
	var slopes: Array[Vector3] = []
	for k: int in [i, i + 1]:
		var before := (of[k] - of[maxi(k - 1, 0)]) / gaps[maxi(k - 1, 0)]
		var after := (of[mini(k + 1, gaps.size())] - of[k]) / gaps[mini(k, gaps.size() - 1)]
		if k == 0:
			before = after
		elif k == gaps.size():
			after = before
		var left := gaps[maxi(k - 1, 0)]
		var right := gaps[mini(k, gaps.size() - 1)]
		# The longer side says more, or a hem would swell.
		slopes.append((before * left + after * right) / (left + right) * gaps[i])
	return of[i].cubic_interpolate(
		of[i + 1], of[i + 1] - slopes[0] * 2.0, of[i] + slopes[1] * 2.0, t
	)


# Turns the egg of a head into a face: how far each place comes out or sinks in.
func _sculpted(at: Vector3) -> Vector3:
	if at.z > -0.02:
		return at
	var out := 0.0
	for one: Array in [
		# Where, how wide and tall, how far out: sockets, brow, cheeks, mouth, the
		# hollow under it and the chin.
		[0.030, 1.630, 0.015, 0.010, -0.0085],
		[0.026, 1.652, 0.022, 0.007, 0.0045],
		[0.046, 1.603, 0.016, 0.013, 0.0045],
		[0.050, 1.572, 0.014, 0.016, -0.003],
		[0.0, 1.553, 0.021, 0.0085, 0.0065],
		[0.0, 1.537, 0.018, 0.006, -0.0035],
		[0.0, 1.519, 0.017, 0.010, 0.006],
	]:
		var away := Vector2((absf(at.x) - one[0]) / one[2], (at.y - one[1]) / one[3])
		out += one[4] * exp(-away.length_squared())
	return at + Vector3(at.x * 0.6, 0, at.z).normalized() * out


func _face(a: Vector3, b: Vector3, c: Vector3, d: Vector3) -> void:
	_triangle(a, c, b)
	_triangle(a, d, c)


func _triangle(a: Vector3, b: Vector3, c: Vector3) -> void:
	for p: Vector3 in [a, b, c]:
		_tool.add_vertex(p)


# Upright rings given as [height, half width, half depth, x, z].
func _column(rings: Array, sides: int, mark: Color, square := 1.0, finest := FINE_M) -> void:
	var out := []
	for r: Array in rings:
		var x: float = r[3] if r.size() > 3 else 0.0
		var z: float = r[4] if r.size() > 4 else 0.0
		out.append([Vector3(x, r[0], z), r[1], r[2]])
	_loft(out, Vector3.RIGHT, Vector3.BACK, sides, mark, square, finest)


func _leg(side: float) -> void:
	var limb := LEG if side < 0.0 else LEG + 1
	var x := side * 0.092
	_column(
		[
			[0.065, 0.058, 0.066, x, 0.012],
			[0.13, 0.060, 0.068, x, 0.010],
			[0.30, 0.066, 0.074, x, 0.012],
			[0.40, 0.065, 0.072, x, 0.006],
			[0.47, 0.065, 0.071, x, -0.004],
			[0.496, 0.066, 0.072, x, -0.006],
			[0.504, 0.066, 0.072, x, -0.006],
			[0.56, 0.070, 0.077, x, -0.004],
			[0.68, 0.081, 0.090, x],
			[0.80, 0.090, 0.105, x * 0.96, 0.006],
			[0.86, 0.086, 0.110, x * 0.92, 0.009],
			[0.93, 0.074, 0.098, x * 0.88, 0.006],
		],
		10,
		_mark(limb, TROUSERS)
	)
	# The shoe runs from the heel to the toe.
	var shoe := []
	for r: Array in [
		[0.085, 0.030, 0.034, 0.046],
		[0.070, 0.041, 0.046, 0.050],
		[0.0, 0.043, 0.052, 0.052],
		[-0.07, 0.048, 0.040, 0.040],
		[-0.13, 0.049, 0.031, 0.031],
		[-0.17, 0.040, 0.026, 0.027],
		[-0.187, 0.022, 0.016, 0.022],
	]:
		shoe.append([Vector3(x * 1.06, r[3], r[0]), r[1], r[2]])
	_loft(shoe, Vector3.RIGHT, Vector3.DOWN, 8, _mark(limb, SHOE), 1.5)


func _arm(side: float) -> void:
	var limb := ARM if side < 0.0 else ARM + 1
	var x := side * 0.194
	_column(
		[
			[0.885, 0.030, 0.034, x * 1.10, -0.004],
			[0.96, 0.036, 0.039, x * 1.10],
			[1.06, 0.042, 0.044, x * 1.09, 0.004],
			[1.12, 0.043, 0.046, x * 1.08, 0.006],
			[1.186, 0.046, 0.049, x * 1.06, 0.004],
			[1.194, 0.046, 0.049, x * 1.06, 0.004],
			[1.28, 0.052, 0.056, x * 1.02],
			[1.36, 0.051, 0.059, x * 0.93, 0.004],
			[1.408, 0.039, 0.049, x * 0.81, 0.008],
			[1.432, 0.016, 0.026, x * 0.66, 0.010],
		],
		8,
		_mark(limb, TOP)
	)
	if _fine:
		_hand(side, x, _mark(limb, SKIN))
		return
	_column(
		[
			[0.775, 0.010, 0.020, x * 1.08, -0.016],
			[0.800, 0.017, 0.036, x * 1.09, -0.014],
			[0.845, 0.020, 0.042, x * 1.10, -0.010],
			[0.895, 0.021, 0.027, x * 1.10, -0.004],
		],
		8,
		_mark(limb, SKIN)
	)


# At rest beside the thigh, the fingers a little closed.
func _hand(side: float, x: float, mark: Color) -> void:
	_column(
		[
			[0.806, 0.011, 0.034, x * 1.07, -0.012],
			[0.822, 0.014, 0.040, x * 1.08, -0.012],
			[0.850, 0.017, 0.041, x * 1.10, -0.011],
			[0.880, 0.019, 0.031, x * 1.10, -0.007],
			[0.905, 0.022, 0.026, x * 1.10, -0.004],
		],
		7,
		mark
	)
	for finger: Array in [
		[-0.041, 0.060, 0.0088],
		[-0.021, 0.070, 0.0092],
		[-0.001, 0.066, 0.0090],
		[0.018, 0.052, 0.0080]
	]:
		var long: float = finger[1]
		var thick: float = finger[2]
		var bent := []
		for step: Array in [
			[-0.10, 0.0, 1.0], [0.45, 0.10, 1.0], [0.85, 0.30, 0.86], [1.0, 0.42, 0.45]
		]:
			var at := Vector3(
				x * 1.075 - side * long * step[1],
				0.818 - long * step[0],
				finger[0] * (1.0 - 0.1 * step[0])
			)
			bent.append([at, thick * step[2], thick * step[2]])
		_loft(bent, Vector3.RIGHT, Vector3.FORWARD, 4, mark)
	_loft(
		[
			[Vector3(x * 1.07, 0.880, -0.028), 0.010, 0.012],
			[Vector3(x * 1.02, 0.852, -0.047), 0.010, 0.011],
			[Vector3(x * 0.98, 0.826, -0.055), 0.009, 0.009],
			[Vector3(x * 0.96, 0.808, -0.055), 0.004, 0.005],
		],
		Vector3.RIGHT,
		Vector3.BACK,
		5,
		mark
	)


func _trunk() -> void:
	_column(
		[
			[0.775, 0.030, 0.055, 0.0, 0.004],
			[0.80, 0.085, 0.085, 0.0, 0.006],
			[0.86, 0.150, 0.110, 0.0, 0.008],
			[0.91, 0.158, 0.117, 0.0, 0.006],
			[0.98, 0.150, 0.110],
		],
		14,
		_mark(TRUNK, TROUSERS),
		1.15
	)
	_column(
		[
			[0.848, 0.176, 0.132, 0.0, 0.006],
			[0.853, 0.186, 0.142, 0.0, 0.006],
			[0.92, 0.180, 0.137, 0.0, 0.005],
			[0.98, 0.163, 0.122],
			[1.05, 0.147, 0.108, 0.0, -0.002],
			[1.15, 0.151, 0.111, 0.0, -0.004],
			[1.26, 0.169, 0.120, 0.0, -0.002],
			[1.35, 0.173, 0.114, 0.0, 0.006],
			[1.405, 0.150, 0.099, 0.0, 0.012],
			[1.440, 0.112, 0.085, 0.0, 0.012],
			[1.462, 0.080, 0.075, 0.0, 0.008],
			[1.472, 0.069, 0.069, 0.0, 0.006],
			[1.468, 0.061, 0.062, 0.0, 0.006],
		],
		14,
		_mark(TRUNK, TOP),
		1.12
	)
	_column(
		[
			[0.50, 0.205, 0.215],
			[0.51, 0.215, 0.225],
			[0.66, 0.196, 0.186],
			[0.82, 0.184, 0.142],
			[0.98, 0.166, 0.120],
		],
		14,
		_mark(TRUNK, TROUSERS, SKIRT)
	)


func _head() -> void:
	_column(
		[
			[1.425, 0.080, 0.070, 0.0, 0.010],
			[1.458, 0.060, 0.061, 0.0, 0.007],
			[1.50, 0.051, 0.054, 0.0, 0.002],
			[1.54, 0.050, 0.056, 0.0, 0.004],
		],
		10,
		_mark(TRUNK, SKIN)
	)
	_column(
		[
			[1.503, 0.012, 0.018, 0.0, -0.066],
			[1.508, 0.028, 0.034, 0.0, -0.056],
			[1.530, 0.050, 0.062, 0.0, -0.030],
			[1.560, 0.062, 0.078, 0.0, -0.016],
			[1.595, 0.070, 0.088, 0.0, -0.008],
			[1.635, 0.074, 0.094, 0.0, -0.002],
			[1.675, 0.072, 0.092, 0.0, 0.002],
			[1.705, 0.058, 0.074, 0.0, 0.006],
			[1.722, 0.030, 0.040, 0.0, 0.008],
		],
		14,
		_mark(HEAD, SKIN),
		1.0,
		FINE_FACE_M
	)
	# The nose.
	_loft(
		[
			[Vector3(0, 1.645, -0.088), 0.006, 0.006],
			[Vector3(0, 1.625, -0.095), 0.007, 0.008],
			[Vector3(0, 1.598, -0.106), 0.011, 0.012],
			[Vector3(0, 1.586, -0.104), 0.0155, 0.010],
			[Vector3(0, 1.578, -0.092), 0.010, 0.005],
		],
		Vector3.RIGHT,
		Vector3.FORWARD,
		6,
		_mark(HEAD, SKIN)
	)
	for side: float in [-1.0, 1.0]:
		_loft(
			[
				[Vector3(side * 0.069, 1.575, 0.000), 0.004, 0.008],
				[Vector3(side * 0.078, 1.600, 0.004), 0.007, 0.016],
				[Vector3(side * 0.082, 1.622, 0.008), 0.007, 0.017],
				[Vector3(side * 0.074, 1.640, 0.006), 0.003, 0.008],
			],
			Vector3.RIGHT,
			Vector3.BACK,
			6,
			_mark(HEAD, SKIN)
		)
	# Hair sits over the skull and leaves the face free.
	_column(
		[
			[1.575, 0.060, 0.030, 0.0, 0.064],
			[1.605, 0.076, 0.056, 0.0, 0.048],
			[1.640, 0.080, 0.070, 0.0, 0.034],
			[1.668, 0.080, 0.084, 0.0, 0.022],
			[1.690, 0.076, 0.092, 0.0, 0.010],
			[1.712, 0.065, 0.082, 0.0, 0.006],
			[1.733, 0.045, 0.056, 0.0, 0.008],
			[1.744, 0.018, 0.024, 0.0, 0.010],
		],
		12,
		_mark(HEAD, HAIR, SHORT_HAIR)
	)
	_column(
		[
			[1.360, 0.050, 0.014, 0.0, 0.122],
			[1.400, 0.078, 0.026, 0.0, 0.112],
			[1.500, 0.084, 0.036, 0.0, 0.088],
			[1.600, 0.086, 0.052, 0.0, 0.058],
			[1.680, 0.078, 0.066, 0.0, 0.034],
		],
		10,
		_mark(HEAD, HAIR, LONG_HAIR)
	)


# What only the fine body has: the locks beside a face.
func _locks() -> void:
	if not _fine:
		return
	for side: float in [-1.0, 1.0]:
		_loft(
			[
				[Vector3(side * 0.050, 1.700, -0.052), 0.012, 0.018],
				[Vector3(side * 0.073, 1.660, -0.044), 0.011, 0.024],
				[Vector3(side * 0.083, 1.590, -0.022), 0.012, 0.028],
				[Vector3(side * 0.084, 1.510, -0.012), 0.014, 0.028],
				[Vector3(side * 0.092, 1.430, -0.050), 0.013, 0.022],
				[Vector3(side * 0.090, 1.350, -0.098), 0.010, 0.016],
				[Vector3(side * 0.086, 1.300, -0.112), 0.003, 0.005],
			],
			Vector3(1, 0, 0),
			Vector3.BACK,
			6,
			_mark(HEAD, HAIR, LONG_HAIR)
		)


func _backpack() -> void:
	_column(
		[
			[1.005, 0.110, 0.050, 0.0, 0.180],
			[1.02, 0.138, 0.074, 0.0, 0.184],
			[1.18, 0.142, 0.084, 0.0, 0.188],
			[1.34, 0.132, 0.068, 0.0, 0.176],
			[1.405, 0.092, 0.036, 0.0, 0.158],
		],
		12,
		_mark(TRUNK, BAG, BACKPACK),
		1.7
	)
	for side: float in [-1.0, 1.0]:
		_loft(
			[
				[Vector3(side * 0.095, 1.40, 0.125), 0.020, 0.008],
				[Vector3(side * 0.100, 1.462, 0.030), 0.020, 0.010],
				[Vector3(side * 0.105, 1.40, -0.098), 0.020, 0.010],
				[Vector3(side * 0.122, 1.24, -0.126), 0.018, 0.010],
				[Vector3(side * 0.160, 1.10, -0.070), 0.014, 0.012],
			],
			Vector3.RIGHT,
			Vector3(0, 0.5, -0.86),
			6,
			_mark(TRUNK, BAG, BACKPACK)
		)


func _handbag() -> void:
	_column(
		[
			[0.80, 0.030, 0.120, -0.225, 0.02],
			[0.82, 0.048, 0.140, -0.228, 0.02],
			[0.97, 0.040, 0.128, -0.222, 0.02],
			[1.02, 0.020, 0.110, -0.215, 0.02],
		],
		10,
		_mark(TRUNK, BAG, HANDBAG),
		1.8
	)
	_loft(
		[
			[Vector3(-0.212, 1.01, -0.06), 0.006, 0.012],
			[Vector3(-0.128, 1.462, -0.004), 0.006, 0.014],
			[Vector3(-0.212, 1.01, 0.09), 0.006, 0.012],
		],
		Vector3(0.5, 0.86, 0),
		Vector3.BACK,
		6,
		_mark(TRUNK, BAG, HANDBAG)
	)


# Hangs from the right hand so that it stands upright once people.gdshader has
# bent the arm by this much in all.
func _bottle() -> void:
	const BENT := 1.85
	var hand := Vector3(0.213, 0.812, -0.022)
	var axis := Vector3(0, cos(BENT), -sin(BENT))
	var rings := []
	for r: Array in [
		[-0.075, 0.026], [-0.070, 0.031], [0.055, 0.031], [0.095, 0.014], [0.150, 0.012]
	]:
		rings.append([hand + axis * r[0], r[1], r[1]])
	_loft(rings, Vector3.RIGHT, Vector3.RIGHT.cross(axis), 7, _mark(ARM + 1, WARE, DRINK))


# Across the belly, with the neck up to the left hand.
func _guitar() -> void:
	var axis := Vector3(-0.93, 0.36, 0).normalized()
	var across := Vector3(axis.y, -axis.x, 0)
	var middle := Vector3(0.09, 0.99, -0.205)
	var rings := []
	for r: Array in [
		[-0.200, 0.06, 0.035],
		[-0.185, 0.13, 0.045],
		[-0.110, 0.185, 0.047],
		[-0.030, 0.165, 0.045],
		[0.040, 0.118, 0.043],
		[0.110, 0.130, 0.042],
		[0.180, 0.132, 0.040],
		[0.225, 0.075, 0.036],
		[0.232, 0.026, 0.018],
		[0.560, 0.022, 0.014],
		[0.565, 0.034, 0.012],
		[0.680, 0.036, 0.010],
	]:
		rings.append([middle + axis * r[0], r[1], r[2]])
	_loft(rings, across, Vector3.BACK, 12, _mark(TRUNK, WARE, GUITAR), 1.4)


# In the right hand of people.gdshader's umbrella pose.
func _umbrella() -> void:
	var foot := Vector3(0.196, 1.12, -0.335)
	var top := Vector3(0.075, 2.02, -0.10)
	var axis := (top - foot).normalized()
	var u := axis.cross(Vector3.BACK).normalized()
	var v := axis.cross(u)
	_loft(
		[[foot, 0.013, 0.013], [foot.lerp(top, 0.12), 0.012, 0.012], [top, 0.006, 0.006]],
		u,
		v,
		5,
		_mark(TRUNK, STEEL, UMBRELLA)
	)
	# The cloth hangs between the ribs and is seen from both sides.
	_tool.set_color(_mark(TRUNK, CANOPY, UMBRELLA))
	var spot := func(turn: float, out: float) -> Vector3:
		var rib := absf(fposmod(turn * RIBS, 1.0) - 0.5) * 2.0
		var drop := 0.21 * out * out + 0.022 * (1.0 - rib) * out
		var reach := 0.55 * out * lerpf(0.94, 1.0, rib)
		return top - axis * (0.03 + drop) + (u * cos(turn * TAU) + v * sin(turn * TAU)) * reach
	var steps := RIBS * 2
	for i in steps:
		var a := float(i) / steps
		var b := float(i + 1) / steps
		for ring: Vector2 in [Vector2(0.0, 0.5), Vector2(0.5, 0.82), Vector2(0.82, 1.0)]:
			var c: Array = [spot.call(a, ring.x), spot.call(b, ring.x)]
			c.append_array([spot.call(b, ring.y), spot.call(a, ring.y)])
			_face(c[0], c[1], c[2], c[3])
			# The other side has normals of its own.
			_tool.set_smooth_group(1)
			_face(c[3], c[2], c[1], c[0])
			_tool.set_smooth_group(0)


func _hairstyles() -> void:
	_column(
		[
			[1.690, 0.016, 0.018, 0.0, 0.088],
			[1.704, 0.034, 0.036, 0.0, 0.094],
			[1.728, 0.040, 0.041, 0.0, 0.096],
			[1.752, 0.034, 0.034, 0.0, 0.092],
			[1.766, 0.014, 0.014, 0.0, 0.088],
		],
		9,
		_mark(HEAD, HAIR, BUN)
	)
	_column(
		[
			[1.560, 0.070, 0.034, 0.0, 0.070],
			[1.600, 0.104, 0.074, 0.0, 0.050],
			[1.650, 0.117, 0.106, 0.0, 0.026],
			[1.690, 0.119, 0.118, 0.0, 0.012],
			[1.735, 0.106, 0.110, 0.0, 0.008],
			[1.775, 0.074, 0.080, 0.0, 0.008],
			[1.795, 0.030, 0.034, 0.0, 0.010],
		],
		12,
		_mark(HEAD, HAIR, CURLS)
	)
	_loft(
		[
			[Vector3(0, 1.700, 0.084), 0.016, 0.014],
			[Vector3(0, 1.690, 0.118), 0.026, 0.022],
			[Vector3(0, 1.600, 0.140), 0.030, 0.026],
			[Vector3(0, 1.490, 0.142), 0.024, 0.020],
			[Vector3(0, 1.410, 0.138), 0.008, 0.008],
		],
		Vector3.RIGHT,
		Vector3(0, 0.4, 0.9).normalized(),
		8,
		_mark(HEAD, HAIR, PONYTAIL)
	)


func _cap() -> void:
	_column(
		[
			[1.652, 0.085, 0.100, 0.0, 0.002],
			[1.690, 0.084, 0.099, 0.0, 0.003],
			[1.726, 0.066, 0.078, 0.0, 0.006],
			[1.750, 0.030, 0.036, 0.0, 0.008],
			[1.754, 0.008, 0.009, 0.0, 0.008],
		],
		12,
		_mark(HEAD, CAP_CLOTH, CAP)
	)
	_loft(
		[
			[Vector3(0, 1.662, -0.070), 0.074, 0.007],
			[Vector3(0, 1.660, -0.120), 0.066, 0.006],
			[Vector3(0, 1.652, -0.155), 0.044, 0.005],
			[Vector3(0, 1.648, -0.168), 0.016, 0.003],
		],
		Vector3.RIGHT,
		Vector3.DOWN,
		8,
		_mark(HEAD, CAP_CLOTH, CAP)
	)


# What the day's work hangs on people.
func _work_things() -> void:
	_column(
		[
			[0.415, 0.024, 0.180, -0.222, 0.0],
			[0.425, 0.036, 0.195, -0.222, 0.0],
			[0.700, 0.034, 0.195, -0.222, 0.0],
			[0.712, 0.022, 0.180, -0.222, 0.0],
		],
		8,
		_mark(ARM, LEATHER, BRIEFCASE),
		4.0
	)
	_loft(
		[
			[Vector3(-0.222, 0.705, -0.075), 0.007, 0.009],
			[Vector3(-0.222, 0.785, -0.045), 0.007, 0.009],
			[Vector3(-0.222, 0.785, 0.030), 0.007, 0.009],
			[Vector3(-0.222, 0.705, 0.075), 0.007, 0.009],
		],
		Vector3.RIGHT,
		Vector3(0, 0.7, 0.7),
		5,
		_mark(ARM, LEATHER, BRIEFCASE)
	)
	_column(
		[
			[0.985, 0.185, 0.165, 0.0, 0.340],
			[0.995, 0.205, 0.185, 0.0, 0.340],
			[1.440, 0.205, 0.185, 0.0, 0.340],
			[1.450, 0.185, 0.165, 0.0, 0.340],
		],
		12,
		_mark(TRUNK, BAG, BOX),
		5.0
	)
	_column(
		[
			[0.762, 0.184, 0.146, 0.0, 0.008],
			[0.768, 0.193, 0.154, 0.0, 0.008],
			[0.870, 0.193, 0.150, 0.0, 0.007],
			[0.940, 0.184, 0.142, 0.0, 0.005],
			[1.020, 0.156, 0.117, 0.0, 0.0],
		],
		14,
		_mark(TRUNK, TOP, BLAZER),
		1.15
	)
	_column(
		[
			[1.445, 0.088, 0.081, 0.0, 0.010],
			[1.470, 0.071, 0.070, 0.0, 0.005],
			[1.497, 0.059, 0.061, 0.0, 0.002],
		],
		12,
		_mark(TRUNK, SHIRT, COLLAR)
	)
	# In the right hand of the pose that looks at a phone.
	_column(
		[
			[0.770, 0.030, 0.005, 0.205, -0.056],
			[0.775, 0.034, 0.006, 0.205, -0.056],
			[0.895, 0.034, 0.006, 0.205, -0.056],
			[0.900, 0.030, 0.005, 0.205, -0.056],
		],
		8,
		_mark(ARM + 1, SCREEN, PHONE),
		5.0
	)
