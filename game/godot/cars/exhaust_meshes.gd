# Exhausts that the player can put on, drawn by code. They go under the bumper and the
# skirts the car has on: the kit file says how low and how far back each of them reaches
# (`room` in art/cars/hatch-v3/kit.cjs). Tips face +Z, centred on the pipe.
extends RefCounted

const Shapes := preload("res://cars/shapes.gd")
const Kept := preload("res://shared/kept.gd")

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

static var _made := Kept.new()


## `pipe` is the mouth of the original one and `exit` where it can leave by the side, both
## in the car. `room` says what the car has on: the styles of its `rear` and `skirts`, and
## in `fit` the measures from the kit file. The mesh sits at `pipe`. Null leaves the
## original in place.
static func exhaust(style: String, pipe: Vector3, exit: Vector3, room := {}) -> ArrayMesh:
	if style not in EXHAUSTS and not _hides_original(style, pipe, room):
		return null
	var on := [room.get("car", ""), room.get("rear", ""), room.get("skirts", "")]
	var key := "%s %s %s" % [style, pipe, on]
	return _made.take(
		key, func() -> ArrayMesh: return _build_exhaust(style, outlets(style, pipe, exit, room))
	)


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


static func _build_exhaust(style: String, places: Array[Dictionary]) -> ArrayMesh:
	var metal := Shapes.start()
	var dark := Shapes.start()
	var burnt: Array[SurfaceTool] = [Shapes.start(), Shapes.start(), Shapes.start()]
	var tools: Array[SurfaceTool] = [metal, dark]
	tools.append_array(burnt)
	for place in places:
		var own: Array[SurfaceTool] = []
		for i in tools.size():
			own.append(Shapes.start())
		_tips(style, own[0], own[1], own.slice(2), place["size"])
		var at: Transform3D = place["at"]
		_run_back(style, own[0], own[1], place)
		for i in tools.size():
			own[i].index()
			var made := own[i].commit()
			if made.get_surface_count() > 0:
				tools[i].append_from(made, 0, at)
	var color := Shapes.metal(Color("dfe3e7"), 0.13, 0.95)
	if style == "straight":
		# Bare steel that has been hot.
		color = Shapes.metal(Color("6b625c"), 0.42, 0.8)
	var mesh := ArrayMesh.new()
	Shapes.add(mesh, metal, color)
	Shapes.add(mesh, dark, Shapes.metal(Color("060607"), 0.9, 0.0))
	for i in burnt.size():
		Shapes.add(mesh, burnt[i], Shapes.metal(BURNT[i], 0.24, 0.9))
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
				Shapes.tube(burnt[i], (0.0485 + 0.0012 * i) * size, from, from + 0.024)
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
	Shapes.block(dark, Vector3(0.0, strap.y * 0.5, -0.10), strap)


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
		Shapes.band(metal, rings[step], rings[step + 1], middle, false)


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
		Shapes.band(metal, rings[i], rings[i + 1], Vector3(0.0, lift, 0.0), false)
	Shapes.cap(metal, rings[0], Vector3.FORWARD)
	Shapes.cap(metal, rings[3], Vector3.BACK)


# The plate around pipes that come out through a skirt.
static func _collar(dark: SurfaceTool, tip: Array) -> void:
	var size := Vector3(tip[0] * 2.0 + 0.024, tip[1] * 2.0 + 0.020, 0.05)
	Shapes.block(dark, Vector3(0.0, 0.0, -tip[2] - 0.022), size)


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
		Shapes.band(metal, outer[i], outer[i + 1], middle, false)
	Shapes.band(dark, outer[-1], ring.call(radius - lip, end - 0.07, 0.0), middle, true)
	Shapes.cap(dark, ring.call(radius - lip, end - 0.045, 0.0), Vector3.BACK)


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
		Shapes.band(metal, near, ring.call(rows[i + 1][0], rows[i + 1][1]), Vector3.ZERO, false)
	Shapes.cap(dark, ring.call(-0.006, -0.035), Vector3.BACK)
	Shapes.cap(metal, ring.call(-0.006, -TIP - 0.03), Vector3.FORWARD)
