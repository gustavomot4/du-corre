# The body of a traffic car for whoever is next to it, from the same measures as
# the plain one: rounded sheet, bumpers that stick out, lips around the wheel
# arches, wheels with a rim set into the tyre and mirrors with a shape.
extends RefCounted

const SmoothLine := preload("res://world/smooth_line.gd")
const BODY := 1.0
const CAP := 0.85
const MIRROR := 0.75
const WHEEL := 0.6
const INSIDE := 0.4
const WHEEL_SIDES := 26
## The tyre and the rim from the inner edge to the hub: how far in from the
## outer face, m, and the share of the radius.
const WHEEL_CUT: Array[Vector2] = [
	Vector2(0.014, 0.995),
	Vector2(0.003, 0.955),
	Vector2(0.0, 0.86),
	Vector2(0.006, 0.71),
	Vector2(0.003, 0.68),
	Vector2(0.030, 0.62),
	Vector2(0.040, 0.52),
	Vector2(0.026, 0.22),
	Vector2(0.020, 0.0),
]
## How far in a wheel well goes, as a share of half the width.
const WELL := 0.6
## How far a bumper sticks out ahead and to the sides, m.
const BUMPER := Vector2(0.045, 0.012)

var tool: SurfaceTool
var half := 0.84
var big := false
var tumble := 0.76
var _lines: Array[SmoothLine] = []
var _stations := PackedFloat32Array()
var _front := 0.0
var _rear := 0.0
var _bumper_top := 0.50


func _init(into: SurfaceTool, shape: Dictionary, half_width: float, bus: bool) -> void:
	tool = into
	half = half_width
	big = bus
	tumble = shape["tumble"]
	_bumper_top = 0.62 if bus else 0.50
	var skin: Array = shape["skin"]
	var z := PackedFloat32Array()
	for station: Array in skin:
		z.append(station[0])
	# The lower edge runs straight across the ends.
	var least := INF
	for station: Array in skin:
		least = minf(least, station[1])
	for column in range(1, 5):
		var values := PackedFloat32Array()
		for station: Array in skin:
			var value: float = station[column]
			values.append(minf(value, least + 0.09) if column == 1 else value)
		_lines.append(SmoothLine.new(z, values))
	_front = z[0]
	_rear = z[-1]
	var step := 0.5 if bus else 0.085
	for i in z.size() - 1:
		var parts := ceili((z[i + 1] - z[i]) / step)
		for part in parts:
			_stations.append(lerpf(z[i], z[i + 1], float(part) / parts))
	_stations.append(_rear)


func skin() -> void:
	var rings: Array[PackedVector3Array] = []
	var marks: Array[PackedVector3Array] = []
	for z in _stations:
		var ring := PackedVector3Array()
		var mark := PackedVector3Array()
		_section(z, ring, mark)
		rings.append(ring)
		marks.append(mark)
	var normals := _normals(rings)
	var count := rings[0].size()
	for i in rings.size() - 1:
		for j in count - 1:
			for corner: Vector2i in [
				Vector2i(0, 0),
				Vector2i(1, 0),
				Vector2i(1, 1),
				Vector2i(0, 0),
				Vector2i(1, 1),
				Vector2i(0, 1)
			]:
				var a := i + corner.x
				var b := j + corner.y
				_put(rings[a][b], normals[a][b], marks[a][b], BODY)
	_cap(rings[0], normals[0], marks[0], -1.0)
	_cap(rings[-1], normals[-1], marks[-1], 1.0)


