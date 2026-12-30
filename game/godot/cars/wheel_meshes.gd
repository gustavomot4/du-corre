# Wheels and tyres that the player can put on, drawn by code, so they fit whatever body
# the generator makes: a wheel only depends on the size of the tyre's hole. They face +X,
# centred on the axle.
extends RefCounted

const Shapes := preload("res://cars/shapes.gd")
const Kept := preload("res://shared/kept.gd")

## Radius of the wheel where the tyre's hole starts, for the size the car comes
## with and for the big ones, which bring a tyre with a thinner wall.
const RIM := 0.192
const BIG_RIM := 0.226
const TYRE := 0.29
const TYRE_HALF := 0.0925
const FACE := 0.088
const BARREL := -0.062
const HUB := 0.052
const AROUND := 48
## How far the white band stands out of the rubber, m.
const BAND_LIFT := 0.0015
const WHEELS := [
	"steel",
	"star",
	"mesh",
	"turbine",
	"deep-dish",
	"rally",
	"snowflake",
	"wire",
	"ten-spoke",
	"blade",
	"fan",
	"six-hole",
	"hubcap",
	"droplets",
	"muscle",
	"twin-spoke"
]
const BIG := ["ten-spoke", "blade", "fan", "six-hole", "twin-spoke"]
## Colour, roughness and metal of each wheel as it is sold.
const RIM_PAINTS := {
	"steel": [Color("3a3d42"), 0.42, 0.45],
	"mesh": [Color("b9a06a"), 0.30, 0.85],
	"deep-dish": [Color("26282c"), 0.32, 0.6],
	"rally": [Color("e4e6e2"), 0.38, 0.1],
	"wire": [Color("c8a24a"), 0.22, 0.95],
	"ten-spoke": [Color("4a4f56"), 0.34, 0.75],
	"blade": [Color("15161a"), 0.26, 0.55],
	"six-hole": [Color("8a5f34"), 0.36, 0.8],
	"hubcap": [Color("aab0b6"), 0.38, 0.35],
	"muscle": [Color("dfe3e7"), 0.14, 0.95],
	"twin-spoke": [Color("a9afb6"), 0.28, 0.75],
}
const RIM_PAINT := [Color("c9cdd2"), 0.30, 0.82]

static var _made := Kept.new()


## Null for a name that is not here, which leaves the original in place.
static func wheel(style: String) -> ArrayMesh:
	if style not in WHEELS:
		return null
	return _made.take(style, _build_wheel.bind(style))


## The tyre of a big wheel; null when the original stays.
static func tyre(style: String) -> ArrayMesh:
	if style not in BIG:
		return null
	return _made.take("tyre", _build_tyre)


## How much a wheel drawn here grows or shrinks to go on a car: `wheel` is the radius of
## its tyre, the one of the hole and the width of the rim.
static func fit(style: String, wheel: Vector3) -> Vector3:
	var round_size := wheel.x / TYRE if style in BIG else wheel.y / RIM
	return Vector3(wheel.z / (2.0 * TYRE_HALF), round_size, round_size)


## The white band on the side of a tyre: of the original one, whose measures are the ones
## of `fit`, or of the tyre of a big wheel, which grows with it.
static func band(style: String, wheel: Vector3) -> ArrayMesh:
	var big := style in BIG
	var key := "band" if big else "band %s" % wheel
	return _made.take(key, _build_band.bind(big, wheel))


## What covers the wheel: the paint it is sold in, or the player's.
static func rim_paint(style: String, painted: Variant = null) -> StandardMaterial3D:
	var paint: Array = RIM_PAINTS.get(style, RIM_PAINT)
	if painted == null:
		return Shapes.metal(paint[0], paint[1], paint[2])
	var coat := Shapes.metal(painted, 0.3, 0.45)
	coat.clearcoat_enabled = true
	coat.clearcoat = 0.7
	coat.clearcoat_roughness = 0.12
	return coat


