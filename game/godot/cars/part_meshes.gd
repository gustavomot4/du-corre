# Wheels and exhausts that the player can put on, drawn by code, so they fit whatever
# body the generator makes. A wheel only depends on the size of the tyre's hole. An
# exhaust goes under the bumper and the skirts the car has on: the kit file says how low
# and how far back each of them reaches (`room` in art/cars/hatch-v3/kit.cjs).
# Wheels face +X, centred on the axle; tips face +Z, centred on the pipe.
extends RefCounted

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
	"six-hole"
]
const BIG := ["ten-spoke", "blade", "fan", "six-hole"]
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
}
const RIM_PAINT := [Color("c9cdd2"), 0.30, 0.82]
const EXHAUSTS := ["wide", "twin", "straight", "bazooka", "quad", "center", "side", "titanium"]
## Half the width and half the height of what each exhaust shows behind the car, and how
## far it reaches past the bumper, in metres. The empty style is the original pipe.
const TIPS := {
	"": [0.026, 0.024, 0.015],
	"wide": [0.060, 0.060, 0.035],
	"twin": [0.092, 0.046, 0.040],
	"straight": [0.050, 0.050, 0.055],
	"bazooka": [0.090, 0.090, 0.110],
	"quad": [0.093, 0.046, 0.040],
	"center": [0.104, 0.052, 0.045],
	"side": [0.098, 0.045, 0.016],
	"titanium": [0.054, 0.054, 0.065],
}
const BURNT: Array[Color] = [Color("b89a5c"), Color("7a4a78"), Color("33549a")]
## Between a tip and the bumper above it.
const BREATH := 0.006
## No tip hangs lower than this, which leaves some air under it with the car slammed.
const GROUND := 0.085
## The smallest a tip gets where the car leaves less room than it asks for.
const SMALLEST := 0.7
## Length of a tip, from its mouth to the pipe that brings it.
const TIP := 0.17
## The silencer: half its width and height, its length, and the furthest from the middle
## of the car that clears the rear tyres.
const CAN := Vector3(0.105, 0.052, 0.30)
const CAN_REACH := 0.45
## The silencer goes up behind the bumper, out of sight, but not into the boot.
const BOOT := 0.42

static var _made := {}


## Null for a name that is not here, which leaves the original in place.
static func wheel(style: String) -> ArrayMesh:
	if style not in WHEELS:
		return null
	if not _made.has(style):
		_made[style] = _build_wheel(style)
	return _made[style]


## `pipe` is the mouth of the original one and `exit` where it can leave by the side, both
## in the car. `room` says what the car has on: the styles of its `rear` and `skirts`, and
## in `fit` the measures from the kit file. The mesh sits at `pipe`. Null leaves the
## original in place.
static func exhaust(style: String, pipe: Vector3, exit: Vector3, room := {}) -> ArrayMesh:
	if style not in EXHAUSTS and not _hides_original(style, pipe, room):
		return null
	var on := [room.get("car", ""), room.get("rear", ""), room.get("skirts", "")]
	var key := "%s %s %s" % [style, pipe, on]
	if not _made.has(key):
		_made[key] = _build_exhaust(style, outlets(style, pipe, exit, room))
	return _made[key]


## Where the pipes of an exhaust end, looking out of them, from the original mouth.
static func mouths(style: String, pipe: Vector3, exit: Vector3, room := {}) -> Array[Transform3D]:
	var found: Array[Transform3D] = []
	for outlet in outlets(style, pipe, exit, room):
		found.append(outlet["at"])
	return found


## The groups of pipes of an exhaust: where each one ends, from the original mouth and
## looking out (`at`), how much it shrank to fit (`size`), how far up is what it hangs
## from (`above`) and its silencer (`lift`). `through` tells that it comes out of the
## skirt, not under it.
static func outlets(style: String, pipe: Vector3, exit: Vector3, room := {}) -> Array[Dictionary]:
	var found: Array[Dictionary] = []
	if style == "side":
		found.append(_side_outlet(exit, room))
	else:
		var sides := [pipe.x]
		if style == "quad":
			sides = [pipe.x, -pipe.x]
		elif style == "center":
			sides = [0.0]
		for x: float in sides:
			found.append(_rear_outlet(style, Vector3(x, pipe.y, pipe.z), room))
	for outlet in found:
		outlet["at"] = Transform3D(outlet["at"].basis, outlet["at"].origin - pipe)
	return found


