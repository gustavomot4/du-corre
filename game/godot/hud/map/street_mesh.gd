# Turns streets and building footprints, in world metres (x, z), into one 2D
# mesh for streets.gdshader. The red channel says what each piece is.
extends RefCounted

const BLOCK := Color(0, 0, 0)
const SIDE := Color(0.5, 0, 0)
const MAIN := Color(1, 0, 0)
## Short pieces keep the ground view's perspective stable near the lens.
const PIECE_M := 10.0


## Each street is {points: PackedVector2Array, width: float, main: bool,
## closed: bool, name: String}; only points and width are required.
static func build(streets: Array, blocks: Array) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for block: Rect2 in blocks:
		var top := block.position
		var end := block.end
		_quad(tool, [top, Vector2(end.x, top.y), end, Vector2(top.x, end.y)], BLOCK, false)
	# Side streets first, so the main ones cross over them.
	for main: bool in [false, true]:
		for street: Dictionary in streets:
			if bool(street.get("main", false)) == main:
				_street(tool, street, MAIN if main else SIDE)
				_round_ends(tool, street, MAIN if main else SIDE)
	return tool.commit()


## A way to follow, with a disc at its end. For streets.gdshader too.
static func build_way(points: PackedVector2Array, width: float, disc: float) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_street(tool, {"points": points, "width": width}, MAIN)
	_disc(tool, points[-1], disc)
	return tool.commit()


## A police car seen from above, heading north from the origin: what it sees,
## fading out, and the disc of the car itself.
static func build_lookout(reach: float, half_angle: float, disc: float) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var faint := Color(1, 0.45, 0)
	var gone := Color(1, 1, 0)
	for i in 10:
		var from := lerpf(-half_angle, half_angle, i / 10.0)
		var to := lerpf(-half_angle, half_angle, (i + 1) / 10.0)
		var ends := [Vector2.ZERO, Vector2(sin(from), -cos(from)), Vector2(sin(to), -cos(to))]
		for k in 3:
			tool.set_color(faint if k == 0 else gone)
			tool.set_uv(Vector2(0.5, 0.5))
			var at: Vector2 = ends[k] * reach
			tool.add_vertex(Vector3(at.x, at.y, 0))
	_disc(tool, Vector2.ZERO, disc)
	return tool.commit()


## A disc on the ground, for a whole area or a mark.
static func build_disc(radius: float) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_disc(tool, Vector2.ZERO, radius)
	return tool.commit()


## One mark at each place: two arrow heads that point away from `center`.
static func build_gates(places: PackedVector2Array, center: Vector2, size: float) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for place in places:
		var out := (place - center).normalized()
		var side := out.orthogonal()
		for step: float in [-0.55, 0.45]:
			var tip := place + out * size * (step + 0.75)
			var back := place + out * size * (step - 0.1)
			var deep := place + out * size * (step + 0.2)
			_quad(tool, [tip, back + side * size, deep, tip], MAIN, false)
			_quad(tool, [tip, deep, back - side * size, tip], MAIN, false)
	return tool.commit()


## A bar across the street for each pair of ends, wider than the street itself.
static func build_bars(ends: PackedVector2Array, thick: float, longer: float) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for i in range(0, ends.size() - 1, 2):
		var side := (ends[i + 1] - ends[i]).normalized()
		var a := ends[i] - side * longer
		var b := ends[i + 1] + side * longer
		var half := side.orthogonal() * thick * 0.5
		_quad(tool, [a - half, a + half, b + half, b - half], MAIN, false)
	return tool.commit()


static func _disc(
	tool: SurfaceTool, center: Vector2, radius: float, color := MAIN, steps := 32
) -> void:
	for i in steps:
		tool.set_color(color)
		tool.set_uv(Vector2(0.5, 0.5))
		tool.add_vertex(Vector3(center.x, center.y, 0))
		# As soft at the rim as a street at its edges.
		tool.set_uv(Vector2(0.0, 0.5))
		for k: int in [i, i + 1]:
			var at := center + Vector2.from_angle(TAU * k / steps) * radius
			tool.add_vertex(Vector3(at.x, at.y, 0))


# Streets meet end to end at an angle, which would leave a notch.
static func _round_ends(tool: SurfaceTool, street: Dictionary, color: Color) -> void:
	if bool(street.get("closed", false)):
		return
	var points: PackedVector2Array = street["points"]
	for end: Vector2 in [points[0], points[-1]]:
		_disc(tool, end, float(street["width"]) * 0.5, color, 10)


static func _street(tool: SurfaceTool, street: Dictionary, color: Color) -> void:
	var closed := bool(street.get("closed", false))
	var line := _split(street["points"], closed)
	var half := float(street["width"]) * 0.5
	var count := line.size()
	var sides: Array[Vector2] = []
	for i in count:
		var before := line[posmod(i - 1, count)] if closed or i > 0 else line[i]
		var after := line[posmod(i + 1, count)] if closed or i < count - 1 else line[i]
		sides.append((after - before).normalized().orthogonal() * half)
	for i in count if closed else count - 1:
		var j := posmod(i + 1, count)
		var a := line[i]
		var b := line[j]
		_quad(tool, [a - sides[i], a + sides[i], b + sides[j], b - sides[j]], color, true)


static func _split(points: PackedVector2Array, closed: bool) -> PackedVector2Array:
	var line := PackedVector2Array()
	var source := points.duplicate()
	if closed and source.size() > 1 and source[0].distance_to(source[-1]) < 0.5:
		source.remove_at(source.size() - 1)
	var last := source.size() if closed else source.size() - 1
	for i in last:
		var a := source[i]
		var b := source[posmod(i + 1, source.size())]
		# Dense curves (0.5 m apart) are thinned; long straights are cut up.
		if not line.is_empty() and line[-1].distance_to(b) < PIECE_M * 0.5 and i < last - 1:
			continue
		var pieces := maxi(1, ceili(a.distance_to(b) / PIECE_M))
		for k in pieces:
			line.append(a.lerp(b, float(k) / pieces))
	if not closed:
		line.append(source[-1])
	return line


static func _quad(tool: SurfaceTool, corners: Array, color: Color, soft: bool) -> void:
	for index: int in [0, 1, 2, 0, 2, 3]:
		tool.set_color(color)
		var side := 0.0 if index == 0 or index == 3 else 1.0
		tool.set_uv(Vector2(side if soft else 0.5, 0.5))
		var at: Vector2 = corners[index]
		tool.add_vertex(Vector3(at.x, at.y, 0))