static func _build_band(big: bool, wheel: Vector3) -> ArrayMesh:
	var rubber := Shapes.start()
	if big:
		var out := TYRE_HALF + BAND_LIFT
		var rows := [[TYRE - 0.032, out + 0.0083], [BIG_RIM + 0.022, out + 0.0088]]
		Shapes.lathe(rubber, rows, AROUND, false)
	else:
		# As `tyre` in art/cars/coachwork/details.cjs draws the wall.
		var half := wheel.z * 0.5 + BAND_LIFT
		var belly := lerpf(wheel.y, wheel.x, 0.55)
		var top := lerpf(wheel.y, wheel.x, 0.60)
		var low := lerpf(wheel.y, wheel.x, 0.27)
		var rows := [
			[top, half + remap(top, belly, wheel.x - 0.022, 0.012, 0.002)],
			[belly, half + 0.012],
			[low, half + remap(low, wheel.y + 0.02, belly, 0.002, 0.012)],
		]
		Shapes.lathe(rubber, rows, AROUND, false)
	var mesh := ArrayMesh.new()
	Shapes.add(mesh, rubber, Shapes.metal(Color("e2dfd6"), 0.72, 0.0))
	return mesh


static func _build_tyre() -> ArrayMesh:
	const HOLE := BIG_RIM - 0.004
	const HALF := TYRE_HALF
	var rubber := Shapes.start()
	var rows := [[HOLE, -HALF + 0.012], [HOLE + 0.006, -HALF - 0.002], [HOLE + 0.02, -HALF - 0.009]]
	rows.append_array([[TYRE - 0.024, -HALF - 0.008], [TYRE - 0.007, -HALF + 0.004]])
	rows.append([TYRE, -HALF + 0.024])
	for groove: float in [-0.036, 0.0, 0.036]:
		rows.append_array([[TYRE, groove - 0.007], [TYRE - 0.008, groove - 0.005]])
		rows.append_array([[TYRE - 0.008, groove + 0.005], [TYRE, groove + 0.007]])
	rows.append_array([[TYRE, HALF - 0.024], [TYRE - 0.007, HALF - 0.004]])
	rows.append_array([[TYRE - 0.024, HALF + 0.008], [HOLE + 0.02, HALF + 0.009]])
	rows.append_array([[HOLE + 0.006, HALF + 0.002], [HOLE, HALF - 0.012]])
	rows.reverse()
	Shapes.lathe(rubber, rows, AROUND, false)
	var mesh := ArrayMesh.new()
	Shapes.add(mesh, rubber, Shapes.metal(Color("1a1a1b"), 0.92, 0.0))
	return mesh


static func _build_wheel(style: String) -> ArrayMesh:
	var metal := Shapes.start()
	var dark := Shapes.start()
	var bright := Shapes.start()
	var rim := BIG_RIM if style in BIG else RIM
	match style:
		"steel":
			_barrel(metal, metal, rim)
			_steel(metal, dark, bright)
		"star":
			_barrel(metal, bright, rim)
			_star(metal)
			_hub(metal, dark, bright, 0.056)
		"mesh":
			_barrel(metal, bright, rim)
			_mesh(metal)
			_hub(bright, dark, bright, 0.046)
			_lip_bolts(bright)
		"turbine":
			_barrel(metal, bright, rim)
			_turbine(metal, dark)
			_hub(metal, dark, bright, 0.062)
		"deep-dish":
			_barrel(bright, bright, rim)
			_deep_dish(metal, bright)
			_hub(metal, dark, bright, 0.05, 0.034)
		"rally":
			_barrel(metal, metal, rim)
			_rally(metal, dark)
			_hub(metal, dark, bright, 0.06)
		"snowflake":
			_barrel(metal, bright, rim)
			_snowflake(metal)
			_hub(metal, dark, bright, 0.054)
		"wire":
			_barrel(bright, bright, rim)
			_wire(metal, bright)
		"ten-spoke":
			_barrel(metal, metal, rim)
			_even_spokes(metal, 10, rim, [0.013, 0.0095, 0.0085, 0.013], 0.010)
			_hub(metal, dark, bright, 0.058, 0.010)
		"blade":
			_barrel(metal, bright, rim)
			_blades(metal, bright, rim)
			_hub(metal, dark, bright, 0.056, 0.012)
		"fan":
			_barrel(metal, bright, rim)
			_fan(metal, rim)
			_hub(metal, dark, bright, 0.060, 0.004)
		"six-hole":
			_barrel(metal, metal, rim)
			_even_spokes(metal, 6, rim, [0.030, 0.022, 0.021, 0.034], 0.014)
			_hub(metal, dark, bright, 0.060, 0.012)
		"hubcap":
			_barrel(dark, metal, rim)
			_hubcap(metal, dark, bright)
		"droplets":
			_barrel(metal, bright, rim)
			_droplets(metal, dark)
			_hub(metal, dark, bright, 0.050, -0.004)
		"muscle":
			_barrel(bright, bright, rim)
			_muscle(metal, dark, bright)
		"twin-spoke":
			_barrel(metal, bright, rim)
			_twin_spokes(metal, rim)
			_hub(metal, dark, bright, 0.058, 0.010)
	var mesh := ArrayMesh.new()
	Shapes.add(mesh, metal, rim_paint(style))
	Shapes.add(mesh, dark, Shapes.metal(Color("08090a"), 0.75, 0.0))
	Shapes.add(mesh, bright, Shapes.metal(Color("e6e9ec"), 0.12, 0.95))
	return mesh


