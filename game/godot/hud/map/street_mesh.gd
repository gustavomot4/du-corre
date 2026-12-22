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
	return tool.commit()


## A way to follow, with a disc at its end. For streets.gdshader too.
static func build_way(points: PackedVector2Array, width: float, disc: float) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_street(tool, {"points": points, "width": width}, MAIN)
	var center := points[-1]
	for i in 24:
		var a := center + Vector2.from_angle(TAU * i / 24.0) * disc
		var b := center + Vector2.from_angle(TAU * (i + 1) / 24.0) * disc
		_quad(tool, [center, a, b, center], MAIN, false)
	return tool.commit()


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