# Right under the bumper the car has on, whatever the height of the original pipe.
static func _rear_outlet(style: String, pipe: Vector3, room: Dictionary) -> Dictionary:
	var tip: Array = TIPS.get(style, TIPS[""])
	var fit: Dictionary = room.get("fit", {})
	var bumper: Dictionary = fit.get("rear", {}).get(room.get("rear", ""), {})
	if bumper.is_empty():
		var bare := Transform3D(Basis.IDENTITY, pipe + Vector3(0.0, 0.0, tip[2]))
		var lift: float = tip[1] + CAN.y
		return {"at": bare, "size": 1.0, "above": tip[1] + 0.03, "lift": lift, "through": false}
	var low := INF
	var back := -INF
	for i in (bumper["low"] as Array).size():
		if absf(float(fit["from"]) + i * float(fit["step"]) - pipe.x) <= tip[0] + 0.01:
			low = minf(low, bumper["low"][i])
			back = maxf(back, bumper["back"][i])
	var size := clampf((low - BREATH - GROUND) / (2.0 * tip[1]), SMALLEST, 1.0)
	var y: float = low - BREATH - tip[1] * size
	if style.is_empty():
		y = minf(y, pipe.y)
	return {
		"at": Transform3D(Basis.IDENTITY, Vector3(pipe.x, y, back + tip[2])),
		"size": size,
		"above": low - y + 0.02,
		"lift": minf(low + 0.01 + CAN.y, BOOT - CAN.y) - y,
		"through": false,
	}


# Under the left sill, or the right one, before the rear wheel. A skirt that is too close
# to the ground lets the pipes out through it.
static func _side_outlet(exit: Vector3, room: Dictionary) -> Dictionary:
	var tip: Array = TIPS["side"]
	var way := signf(exit.x)
	var turned := Basis(Vector3(0.0, 0.0, -way), Vector3.UP, Vector3(way, 0.0, 0.0))
	var fit: Dictionary = room.get("fit", {})
	var rows: Array = fit.get("skirts", {}).get(room.get("skirts", ""), [])
	var at := exit
	var above := 0.10
	var through := false
	var low := rows.find_custom(func(out: float) -> bool: return out > 0.7)
	if low >= 0:
		var bottom := float(fit["low"]) + low * float(fit["rise"])
		at.y = bottom - BREATH - tip[1]
		through = at.y < GROUND + tip[1]
		if through:
			at.y = maxf(bottom + 0.012, GROUND) + tip[1]
		above = bottom - at.y + 0.03
		var out := 0.0
		for i in rows.size():
			var y := float(fit["low"]) + i * float(fit["rise"])
			if y < maxf(at.y + tip[1], bottom + 0.04):
				out = maxf(out, rows[i])
		at.x = way * (out + tip[2])
	return {
		"at": Transform3D(turned, at),
		"size": 1.0,
		"above": above,
		"lift": 0.0 if through else above + 0.02,
		"through": through,
	}


# A new bumper that comes down over the original pipe gets one like it further down.
static func _hides_original(style: String, pipe: Vector3, room: Dictionary) -> bool:
	if not style.is_empty() or str(room.get("rear", "")).is_empty() or not room.has("fit"):
		return false
	return _rear_outlet("", pipe, room)["at"].origin.y < pipe.y - 0.001


## How much a wheel drawn here grows or shrinks to go on a car: `wheel` is the radius of
## its tyre, the one of the hole and the width of the rim.
static func fit(style: String, wheel: Vector3) -> Vector3:
	var round_size := wheel.x / TYRE if style in BIG else wheel.y / RIM
	return Vector3(wheel.z / (2.0 * TYRE_HALF), round_size, round_size)


## The tyre of a big wheel; null when the original stays.
static func tyre(style: String) -> ArrayMesh:
	if style not in BIG:
		return null
	if not _made.has("tyre"):
		_made["tyre"] = _build_tyre()
	return _made["tyre"]