# Deep in the barrel, behind a wide polished lip.
static func _deep_dish(metal: SurfaceTool, bright: SurfaceTool) -> void:
	const DEEP := FACE - 0.040
	Shapes.lathe(
		metal,
		[[RIM - 0.034, DEEP - 0.030], [RIM - 0.038, DEEP - 0.002], [RIM - 0.050, DEEP + 0.002]],
		AROUND,
		false
	)
	Shapes.lathe(bright, [[RIM - 0.013, DEEP - 0.012], [RIM - 0.036, DEEP - 0.016]], AROUND, false)
	for i in 5:
		for half: float in [-0.105, 0.105]:
			var angle := TAU * i / 5.0 + PI * 0.5 + half
			(
				Shapes
				. spoke(
					metal,
					[
						[0.036, 0.013, DEEP + 0.008, angle - half * 0.3],
						[0.095, 0.0115, DEEP + 0.006, angle],
						[RIM - 0.036, 0.014, DEEP - 0.002, angle],
					],
					0.026
				)
			)
	for i in 20:
		var at := Vector2.from_angle(TAU * i / 20.0) * (RIM - 0.045)
		Shapes.stud(bright, at, 0.0036, DEEP - 0.002, DEEP + 0.006)


# A plain white disc with eight windows, made to survive a ditch.
static func _rally(metal: SurfaceTool, dark: SurfaceTool) -> void:
	Shapes.lathe(dark, [[RIM - 0.012, FACE - 0.034], [0.05, FACE - 0.030]], AROUND, false)
	(
		Shapes
		. lathe(
			metal,
			[
				[RIM - 0.010, FACE - 0.016],
				[RIM - 0.016, FACE - 0.004],
				[RIM - 0.026, FACE - 0.004],
				[RIM - 0.030, FACE - 0.022],
			],
			AROUND,
			false
		)
	)
	Shapes.lathe(metal, [[0.118, FACE - 0.026], [0.113, FACE - 0.006], [0.05, FACE]], AROUND, false)
	for i in 8:
		var angle := TAU * i / 8.0
		(
			Shapes
			. spoke(
				metal,
				[
					[0.106, 0.026, FACE - 0.006, angle],
					[0.136, 0.024, FACE - 0.005, angle],
					[RIM - 0.020, 0.037, FACE - 0.005, angle],
				],
				0.022
			)
		)


# Seven arms that open in two before the rim, from when that was the future.
static func _snowflake(metal: SurfaceTool) -> void:
	for i in 7:
		var angle := TAU * i / 7.0 + PI * 0.5
		Shapes.spoke(
			metal,
			[[0.040, 0.012, FACE - 0.004, angle], [0.112, 0.0085, FACE + 0.001, angle]],
			0.024
		)
		for way: float in [-1.0, 1.0]:
			(
				Shapes
				. spoke(
					metal,
					[
						[0.106, 0.0075, FACE + 0.0005, angle],
						[0.142, 0.0070, FACE, angle + way * 0.14],
						[RIM - 0.010, 0.0085, FACE - 0.006, angle + way * 0.33],
					],
					0.021
				)
			)


# Two crossed layers of wire and a spinner in the middle.
static func _wire(metal: SurfaceTool, bright: SurfaceTool) -> void:
	const PAIRS := 24
	for i in PAIRS:
		var angle := TAU * i / PAIRS
		for way: float in [-1.0, 1.0]:
			var deep := 0.012 if way > 0.0 else 0.030
			(
				Shapes
				. spoke(
					metal,
					[
						[0.030, 0.0017, FACE + 0.008 - deep, angle],
						[RIM - 0.010, 0.0017, FACE - 0.004 - deep, angle + way * 0.36],
					],
					0.0034
				)
			)
	(
		Shapes
		. lathe(
			bright,
			[
				[0.040, FACE - 0.040],
				[0.038, FACE + 0.002],
				[0.030, FACE + 0.010],
				[0.020, FACE + 0.013],
				[0.018, FACE + 0.021],
				[0.0, FACE + 0.024],
			],
			32,
			false
		)
	)
	for i in 3:
		var angle := TAU * i / 3.0 + PI * 0.5
		Shapes.spoke(
			bright,
			[[0.010, 0.011, FACE + 0.024, angle], [0.052, 0.006, FACE + 0.016, angle]],
			0.010
		)