## The edge of the sheet around a wheel, folded in, and the dark well behind it.
func arch(z: float, radius: float, cut: float) -> void:
	const STEPS := 22
	for side: float in [-1.0, 1.0]:
		var rows: Array[PackedVector3Array] = []
		var well: Array[PackedVector3Array] = []
		for i in STEPS + 1:
			var turn := lerpf(-0.42, PI + 0.42, float(i) / STEPS)
			var way := Vector2(cos(turn), sin(turn))
			var row := PackedVector3Array()
			for rim: Vector2 in [
				Vector2(0.034, 0.0),
				Vector2(0.024, 0.009),
				Vector2(0.008, 0.010),
				Vector2(0.006, -0.07)
			]:
				var place := Vector2(z, radius) + way * (cut + rim.x)
				var out := _side_at(place.x, place.y) + rim.y
				row.append(Vector3(side * out, place.y, place.x))
			rows.append(row)
			var edge := row[-1]
			well.append(PackedVector3Array([edge, Vector3(side * half * WELL, edge.y, edge.z)]))
		_sheet(rows, side < 0.0, Vector3(-0.5, -0.4, 0.0), BODY)
		_sheet(well, side < 0.0, Vector3(-1.0, 0.0, 0.0), INSIDE)


func wheel(side: float, z: float, radius: float, steers: bool) -> void:
	var out := half - 0.03
	var wide := 0.3 if big else 0.19
	var mark := Vector3(radius, z, 1.0 if steers else 0.0)
	var cut: Array[Vector2] = [Vector2(wide, 0.97), Vector2(wide - 0.02, 1.0), Vector2(0.03, 1.0)]
	cut.append_array(WHEEL_CUT)
	var rows: Array[PackedVector3Array] = []
	for i in WHEEL_SIDES + 1:
		var turn := TAU * i / WHEEL_SIDES
		var row := PackedVector3Array()
		for ring in cut:
			var far := ring.y * radius
			row.append(
				Vector3(side * (out - ring.x), radius + sin(turn) * far, z + cos(turn) * far)
			)
		rows.append(row)
	_sheet(rows, side < 0.0, mark, WHEEL)


## A mirror on its arm, `at` the middle of it.
func mirror(at: Vector3, size: Vector3) -> void:
	const AROUND := 14
	var side := signf(at.x)
	var rows: Array[PackedVector3Array] = []
	for i in AROUND + 1:
		var turn := TAU * i / AROUND
		var row := PackedVector3Array()
		# From the glass, flat, to the round front of the shell.
		for ring: Vector2 in [
			Vector2(0.5, 0.0),
			Vector2(0.5, 0.88),
			Vector2(0.46, 1.0),
			Vector2(0.1, 0.98),
			Vector2(-0.25, 0.80),
			Vector2(-0.44, 0.45),
			Vector2(-0.5, 0.0)
		]:
			# Rounder than a box, squarer than an egg.
			var x := signf(cos(turn)) * pow(absf(cos(turn)), 0.6)
			var y := signf(sin(turn)) * pow(absf(sin(turn)), 0.6)
			row.append(at + Vector3(x * ring.y * 0.5, y * ring.y * 0.5, ring.x) * size)
		rows.append(row)
	_sheet(rows, false, Vector3(-1, 0, 0), MIRROR)
	var root := Vector3(side * (half * 0.93), at.y - size.y * 0.25, at.z - 0.01)
	_box((at + root) * 0.5 - Vector3(0, size.y * 0.1, 0), Vector3(absf(at.x - root.x), 0.03, 0.04))


# How far out the side of the car is at a height.
func _side_at(z: float, y: float) -> float:
	var low := _lines[0].at(z)
	return _flank(low, _lines[1].at(z), half * _lines[3].at(z)).at(maxf(y, low))


func _flank(low: float, belt: float, wide: float) -> SmoothLine:
	var foot := 0.97 if big else 0.90
	var waist := 0.995 if big else 0.945
	return SmoothLine.new(
		PackedFloat32Array(
			[
				low,
				low + 0.06,
				lerpf(low, belt, 0.32),
				lerpf(low, belt, 0.55),
				lerpf(low, belt, 0.82),
				lerpf(low, belt, 0.95),
				belt
			]
		),
		PackedFloat32Array(
			[
				foot * wide,
				lerpf(foot, 1.0, 0.6) * wide,
				0.995 * wide,
				wide,
				lerpf(waist, 1.0, 0.75) * wide,
				lerpf(waist, 1.0, 0.3) * wide,
				waist * wide
			]
		)
	)


