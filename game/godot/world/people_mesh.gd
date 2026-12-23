# Builds the one body everybody on the sidewalks shares: about 2,700 triangles
# in a standing pose, facing -Z, with every garment and bag any of them may
# have. people.gdshader hides what a person does not wear, picks the colours
# and moves the limbs.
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

var material := ShaderMaterial.new()
var ground := ShaderMaterial.new()

var _tool := SurfaceTool.new()


func _init() -> void:
	material.shader = preload("res://world/people.gdshader")
	ground.shader = preload("res://world/people_ground.gdshader")


func set_look(dark: float, wet: float) -> void:
	material.set_shader_parameter("wet", wet)
	ground.set_shader_parameter("night", dark)


## Surface 0 is the body, surface 1 the shade it leaves on the ground.
func build() -> Mesh:
	_tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for side: float in [-1.0, 1.0]:
		_leg(side)
		_arm(side)
	_trunk()
	_head()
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
# `square` above 1 flattens the sides.
func _loft(rings: Array, u: Vector3, v: Vector3, sides: int, mark: Color, square := 1.0) -> void:
	var rows: Array[PackedVector3Array] = []
	for ring: Array in rings:
		var row := PackedVector3Array()
		for i in sides + 1:
			var turn := TAU * i / sides
			var c := Vector2(cos(turn), sin(turn))
			c = Vector2(
				signf(c.x) * pow(absf(c.x), 1.0 / square), signf(c.y) * pow(absf(c.y), 1.0 / square)
			)
			row.append(ring[0] + u * c.x * ring[1] + v * c.y * ring[2])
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


func _face(a: Vector3, b: Vector3, c: Vector3, d: Vector3) -> void:
	_triangle(a, c, b)
	_triangle(a, d, c)


func _triangle(a: Vector3, b: Vector3, c: Vector3) -> void:
	for p: Vector3 in [a, b, c]:
		_tool.add_vertex(p)


# Upright rings given as [height, half width, half depth, x, z].
func _column(rings: Array, sides: int, mark: Color, square := 1.0) -> void:
	var out := []
	for r: Array in rings:
		var x: float = r[3] if r.size() > 3 else 0.0
		var z: float = r[4] if r.size() > 4 else 0.0
		out.append([Vector3(x, r[0], z), r[1], r[2]])
	_loft(out, Vector3.RIGHT, Vector3.BACK, sides, mark, square)


func _leg(side: float) -> void:
	var limb := LEG if side < 0.0 else LEG + 1
	var x := side * 0.092
	_column(
		[
			[0.065, 0.058, 0.066, x, 0.012],
			[0.13, 0.060, 0.068, x, 0.010],
			[0.30, 0.066, 0.074, x, 0.012],
			[0.40, 0.064, 0.070, x, 0.002],
			[0.47, 0.066, 0.072, x, -0.006],
			[0.54, 0.069, 0.076, x, -0.004],
			[0.68, 0.079, 0.088, x],
			[0.80, 0.088, 0.100, x * 0.98, 0.004],
			[0.92, 0.086, 0.104, x * 0.9, 0.006],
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
			[1.18, 0.045, 0.048, x * 1.06, 0.004],
			[1.28, 0.051, 0.054, x * 1.02],
			[1.37, 0.050, 0.058, x * 0.93, 0.004],
			[1.42, 0.036, 0.046, x * 0.80, 0.008],
			[1.44, 0.014, 0.024, x * 0.68, 0.010],
		],
		8,
		_mark(limb, TOP)
	)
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
	# The thumb.
	_loft(
		[
			[Vector3(x * 1.03, 0.878, -0.026), 0.009, 0.010],
			[Vector3(x * 0.98, 0.848, -0.046), 0.009, 0.010],
			[Vector3(x * 0.98, 0.822, -0.052), 0.005, 0.006],
		],
		Vector3.RIGHT,
		Vector3.BACK,
		6,
		_mark(limb, SKIN)
	)


func _trunk() -> void:
	_column(
		[
			[0.785, 0.070, 0.070],
			[0.82, 0.142, 0.106, 0.0, 0.004],
			[0.90, 0.158, 0.119, 0.0, 0.006],
			[0.98, 0.150, 0.110],
		],
		14,
		_mark(TRUNK, TROUSERS),
		1.15
	)
	_column(
		[
			[0.865, 0.150, 0.114, 0.0, 0.004],
			[0.87, 0.167, 0.128, 0.0, 0.004],
			[0.95, 0.162, 0.121],
			[1.05, 0.147, 0.108, 0.0, -0.002],
			[1.15, 0.151, 0.111, 0.0, -0.004],
			[1.26, 0.169, 0.120, 0.0, -0.002],
			[1.35, 0.177, 0.114, 0.0, 0.006],
			[1.41, 0.162, 0.097, 0.0, 0.012],
			[1.45, 0.118, 0.080, 0.0, 0.012],
			[1.478, 0.070, 0.066, 0.0, 0.006],
			[1.495, 0.060, 0.060, 0.0, 0.002],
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
			[1.455, 0.056, 0.058, 0.0, 0.006],
			[1.50, 0.050, 0.053, 0.0, 0.002],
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
		_mark(HEAD, SKIN)
	)
	# The nose.
	_loft(
		[
			[Vector3(0, 1.632, -0.092), 0.007, 0.006],
			[Vector3(0, 1.598, -0.108), 0.012, 0.011],
			[Vector3(0, 1.584, -0.104), 0.014, 0.008],
			[Vector3(0, 1.578, -0.090), 0.008, 0.004],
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
			[1.640, 0.082, 0.074, 0.0, 0.032],
			[1.668, 0.083, 0.094, 0.0, 0.014],
			[1.700, 0.074, 0.092, 0.0, 0.006],
			[1.728, 0.050, 0.064, 0.0, 0.008],
			[1.742, 0.018, 0.024, 0.0, 0.010],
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
			[0.770, 0.176, 0.140, 0.0, 0.006],
			[0.780, 0.184, 0.147, 0.0, 0.006],
			[0.880, 0.178, 0.137, 0.0, 0.005],
			[1.000, 0.160, 0.119, 0.0, 0.0],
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