# Plain arms, all alike. `halves` are half the width from the hub to the rim and
# `dish` how far the middle sits behind the rim.
static func _even_spokes(
	metal: SurfaceTool, count: int, rim: float, halves: Array, dish: float
) -> void:
	for i in count:
		var angle := TAU * i / count + PI * 0.5
		(
			Shapes
			. spoke(
				metal,
				[
					[0.040, halves[0], FACE - dish, angle],
					[0.095, halves[1], FACE - dish * 0.6, angle],
					[lerpf(0.095, rim, 0.62), halves[2], FACE - dish * 0.1, angle],
					[rim - 0.010, halves[3], FACE - 0.002, angle],
				],
				0.030
			)
		)


# Five pairs of blades that twist towards the rim, with a polished edge.
static func _blades(metal: SurfaceTool, bright: SurfaceTool, rim: float) -> void:
	for i in 5:
		for side: float in [-1.0, 1.0]:
			var angle := TAU * i / 5.0 + PI * 0.5 + side * 0.15
			var way := angle + 0.16
			var stations := [
				[0.042, 0.013, FACE - 0.010, angle - side * 0.05],
				[0.12, 0.0105, FACE - 0.002, lerpf(angle, way, 0.45)],
				[rim - 0.010, 0.017, FACE - 0.003, way],
			]
			Shapes.spoke(metal, stations, 0.030)
			var edge := []
			for station: Array in stations:
				edge.append([station[0], 0.0024, station[2] + 0.0012, station[3] + side * 0.012])
			Shapes.spoke(bright, edge, 0.004)


# Thin vanes, bent like the ones of a fan.
static func _fan(metal: SurfaceTool, rim: float) -> void:
	const VANES := 18
	for i in VANES:
		var angle := TAU * i / VANES
		(
			Shapes
			. spoke(
				metal,
				[
					[0.050, 0.0056, FACE - 0.004, angle],
					[0.105, 0.0056, FACE + 0.002, angle + 0.10],
					[0.165, 0.0066, FACE + 0.002, angle + 0.27],
					[rim - 0.010, 0.0090, FACE - 0.004, angle + 0.50],
				],
				0.026
			)
		)


# A plastic cover that pretends to be an alloy wheel: seven fat arms and a chromed badge.
static func _hubcap(metal: SurfaceTool, dark: SurfaceTool, bright: SurfaceTool) -> void:
	Shapes.lathe(dark, [[RIM - 0.010, FACE - 0.010], [0.05, FACE - 0.004]], AROUND, false)
	(
		Shapes
		. lathe(
			metal,
			[
				[RIM + 0.004, FACE + 0.004],
				[RIM - 0.004, FACE + 0.013],
				[RIM - 0.024, FACE + 0.012],
				[RIM - 0.028, FACE - 0.008],
			],
			AROUND,
			false
		)
	)
	Shapes.lathe(
		metal,
		[[0.070, FACE - 0.008], [0.066, FACE + 0.013], [0.040, FACE + 0.018], [0.0, FACE + 0.019]],
		AROUND,
		false
	)
	for i in 7:
		var angle := TAU * i / 7.0 + PI * 0.5
		(
			Shapes
			. spoke(
				metal,
				[
					[0.058, 0.020, FACE + 0.013, angle],
					[0.110, 0.026, FACE + 0.014, angle + 0.05],
					[RIM - 0.022, 0.046, FACE + 0.011, angle + 0.10],
				],
				0.020
			)
		)
		# The groove down each arm, as wide as a pencil.
		(
			Shapes
			. spoke(
				dark,
				[
					[0.080, 0.0022, FACE + 0.0145, angle],
					[RIM - 0.034, 0.0034, FACE + 0.0130, angle + 0.10],
				],
				0.004
			)
		)
	Shapes.stud(bright, Vector2.ZERO, 0.021, FACE + 0.018, FACE + 0.022)