# One cross-section, from the right sill over the roof to the left one, with the
# same marks as the plain body.
func _section(z: float, ring: PackedVector3Array, mark: PackedVector3Array) -> void:
	var low := _lines[0].at(z)
	var belt := _lines[1].at(z)
	var tall := maxf(_lines[2].at(z) - belt, 0.0)
	var wide := half * _lines[3].at(z)
	var waist := 0.995 if big else 0.945
	var flank := _flank(low, belt, wide)
	var half_ring := PackedVector3Array()
	var half_mark := PackedVector3Array()
	var from_end := minf(z - _front, _rear - z)
	var ahead := -1.0 if z < 0.5 * (_front + _rear) else 1.0
	var levels := PackedFloat32Array()
	for i in 5:
		levels.append(lerpf(low, _bumper_top, i / 4.0))
	for i in 8:
		levels.append(lerpf(_bumper_top + 0.014, belt, i / 7.0))
	for i in levels.size():
		var y := levels[i]
		var out := flank.at(y)
		var push := 0.0
		if i < 5:
			# Round at the bottom, sharp on top.
			var round_it := 1.0 - pow(1.0 - minf(i / 2.0, 1.0), 2.0)
			push = BUMPER.x * (1.0 - smoothstep(0.0, 0.4, from_end)) * round_it
			out += BUMPER.y * (1.0 - smoothstep(0.36, 0.5, from_end)) * round_it
		half_ring.append(Vector3(out, y, z + ahead * push))
		half_mark.append(Vector3(minf((y - belt) / (belt - low), 0.0), y - belt, tall))
	# The glass, or the edge of the bonnet.
	for i in 4:
		var t := i / 3.0
		var out := (
			lerpf(waist - 0.012, tumble, t) * wide + 0.008 * sin(t * PI) * minf(tall * 4.0, 1.0)
		)
		var y := belt + lerpf(0.008, maxf(tall * 0.90, 0.008), t)
		half_ring.append(Vector3(out, y, z))
		half_mark.append(Vector3(lerpf(0.02, 1.0, t), y - belt, tall))
	var top := SmoothLine.new(
		PackedFloat32Array([0.0, 0.40 * wide, (tumble - 0.06) * wide, tumble * wide]),
		PackedFloat32Array(
			[
				belt + tall + 0.022,
				belt + tall + 0.012,
				belt + maxf(tall * 0.975, 0.006),
				belt + maxf(tall * 0.90, 0.0)
			]
		)
	)
	for t: float in [0.965, 0.92, 0.80, 0.62, 0.42, 0.21]:
		var out := tumble * wide * t
		half_ring.append(Vector3(out, top.at(out), z))
		half_mark.append(Vector3(1.0 + (1.0 - t), top.at(out) - belt, tall))
	var count := half_ring.size()
	ring.append_array(half_ring)
	mark.append_array(half_mark)
	ring.append(Vector3(0, belt + tall + 0.022, z))
	mark.append(Vector3(2.0, tall, tall))
	for i in range(count - 1, -1, -1):
		ring.append(half_ring[i] * Vector3(-1, 1, 1))
		mark.append(half_mark[i])


func _normals(rings: Array[PackedVector3Array]) -> Array[PackedVector3Array]:
	var out: Array[PackedVector3Array] = []
	var last := rings.size() - 1
	for i in rings.size():
		var row := PackedVector3Array()
		var count := rings[i].size()
		for j in count:
			var along := rings[mini(i + 1, last)][j] - rings[maxi(i - 1, 0)][j]
			var around := rings[i][mini(j + 1, count - 1)] - rings[i][maxi(j - 1, 0)]
			var normal := around.cross(along).normalized()
			# The ends turn into the flat of the bumper.
			if i == 0 or i == last:
				normal = (normal + Vector3(0, 0, -1.0 if i == 0 else 1.0)).normalized()
			row.append(normal)
		out.append(row)
	return out


