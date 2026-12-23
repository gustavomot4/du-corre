# The one dog of the city, about 700 triangles facing -Z, with its leash. The
# size of each comes with its place, and dog.gdshader picks the coat and moves
# the legs.
extends RefCounted

## Which part a vertex follows, in COLOR.r.
const TRUNK := 0
const LEG := 1
const HEAD := 5
const TAIL := 6
const LEASH := 7
## What it is made of, in COLOR.g.
const FUR := 0
const DARK := 1
const COLLAR := 2
const STEPS := 16.0

var material := ShaderMaterial.new()

var _tool := SurfaceTool.new()


func _init() -> void:
	material.shader = preload("res://world/dog.gdshader")


func build() -> Mesh:
	_tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	# From the chest to the rump: [z, height, half width, half height].
	_along(
		[
			[-0.250, 0.430, 0.030, 0.045],
			[-0.225, 0.425, 0.066, 0.092],
			[-0.150, 0.415, 0.082, 0.108],
			[-0.020, 0.420, 0.078, 0.096],
			[0.110, 0.432, 0.068, 0.080],
			[0.210, 0.435, 0.070, 0.082],
			[0.268, 0.440, 0.046, 0.056],
			[0.285, 0.445, 0.014, 0.020],
		],
		12,
		_mark(TRUNK, FUR)
	)
	_loft(
		[
			[Vector3(0, 0.445, -0.175), 0.064, 0.080],
			[Vector3(0, 0.520, -0.245), 0.052, 0.062],
			[Vector3(0, 0.590, -0.300), 0.045, 0.052],
		],
		Vector3(0, 0.6, -0.8),
		10,
		_mark(HEAD, FUR)
	)
	_loft(
		[
			[Vector3(0, 0.505, -0.232), 0.058, 0.068],
			[Vector3(0, 0.530, -0.254), 0.056, 0.066],
		],
		Vector3(0, 0.6, -0.8),
		10,
		_mark(HEAD, COLLAR)
	)
	_along(
		[
			[-0.500, 0.588, 0.012, 0.012],
			[-0.488, 0.590, 0.026, 0.024],
			[-0.440, 0.594, 0.032, 0.030],
			[-0.395, 0.606, 0.042, 0.042],
			[-0.360, 0.622, 0.058, 0.056],
			[-0.310, 0.630, 0.062, 0.060],
			[-0.265, 0.622, 0.044, 0.044],
			[-0.250, 0.615, 0.014, 0.016],
		],
		10,
		_mark(HEAD, FUR)
	)
	_along(
		[
			[-0.510, 0.598, 0.006, 0.005],
			[-0.503, 0.600, 0.014, 0.011],
			[-0.490, 0.603, 0.010, 0.008]
		],
		7,
		_mark(HEAD, DARK)
	)
	for side: float in [-1.0, 1.0]:
		# Ears that fold at the tip.
		_loft(
			[
				[Vector3(side * 0.040, 0.668, -0.300), 0.024, 0.010],
				[Vector3(side * 0.062, 0.700, -0.300), 0.021, 0.008],
				[Vector3(side * 0.080, 0.690, -0.318), 0.016, 0.007],
				[Vector3(side * 0.088, 0.655, -0.332), 0.006, 0.004],
			],
			Vector3(side * 0.7, 0.7, -0.1),
			6,
			_mark(HEAD, FUR)
		)
		for end in 2:
			var z: float = [-0.170, 0.205][end]
			var x := side * 0.052
			var limb := LEG + end * 2 + int(side > 0.0)
			_column(
				[
					[0.000, 0.022, 0.030, x, z - 0.010],
					[0.028, 0.022, 0.028, x, z - 0.008],
					[0.050, 0.016, 0.018, x, z],
					[0.170, 0.017, 0.020, x, z + 0.016 * end],
					[0.260, 0.024, 0.032 + 0.012 * end, x, z],
					[0.360, 0.034, 0.048 + 0.018 * end, x * 0.92, z],
					[0.440, 0.024, 0.036, x * 0.8, z],
				],
				8,
				_mark(limb, FUR)
			)
	_loft(
		[
			[Vector3(0, 0.470, 0.262), 0.022, 0.022],
			[Vector3(0, 0.530, 0.320), 0.019, 0.019],
			[Vector3(0, 0.610, 0.350), 0.016, 0.016],
			[Vector3(0, 0.680, 0.330), 0.006, 0.006],
		],
		Vector3(0, 0.8, 0.5),
		7,
		_mark(TAIL, FUR)
	)
	_leash()
	_tool.index()
	_tool.generate_normals()
	_tool.set_material(material)
	return _tool.commit()


func _mark(part: int, stuff: int, along := 0.0) -> Color:
	return Color(part / STEPS, stuff / STEPS, along)


# The shader stretches it from the collar to a hand: COLOR.b says how far along.
func _leash() -> void:
	const PIECES := 10
	const HALF := 0.006
	var corners := [Vector2(-HALF, -HALF), Vector2(HALF, -HALF), Vector2(0, HALF)]
	for piece in PIECES:
		for side in 3:
			var a: Vector2 = corners[side]
			var b: Vector2 = corners[(side + 1) % 3]
			var near := piece / float(PIECES)
			var far := (piece + 1) / float(PIECES)
			for point: Array in [[a, near], [b, near], [b, far], [a, near], [b, far], [a, far]]:
				_tool.set_color(_mark(LEASH, COLLAR, point[1]))
				_tool.add_vertex(Vector3(point[0].x, point[0].y, 0))


# Rings along the body, given as [z, height, half width, half height].
func _along(rings: Array, sides: int, mark: Color) -> void:
	var out := []
	for r: Array in rings:
		out.append([Vector3(0, r[1], r[0]), r[2], r[3]])
	_loft(out, Vector3.BACK, sides, mark)


# Upright rings given as [height, half width, half depth, x, z].
func _column(rings: Array, sides: int, mark: Color) -> void:
	var out := []
	for r: Array in rings:
		out.append([Vector3(r[3], r[0], r[4]), r[1], r[2]])
	_loft(out, Vector3.UP, sides, mark)


# A skin over rings of [centre, half width along X, half width across], each
# square to `axis`.
func _loft(rings: Array, axis: Vector3, sides: int, mark: Color) -> void:
	var u := Vector3.RIGHT
	var v := axis.normalized().cross(u).normalized()
	u = v.cross(axis.normalized()).normalized()
	_tool.set_color(mark)
	var spot := func(ring: Array, i: int) -> Vector3:
		var turn := TAU * i / sides
		return ring[0] + u * cos(turn) * ring[1] + v * sin(turn) * ring[2]
	for r in rings.size() - 1:
		for i in sides:
			var a: Vector3 = spot.call(rings[r], i)
			var b: Vector3 = spot.call(rings[r], i + 1)
			var c: Vector3 = spot.call(rings[r + 1], i + 1)
			var d: Vector3 = spot.call(rings[r + 1], i)
			for p: Vector3 in [a, b, c, a, c, d]:
				_tool.add_vertex(p)
	for cap: int in [0, rings.size() - 1]:
		for i in sides:
			var a: Vector3 = spot.call(rings[cap], i)
			var b: Vector3 = spot.call(rings[cap], i + 1)
			var row: Array = [rings[cap][0], b, a] if cap == 0 else [rings[cap][0], a, b]
			for p: Vector3 in row:
				_tool.add_vertex(p)