# A flat disc with a crown of drops near the rim, the wheel of the hot hatch of the
# eighties.
static func _droplets(metal: SurfaceTool, dark: SurfaceTool) -> void:
	const DROPS := 16
	(
		Shapes
		. lathe(
			metal,
			[
				[RIM - 0.010, FACE - 0.014],
				[RIM - 0.016, FACE - 0.002],
				[RIM - 0.060, FACE + 0.001],
				[0.070, FACE - 0.010],
				[0.0, FACE - 0.010],
			],
			AROUND,
			false
		)
	)
	for i in DROPS:
		var angle := TAU * i / DROPS
		var at := Vector2.from_angle(angle) * (RIM - 0.036)
		Shapes.stud(dark, at, 0.0128, FACE - 0.012, FACE + 0.0024)
		(
			Shapes
			. spoke(
				dark,
				[
					[RIM - 0.082, 0.0030, FACE + 0.0020, angle],
					[RIM - 0.040, 0.0122, FACE + 0.0024, angle],
				],
				0.006
			)
		)


# Five arms that narrow in the middle over a black dish, behind a wide polished ring.
static func _muscle(metal: SurfaceTool, dark: SurfaceTool, bright: SurfaceTool) -> void:
	Shapes.lathe(dark, [[RIM - 0.020, FACE - 0.040], [0.03, FACE - 0.030]], AROUND, false)
	(
		Shapes
		. lathe(
			bright,
			[
				[RIM - 0.008, FACE + 0.006],
				[RIM - 0.020, FACE + 0.002],
				[RIM - 0.034, FACE - 0.012],
				[RIM - 0.036, FACE - 0.036],
			],
			AROUND,
			false
		)
	)
	for i in 5:
		var angle := TAU * i / 5.0 + PI * 0.5
		(
			Shapes
			. spoke(
				metal,
				[
					[0.030, 0.026, FACE - 0.004, angle],
					[0.085, 0.017, FACE - 0.002, angle],
					[0.125, 0.017, FACE - 0.006, angle],
					[RIM - 0.030, 0.034, FACE - 0.014, angle],
				],
				0.026
			)
		)
		# The black slot along the arm.
		(
			Shapes
			. spoke(
				dark,
				[
					[0.078, 0.0030, FACE - 0.0008, angle],
					[0.130, 0.0052, FACE - 0.0056, angle],
					[RIM - 0.040, 0.0090, FACE - 0.0112, angle],
				],
				0.004
			)
		)
	(
		Shapes
		. lathe(
			bright,
			[
				[0.044, FACE - 0.012],
				[0.042, FACE + 0.006],
				[0.034, FACE + 0.013],
				[0.012, FACE + 0.017],
				[0.0, FACE + 0.017],
			],
			32,
			false
		)
	)
	for i in 5:
		var at := Vector2.from_angle(TAU * (i + 0.5) / 5.0 + PI * 0.5) * 0.062
		Shapes.stud(bright, at, 0.0062, FACE - 0.024, FACE - 0.004)


# Five pairs of thin parallel arms, from the last sporty version of the family car.
static func _twin_spokes(metal: SurfaceTool, rim: float) -> void:
	for i in 5:
		var angle := TAU * i / 5.0 + PI * 0.5
		for side: float in [-1.0, 1.0]:
			var stations := []
			for station: Array in [
				[0.044, 0.0115, FACE - 0.010],
				[0.110, 0.0095, FACE - 0.002],
				[rim - 0.050, 0.0100, FACE + 0.001],
				[rim - 0.010, 0.0150, FACE - 0.003],
			]:
				var radius: float = station[0]
				station.append(angle + side * asin(minf(0.0185 / radius, 1.0)))
				stations.append(station)
			Shapes.spoke(metal, stations, 0.030)


# The hole that the tyre sits on, and the lip that catches the light.
static func _barrel(inside: SurfaceTool, lip: SurfaceTool, rim: float) -> void:
	Shapes.lathe(inside, [[rim - 0.012, FACE - 0.012], [rim - 0.016, BARREL]], AROUND, true)
	(
		Shapes
		. lathe(
			lip,
			[
				[rim + 0.010, FACE - 0.006],
				[rim + 0.010, FACE + 0.006],
				[rim + 0.002, FACE + 0.012],
				[rim - 0.008, FACE + 0.008],
				[rim - 0.012, FACE - 0.012],
			],
			AROUND,
			false
		)
	)