# The flat of a bumper, slightly bowed.
func _cap(
	ring: PackedVector3Array, normals: PackedVector3Array, mark: PackedVector3Array, way: float
) -> void:
	const ACROSS: Array[float] = [0.0, 0.03, 0.2, 0.4, 0.6, 0.8, 0.97, 1.0]
	var last := ring.size() - 1
	var rows: Array[PackedVector3Array] = []
	var turned: Array[PackedVector3Array] = []
	for j in last / 2 + 1:
		var row := PackedVector3Array()
		var faces := PackedVector3Array()
		for t in ACROSS:
			var u := t * 2.0 - 1.0
			var place := ring[j].lerp(ring[last - j], t)
			place.z += way * 0.022 * (1.0 - u * u)
			row.append(place)
			var edge := normals[j] if t < 0.5 else normals[last - j]
			var flat := Vector3(-u * 0.10, 0.0, way).normalized()
			faces.append(edge if absf(u) == 1.0 else flat)
		rows.append(row)
		turned.append(faces)
	for j in rows.size() - 1:
		for c in ACROSS.size() - 1:
			var corners: Array[Vector2i] = [
				Vector2i(j, c),
				Vector2i(j, c + 1),
				Vector2i(j + 1, c + 1),
				Vector2i(j, c),
				Vector2i(j + 1, c + 1),
				Vector2i(j + 1, c)
			]
			if way < 0.0:
				corners.reverse()
			for at in corners:
				_put(rows[at.x][at.y], turned[at.x][at.y], mark[at.x], CAP)


# A grid of points as a smooth sheet with one mark.
func _sheet(rows: Array[PackedVector3Array], turned: bool, mark: Vector3, part: float) -> void:
	var last := rows.size() - 1
	var loops := rows[0][0].distance_to(rows[last][0]) < 1e-4
	var count := rows[0].size()
	var normals: Array[PackedVector3Array] = []
	for i in rows.size():
		var before := i - 1 if i > 0 else (last - 1 if loops else 0)
		var after := i + 1 if i < last else (1 if loops else last)
		var row := PackedVector3Array()
		for j in count:
			var along := rows[after][j] - rows[before][j]
			var across := rows[i][mini(j + 1, count - 1)] - rows[i][maxi(j - 1, 0)]
			# In the middle of a disc the ring has no length.
			if along.length() < 1e-5:
				var near := mini(j + 1, count - 1) if j == 0 else j - 1
				along = rows[after][near] - rows[before][near]
			var normal := along.cross(across).normalized()
			row.append(normal if turned else -normal)
		normals.append(row)
	for i in last:
		for j in count - 1:
			var corners: Array[Vector2i] = [
				Vector2i(i, j),
				Vector2i(i + 1, j),
				Vector2i(i + 1, j + 1),
				Vector2i(i, j),
				Vector2i(i + 1, j + 1),
				Vector2i(i, j + 1)
			]
			if turned:
				corners.reverse()
			for at in corners:
				_put(rows[at.x][at.y], normals[at.x][at.y], mark, part)


func _box(center: Vector3, size: Vector3) -> void:
	for axis in 3:
		for way: float in [-1.0, 1.0]:
			var n := Vector3.ZERO
			n[axis] = way
			var u := Vector3.ZERO
			u[(axis + 1) % 3] = 1.0
			var v := n.cross(u)
			for corner: Vector2 in [
				Vector2(-1, -1),
				Vector2(1, 1),
				Vector2(1, -1),
				Vector2(-1, -1),
				Vector2(-1, 1),
				Vector2(1, 1)
			]:
				var at := center + (n + u * corner.x + v * corner.y) * size * 0.5
				_put(at, n, Vector3(-1, 0, 0), INSIDE)


func _put(at: Vector3, normal: Vector3, mark: Vector3, part: float) -> void:
	tool.set_color(Color(1, 1, 1, part))
	tool.set_uv(Vector2(mark.x, 0.0))
	tool.set_uv2(Vector2(mark.y, mark.z))
	tool.set_normal(normal)
	tool.add_vertex(at)