## What covers the wheel: the paint it is sold in, or the player's.
static func rim_paint(style: String, painted: Variant = null) -> StandardMaterial3D:
	var paint: Array = RIM_PAINTS.get(style, RIM_PAINT)
	if painted == null:
		return _metal(paint[0], paint[1], paint[2])
	var coat := _metal(painted, 0.3, 0.45)
	coat.clearcoat_enabled = true
	coat.clearcoat = 0.7
	coat.clearcoat_roughness = 0.12
	return coat


static func _build_tyre() -> ArrayMesh:
	const HOLE := BIG_RIM - 0.004
	const HALF := TYRE_HALF
	var rubber := _start()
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
	_lathe(rubber, rows, AROUND, false)
	var mesh := ArrayMesh.new()
	_add(mesh, rubber, _metal(Color("1a1a1b"), 0.92, 0.0))
	return mesh


static func _build_wheel(style: String) -> ArrayMesh:
	var metal := _start()
	var dark := _start()
	var bright := _start()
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
	var mesh := ArrayMesh.new()
	_add(mesh, metal, rim_paint(style))
	_add(mesh, dark, _metal(Color("08090a"), 0.75, 0.0))
	_add(mesh, bright, _metal(Color("e6e9ec"), 0.12, 0.95))
	return mesh


# Deep in the barrel, behind a wide polished lip.
static func _deep_dish(metal: SurfaceTool, bright: SurfaceTool) -> void:
	const DEEP := FACE - 0.040
	_lathe(
		metal,
		[[RIM - 0.034, DEEP - 0.030], [RIM - 0.038, DEEP - 0.002], [RIM - 0.050, DEEP + 0.002]],
		AROUND,
		false
	)
	_lathe(bright, [[RIM - 0.013, DEEP - 0.012], [RIM - 0.036, DEEP - 0.016]], AROUND, false)
	for i in 5:
		for half: float in [-0.105, 0.105]:
			var angle := TAU * i / 5.0 + PI * 0.5 + half
			_spoke(
				metal,
				[
					[0.036, 0.013, DEEP + 0.008, angle - half * 0.3],
					[0.095, 0.0115, DEEP + 0.006, angle],
					[RIM - 0.036, 0.014, DEEP - 0.002, angle],
				],
				0.026
			)
	for i in 20:
		var at := Vector2.from_angle(TAU * i / 20.0) * (RIM - 0.045)
		_stud(bright, at, 0.0036, DEEP - 0.002, DEEP + 0.006)