static func _hub(
	metal: SurfaceTool, dark: SurfaceTool, bright: SurfaceTool, radius: float, deep := 0.0
) -> void:
	var face := FACE - deep
	(
		Shapes
		. lathe(
			metal,
			[
				[radius, face - 0.045],
				[radius, face - 0.006],
				[radius - 0.006, face],
				[0.024, face],
			],
			AROUND,
			false
		)
	)
	Shapes.lathe(dark, [[0.024, face], [0.022, face + 0.004], [0.0, face + 0.005]], 24, false)
	for i in 4:
		var at := Vector2.from_angle(TAU * (i + 0.5) / 4.0) * (radius * 0.68)
		Shapes.stud(bright, at, 0.0055, face - 0.002, face + 0.009)


# A pressed disc with round holes, as it came from the factory under the hubcap.
static func _steel(metal: SurfaceTool, dark: SurfaceTool, bright: SurfaceTool) -> void:
	(
		Shapes
		. lathe(
			metal,
			[
				[RIM - 0.010, FACE - 0.030],
				[RIM - 0.026, FACE - 0.012],
				[RIM - 0.050, FACE - 0.006],
				[RIM - 0.082, FACE - 0.024],
				[0.070, FACE - 0.020],
				[0.058, FACE - 0.004],
				[0.036, FACE - 0.004],
				[0.034, FACE + 0.012],
				[0.0, FACE + 0.014],
			],
			AROUND,
			false
		)
	)
	for i in 10:
		var at := Vector2.from_angle(TAU * i / 10.0) * (RIM - 0.064)
		Shapes.stud(dark, at, 0.0135, FACE - 0.020, FACE - 0.0095)
	for i in 4:
		var at := Vector2.from_angle(TAU * (i + 0.5) / 4.0) * 0.047
		Shapes.stud(bright, at, 0.006, FACE - 0.006, FACE + 0.008)


static func _star(metal: SurfaceTool) -> void:
	for i in 5:
		var angle := TAU * i / 5.0 + PI * 0.5
		(
			Shapes
			. spoke(
				metal,
				[
					[0.040, 0.030, FACE - 0.002, angle],
					[0.095, 0.021, FACE + 0.004, angle],
					[0.150, 0.020, FACE + 0.002, angle],
					[RIM - 0.010, 0.032, FACE - 0.004, angle],
				],
				0.030
			)
		)


static func _mesh(metal: SurfaceTool) -> void:
	const PAIRS := 14
	for i in PAIRS:
		var angle := TAU * i / PAIRS
		for way: float in [-1.0, 1.0]:
			var end := angle + way * TAU / PAIRS
			var deep := 0.0 if way > 0.0 else 0.003
			(
				Shapes
				. spoke(
					metal,
					[
						[0.038, 0.0052, FACE - 0.010 - deep, angle],
						[0.110, 0.0048, FACE - 0.004 - deep, lerpf(angle, end, 0.55)],
						[RIM - 0.010, 0.0056, FACE - 0.012 - deep, end],
					],
					0.018
				)
			)


static func _lip_bolts(bright: SurfaceTool) -> void:
	for i in 28:
		var at := Vector2.from_angle(TAU * i / 28.0) * (RIM - 0.014)
		Shapes.stud(bright, at, 0.0034, FACE - 0.012, FACE - 0.001)


# Almost closed: a shallow dish with slanted slots.
static func _turbine(metal: SurfaceTool, dark: SurfaceTool) -> void:
	const BLADES := 20
	Shapes.lathe(dark, [[RIM - 0.012, FACE - 0.026], [0.05, FACE - 0.022]], AROUND, false)
	(
		Shapes
		. lathe(
			metal,
			[
				[RIM - 0.010, FACE - 0.012],
				[RIM - 0.014, FACE - 0.001],
				[RIM - 0.036, FACE + 0.002],
				[RIM - 0.040, FACE - 0.012],
			],
			AROUND,
			false
		)
	)
	for i in BLADES:
		var angle := TAU * i / BLADES
		(
			Shapes
			. spoke(
				metal,
				[
					[0.056, 0.0068, FACE - 0.002, angle],
					[0.110, 0.0108, FACE + 0.001, angle + 0.10],
					[RIM - 0.032, 0.0150, FACE - 0.002, angle + 0.24],
				],
				0.020
			)
		)