# A plain white disc with eight windows, made to survive a ditch.
static func _rally(metal: SurfaceTool, dark: SurfaceTool) -> void:
	_lathe(dark, [[RIM - 0.012, FACE - 0.034], [0.05, FACE - 0.030]], AROUND, false)
	_lathe(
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
	_lathe(metal, [[0.118, FACE - 0.026], [0.113, FACE - 0.006], [0.05, FACE]], AROUND, false)
	for i in 8:
		var angle := TAU * i / 8.0
		_spoke(
			metal,
			[
				[0.106, 0.026, FACE - 0.006, angle],
				[0.136, 0.024, FACE - 0.005, angle],
				[RIM - 0.020, 0.037, FACE - 0.005, angle],
			],
			0.022
		)


# Seven arms that open in two before the rim, from when that was the future.
static func _snowflake(metal: SurfaceTool) -> void:
	for i in 7:
		var angle := TAU * i / 7.0 + PI * 0.5
		_spoke(
			metal,
			[[0.040, 0.012, FACE - 0.004, angle], [0.112, 0.0085, FACE + 0.001, angle]],
			0.024
		)
		for way: float in [-1.0, 1.0]:
			_spoke(
				metal,
				[
					[0.106, 0.0075, FACE + 0.0005, angle],
					[0.142, 0.0070, FACE, angle + way * 0.14],
					[RIM - 0.010, 0.0085, FACE - 0.006, angle + way * 0.33],
				],
				0.021
			)


# Two crossed layers of wire and a spinner in the middle.
static func _wire(metal: SurfaceTool, bright: SurfaceTool) -> void:
	const PAIRS := 24
	for i in PAIRS:
		var angle := TAU * i / PAIRS
		for way: float in [-1.0, 1.0]:
			var deep := 0.012 if way > 0.0 else 0.030
			_spoke(
				metal,
				[
					[0.030, 0.0017, FACE + 0.008 - deep, angle],
					[RIM - 0.010, 0.0017, FACE - 0.004 - deep, angle + way * 0.36],
				],
				0.0034
			)
	_lathe(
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
	for i in 3:
		var angle := TAU * i / 3.0 + PI * 0.5
		_spoke(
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
		_spoke(
			metal,
			[
				[0.040, halves[0], FACE - dish, angle],
				[0.095, halves[1], FACE - dish * 0.6, angle],
				[lerpf(0.095, rim, 0.62), halves[2], FACE - dish * 0.1, angle],
				[rim - 0.010, halves[3], FACE - 0.002, angle],
			],
			0.030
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
			_spoke(metal, stations, 0.030)
			var edge := []
			for station: Array in stations:
				edge.append([station[0], 0.0024, station[2] + 0.0012, station[3] + side * 0.012])
			_spoke(bright, edge, 0.004)


# Thin vanes, bent like the ones of a fan.
static func _fan(metal: SurfaceTool, rim: float) -> void:
	const VANES := 18
	for i in VANES:
		var angle := TAU * i / VANES
		_spoke(
			metal,
			[
				[0.050, 0.0056, FACE - 0.004, angle],
				[0.105, 0.0056, FACE + 0.002, angle + 0.10],
				[0.165, 0.0066, FACE + 0.002, angle + 0.27],
				[rim - 0.010, 0.0090, FACE - 0.004, angle + 0.50],
			],
			0.026
		)


# The hole that the tyre sits on, and the lip that catches the light.
static func _barrel(inside: SurfaceTool, lip: SurfaceTool, rim: float) -> void:
	_lathe(inside, [[rim - 0.012, FACE - 0.012], [rim - 0.016, BARREL]], AROUND, true)
	_lathe(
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


static func _hub(
	metal: SurfaceTool, dark: SurfaceTool, bright: SurfaceTool, radius: float, deep := 0.0
) -> void:
	var face := FACE - deep
	_lathe(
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
	_lathe(dark, [[0.024, face], [0.022, face + 0.004], [0.0, face + 0.005]], 24, false)
	for i in 4:
		var at := Vector2.from_angle(TAU * (i + 0.5) / 4.0) * (radius * 0.68)
		_stud(bright, at, 0.0055, face - 0.002, face + 0.009)


# A pressed disc with round holes, as it came from the factory under the hubcap.
static func _steel(metal: SurfaceTool, dark: SurfaceTool, bright: SurfaceTool) -> void:
	_lathe(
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
	for i in 10:
		var at := Vector2.from_angle(TAU * i / 10.0) * (RIM - 0.064)
		_stud(dark, at, 0.0135, FACE - 0.020, FACE - 0.0095)
	for i in 4:
		var at := Vector2.from_angle(TAU * (i + 0.5) / 4.0) * 0.047
		_stud(bright, at, 0.006, FACE - 0.006, FACE + 0.008)


static func _star(metal: SurfaceTool) -> void:
	for i in 5:
		var angle := TAU * i / 5.0 + PI * 0.5
		_spoke(
			metal,
			[
				[0.040, 0.030, FACE - 0.002, angle],
				[0.095, 0.021, FACE + 0.004, angle],
				[0.150, 0.020, FACE + 0.002, angle],
				[RIM - 0.010, 0.032, FACE - 0.004, angle],
			],
			0.030
		)


static func _mesh(metal: SurfaceTool) -> void:
	const PAIRS := 14
	for i in PAIRS:
		var angle := TAU * i / PAIRS
		for way: float in [-1.0, 1.0]:
			var end := angle + way * TAU / PAIRS
			var deep := 0.0 if way > 0.0 else 0.003
			_spoke(
				metal,
				[
					[0.038, 0.0052, FACE - 0.010 - deep, angle],
					[0.110, 0.0048, FACE - 0.004 - deep, lerpf(angle, end, 0.55)],
					[RIM - 0.010, 0.0056, FACE - 0.012 - deep, end],
				],
				0.018
			)


static func _lip_bolts(bright: SurfaceTool) -> void:
	for i in 28:
		var at := Vector2.from_angle(TAU * i / 28.0) * (RIM - 0.014)
		_stud(bright, at, 0.0034, FACE - 0.012, FACE - 0.001)


# Almost closed: a shallow dish with slanted slots.
static func _turbine(metal: SurfaceTool, dark: SurfaceTool) -> void:
	const BLADES := 20
	_lathe(dark, [[RIM - 0.012, FACE - 0.026], [0.05, FACE - 0.022]], AROUND, false)
	_lathe(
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
	for i in BLADES:
		var angle := TAU * i / BLADES
		_spoke(
			metal,
			[
				[0.056, 0.0068, FACE - 0.002, angle],
				[0.110, 0.0108, FACE + 0.001, angle + 0.10],
				[RIM - 0.032, 0.0150, FACE - 0.002, angle + 0.24],
			],
			0.020
		)


static func _build_exhaust(style: String, places: Array[Dictionary]) -> ArrayMesh:
	var metal := _start()
	var dark := _start()
	var burnt: Array[SurfaceTool] = [_start(), _start(), _start()]
	var tools: Array[SurfaceTool] = [metal, dark]
	tools.append_array(burnt)
	for place in places:
		var own: Array[SurfaceTool] = []
		for i in tools.size():
			own.append(_start())
		_tips(style, own[0], own[1], own.slice(2), place["size"])
		var at: Transform3D = place["at"]
		_run_back(style, own[0], own[1], place)
		for i in tools.size():
			own[i].index()
			var made := own[i].commit()
			if made.get_surface_count() > 0:
				tools[i].append_from(made, 0, at)
	var color := _metal(Color("dfe3e7"), 0.13, 0.95)
	if style == "straight":
		# Bare steel that has been hot.
		color = _metal(Color("6b625c"), 0.42, 0.8)
	var mesh := ArrayMesh.new()
	_add(mesh, metal, color)
	_add(mesh, dark, _metal(Color("060607"), 0.9, 0.0))
	for i in burnt.size():
		_add(mesh, burnt[i], _metal(BURNT[i], 0.24, 0.9))
	return mesh


# What shows behind the car. The mouths are at zero and look back.
static func _tips(
	style: String, metal: SurfaceTool, dark: SurfaceTool, burnt: Array, size: float
) -> void:
	match style:
		"wide":
			_pipe(metal, dark, Vector2.ZERO, 0.054 * size, 0.0, 0.0)
		"twin":
			_oval(metal, dark, size)
			for side: float in [-1.0, 1.0]:
				_pipe(metal, dark, Vector2(0.046 * side, 0.0) * size, 0.035 * size, 0.0, 0.0)
		"straight":
			_pipe(metal, dark, Vector2.ZERO, 0.044 * size, 0.0, 0.045)
		"bazooka":
			_pipe(metal, dark, Vector2.ZERO, 0.082 * size, 0.0, 0.0, -0.27)
		"quad":
			for side: float in [-1.0, 1.0]:
				_pipe(metal, dark, Vector2(0.047 * side, 0.0) * size, 0.041 * size, 0.0, 0.012)
		"center":
			for side: float in [-1.0, 1.0]:
				_pipe(metal, dark, Vector2(0.052 * side, 0.0) * size, 0.046 * size, 0.0, 0.0)
		"side":
			for along: float in [-0.052, 0.052]:
				_pipe(metal, dark, Vector2(along, 0.0), 0.040, 0.0, 0.0)
		"titanium":
			_pipe(metal, dark, Vector2.ZERO, 0.047 * size, -0.067, 0.0)
			# The heat paints it in bands, straw first and blue at the mouth.
			for i in burnt.size():
				var from := -0.068 + 0.022 * i
				_tube(burnt[i], (0.0485 + 0.0012 * i) * size, from, from + 0.024)
			_pipe(burnt[2], dark, Vector2.ZERO, 0.0485 * size, 0.0, 0.0, -0.012)
		_:
			_pipe(metal, dark, Vector2.ZERO, 0.021, 0.0, 0.0)


# From the tips up to the silencer behind the bumper, and the strap that holds them.
static func _run_back(
	style: String, metal: SurfaceTool, dark: SurfaceTool, place: Dictionary
) -> void:
	var tip: Array = TIPS.get(style, TIPS[""])
	var size: float = place["size"]
	var start := -0.24 if style == "bazooka" else -TIP + 0.03
	var twins: Array = [-0.5, 0.5] if style in ["quad", "center", "side", "twin"] else [0.0]
	for side: float in twins:
		var at := Vector2(tip[0] * side * size, 0.0)
		_bend(metal, at, 0.024 * size, Vector2(start - 0.18, start + 0.01), place["lift"])
	_can(metal, start - 0.16, size, place["lift"])
	if place["through"]:
		_collar(dark, tip)
		return
	var strap := Vector3(0.012, float(place["above"]), 0.016)
	_block(dark, Vector3(0.0, strap.y * 0.5, -0.10), strap)


# Plain tube along +Z, without an end.
static func _tube(tool: SurfaceTool, radius: float, from: float, to: float) -> void:
	var rings: Array[PackedVector3Array] = []
	for z: float in [from, to]:
		var ring := PackedVector3Array()
		for i in 28:
			var way := Vector2.from_angle(TAU * i / 28.0) * radius
			ring.append(Vector3(way.x, way.y, z))
		rings.append(ring)
	_band(tool, rings[0], rings[1], Vector3.ZERO, false)


# A pipe along Z that comes down from `lift` to where the tips are.
static func _bend(
	metal: SurfaceTool, at: Vector2, radius: float, along: Vector2, lift: float
) -> void:
	const STEPS := 10
	const SIDES := 20
	var rings: Array[PackedVector3Array] = []
	var middles := PackedVector3Array()
	for step in STEPS + 1:
		var t := float(step) / STEPS
		var y := at.y + lift * (1.0 - smoothstep(0.1, 0.9, t))
		middles.append(Vector3(at.x, y, lerpf(along.x, along.y, t)))
	for step in STEPS + 1:
		var way := middles[mini(step + 1, STEPS)] - middles[maxi(step - 1, 0)]
		var up := way.cross(Vector3.RIGHT).normalized()
		var ring := PackedVector3Array()
		for i in SIDES:
			var around := Vector2.from_angle(TAU * i / SIDES) * radius
			ring.append(middles[step] + Vector3.RIGHT * around.x + up * around.y)
		rings.append(ring)
	for step in STEPS:
		var middle := (middles[step] + middles[step + 1]) * 0.5
		_band(metal, rings[step], rings[step + 1], middle, false)


# Flattened can along +Z, closed, that ends at `to`, that much higher than the tips.
static func _can(metal: SurfaceTool, to: float, size: float, lift: float) -> void:
	var ring := func(grow: float, z: float) -> PackedVector3Array:
		var out := PackedVector3Array()
		for i in 36:
			var way := Vector2.from_angle(TAU * i / 36.0)
			var flat := signf(way.x) * pow(absf(way.x), 0.7)
			out.append(Vector3(flat * CAN.x * grow, way.y * CAN.y * grow * size + lift, z))
		return out
	var from := to - CAN.z
	var rings := [ring.call(0.86, from), ring.call(1.0, from + 0.016)]
	rings.append_array([ring.call(1.0, to - 0.016), ring.call(0.86, to)])
	for i in 3:
		_band(metal, rings[i], rings[i + 1], Vector3(0.0, lift, 0.0), false)
	_cap(metal, rings[0], Vector3.FORWARD)
	_cap(metal, rings[3], Vector3.BACK)


# The plate around pipes that come out through a skirt.
static func _collar(dark: SurfaceTool, tip: Array) -> void:
	var size := Vector3(tip[0] * 2.0 + 0.024, tip[1] * 2.0 + 0.020, 0.05)
	_block(dark, Vector3(0.0, 0.0, -tip[2] - 0.022), size)


static func _block(tool: SurfaceTool, middle: Vector3, size: Vector3) -> void:
	for axis in 3:
		for way: float in [-1.0, 1.0]:
			var normal := Vector3.ZERO
			normal[axis] = way
			var across := Vector3.ZERO
			across[(axis + 1) % 3] = size[(axis + 1) % 3] * 0.5
			var over := Vector3.ZERO
			over[(axis + 2) % 3] = size[(axis + 2) % 3] * 0.5
			var face := middle + normal * size * 0.5
			var corners := [face - across - over, face + across - over]
			corners.append_array([face + across + over, face - across + over])
			_quad(tool, corners, [normal, normal, normal, normal])


# Tube along +Z. `slant` pushes its top further back than its bottom.
static func _pipe(
	metal: SurfaceTool,
	dark: SurfaceTool,
	at: Vector2,
	radius: float,
	end: float,
	slant: float,
	start := INF
) -> void:
	const SIDES := 28
	if start == INF:
		start = end - TIP
	var ring := func(r: float, z: float, lean: float) -> PackedVector3Array:
		var out := PackedVector3Array()
		for i in SIDES:
			var way := Vector2.from_angle(TAU * i / SIDES)
			out.append(Vector3(at.x + way.x * r, at.y + way.y * r, z + way.y * lean))
		return out
	var middle := Vector3(at.x, at.y, 0.0)
	var lip := radius * 0.09
	var outer := [
		ring.call(radius * 0.9, start, 0.0),
		ring.call(radius, end - 0.02, slant * 0.8),
		ring.call(radius + lip, end - 0.006, slant),
		ring.call(radius + lip * 0.5, end, slant),
		ring.call(radius - lip, end - 0.003, slant),
	]
	for i in outer.size() - 1:
		_band(metal, outer[i], outer[i + 1], middle, false)
	_band(dark, outer[-1], ring.call(radius - lip, end - 0.07, 0.0), middle, true)
	_cap(dark, ring.call(radius - lip, end - 0.045, 0.0), Vector3.BACK)


# The flattened can that a double tip comes out of.
static func _oval(metal: SurfaceTool, dark: SurfaceTool, size: float) -> void:
	const SIDES := 36
	var ring := func(grow: float, z: float) -> PackedVector3Array:
		var out := PackedVector3Array()
		for i in SIDES:
			var way := Vector2.from_angle(TAU * i / SIDES)
			var x := 0.046 * signf(way.x) if absf(way.x) > 0.001 else 0.0
			out.append(Vector3(x + way.x * (0.042 + grow), way.y * (0.042 + grow), 0.0) * size)
			out[i].z = z
		return out
	var rows := [[-0.006, -TIP - 0.03], [0.0, -TIP], [0.0, -0.043], [-0.006, -0.035]]
	for i in 3:
		var near: PackedVector3Array = ring.call(rows[i][0], rows[i][1])
		_band(metal, near, ring.call(rows[i + 1][0], rows[i + 1][1]), Vector3.ZERO, false)
	_cap(dark, ring.call(-0.006, -0.035), Vector3.BACK)
	_cap(metal, ring.call(-0.006, -TIP - 0.03), Vector3.FORWARD)


static func _start() -> SurfaceTool:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	return tool


static func _add(mesh: ArrayMesh, tool: SurfaceTool, material: Material) -> void:
	var before := mesh.get_surface_count()
	tool.index()
	tool.commit(mesh)
	if mesh.get_surface_count() > before:
		mesh.surface_set_material(before, material)


static func _metal(color: Color, roughness: float, metallic: float) -> StandardMaterial3D:
	var out := StandardMaterial3D.new()
	out.albedo_color = color
	out.roughness = roughness
	out.metallic = metallic
	return out


# Spins [radius, x] rows around the axle. Smooth around it, sharp from one row
# to the next. `inward` faces the axle instead of away from it.
static func _lathe(tool: SurfaceTool, rows: Array, sides: int, inward: bool) -> void:
	for i in rows.size() - 1:
		var from := Vector2(rows[i][0], rows[i][1])
		var to := Vector2(rows[i + 1][0], rows[i + 1][1])
		# Rows go from the outside in, so the face looks out along +X.
		var slope := Vector2(to.y - from.y, from.x - to.x).normalized()
		if inward:
			slope = Vector2(-absf(slope.x), slope.y)
		for k in sides:
			var a := Vector2.from_angle(TAU * k / sides)
			var b := Vector2.from_angle(TAU * (k + 1) / sides)
			var quad := [
				Vector3(from.y, a.y * from.x, a.x * from.x),
				Vector3(from.y, b.y * from.x, b.x * from.x),
				Vector3(to.y, b.y * to.x, b.x * to.x),
				Vector3(to.y, a.y * to.x, a.x * to.x),
			]
			var na := Vector3(slope.y, a.y * slope.x, a.x * slope.x)
			var nb := Vector3(slope.y, b.y * slope.x, b.x * slope.x)
			_quad(tool, quad, [na, nb, nb, na])


# Short cylinder facing +X.
static func _stud(tool: SurfaceTool, at: Vector2, radius: float, back: float, top: float) -> void:
	const SIDES := 10
	for i in SIDES:
		var a := Vector2.from_angle(TAU * i / SIDES)
		var b := Vector2.from_angle(TAU * (i + 1) / SIDES)
		var pa := at + a * radius
		var pb := at + b * radius
		var na := Vector3(0, a.y, a.x)
		var nb := Vector3(0, b.y, b.x)
		_quad(
			tool,
			[
				Vector3(back, pa.y, pa.x),
				Vector3(back, pb.y, pb.x),
				Vector3(top, pb.y, pb.x),
				Vector3(top, pa.y, pa.x),
			],
			[na, nb, nb, na]
		)
		_triangle(
			tool,
			[Vector3(top, at.y, at.x), Vector3(top, pa.y, pa.x), Vector3(top, pb.y, pb.x)],
			[Vector3.RIGHT, Vector3.RIGHT, Vector3.RIGHT]
		)


# Bar through [radius, half width, front x, angle] stations, with bevelled front
# edges so that it catches light from the side.
static func _spoke(tool: SurfaceTool, stations: Array, thick: float) -> void:
	var rings := []
	for station: Array in stations:
		var way := Vector2.from_angle(station[3])
		var side := way.orthogonal()
		var middle: Vector2 = way * station[0]
		var half: float = station[1]
		var front: float = station[2]
		var bevel := minf(half * 0.45, 0.006)
		var ring := []
		for corner: Vector2 in [
			Vector2(-half, front - thick),
			Vector2(-half, front - bevel),
			Vector2(-half + bevel, front),
			Vector2(half - bevel, front),
			Vector2(half, front - bevel),
			Vector2(half, front - thick),
		]:
			var flat := middle + side * corner.x
			ring.append(Vector3(corner.y, flat.y, flat.x))
		rings.append(ring)
	for i in rings.size() - 1:
		var near: Array = rings[i]
		var far: Array = rings[i + 1]
		var core: Vector3 = (near[0] + near[5] + far[0] + far[5]) * 0.25
		for k in 5:
			var quad := [near[k], near[k + 1], far[k + 1], far[k]]
			var normal: Vector3 = (quad[1] - quad[0]).cross(quad[3] - quad[0]).normalized()
			var middle: Vector3 = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25
			if normal.dot(middle - core) < 0.0:
				normal = -normal
			_quad(tool, quad, [normal, normal, normal, normal])


# Wall between two rings of the same size around the line through `middle`
# along Z.
static func _band(
	tool: SurfaceTool,
	near: PackedVector3Array,
	far: PackedVector3Array,
	middle: Vector3,
	inward: bool
) -> void:
	var count := near.size()
	var normal_at := func(i: int) -> Vector3:
		var around := near[(i + 1) % count] - near[posmod(i - 1, count)]
		var normal := around.cross(far[i] - near[i]).normalized()
		var out := (near[i] + far[i]) * 0.5 - middle
		out.z = 0.0
		return normal if (normal.dot(out) > 0.0) != inward else -normal
	for i in count:
		var next := (i + 1) % count
		var a: Vector3 = normal_at.call(i)
		var b: Vector3 = normal_at.call(next)
		_quad(tool, [near[i], near[next], far[next], far[i]], [a, b, b, a])


static func _cap(tool: SurfaceTool, ring: PackedVector3Array, normal: Vector3) -> void:
	var middle := Vector3.ZERO
	for point in ring:
		middle += point / ring.size()
	for i in ring.size():
		_triangle(tool, [middle, ring[i], ring[(i + 1) % ring.size()]], [normal, normal, normal])


static func _quad(tool: SurfaceTool, at: Array, normals: Array) -> void:
	_triangle(tool, [at[0], at[1], at[2]], [normals[0], normals[1], normals[2]])
	_triangle(tool, [at[0], at[2], at[3]], [normals[0], normals[2], normals[3]])


# Puts the corners in Godot's clockwise order for the side the normals face.
static func _triangle(tool: SurfaceTool, at: Array, normals: Array) -> void:
	var face: Vector3 = (at[2] - at[0]).cross(at[1] - at[0])
	if face.is_zero_approx():
		return
	var order := [0, 1, 2] if face.dot(normals[0] + normals[1] + normals[2]) > 0.0 else [0, 2, 1]
	for i: int in order:
		tool.set_normal(normals[i])
		tool.add_vertex(at[i])
