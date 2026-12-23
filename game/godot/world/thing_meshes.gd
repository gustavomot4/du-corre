# The light things on the sidewalks, which fly when a car hits them: litter bin,
# rubbish bags, traffic signs, the telephone under its shell, the cone and the
# tables of the bars. The
# origin is on the ground and the front looks to -Z. Painted by vertex, so that
# each one is a single draw. Sizes to match are in dc_world::PropKind::loose.
extends RefCounted

const MeshTools := preload("res://world/mesh_tools.gd")
const STEEL := Color(0.52, 0.54, 0.55)
const DARK := Color(0.09, 0.095, 0.1)
const WHITE := Color(0.93, 0.93, 0.9)
const RED := Color(0.72, 0.05, 0.05)
const YELLOW := Color(0.95, 0.68, 0.06)
const INK := Color(0.03, 0.03, 0.035)
const PLATE_Y := 2.38
const PLATE_M := 0.3
const SHELL := Vector3(0, 1.62, 0.02)

var _paint := StandardMaterial3D.new()
var _bag := StandardMaterial3D.new()


func _init() -> void:
	for skin: StandardMaterial3D in [_paint, _bag]:
		skin.vertex_color_use_as_albedo = true
		skin.vertex_color_is_srgb = true
	_paint.roughness = 0.55
	_bag.roughness = 0.32
	_bag.metallic_specular = 0.7


## Three of each kind, in the order of dc_world::PropKind.
func all() -> Array[Mesh]:
	var bin := _bin()
	var phones := [_phone(Color(0.88, 0.34, 0.05)), _phone(Color(0.09, 0.27, 0.62))]
	var cone := _cone()
	return [
		bin,
		bin,
		bin,
		_bags(0),
		_bags(1),
		_bags(2),
		_sign(_no_parking),
		_sign(_speed_limit),
		_sign(_people_crossing, true),
		phones[0],
		phones[0],
		phones[1],
		cone,
		cone,
		cone,
		_table(Color(0.86, 0.62, 0.05), 0),
		_table(Color(0.62, 0.06, 0.05), 1),
		_table(Color(0.07, 0.2, 0.5), 2),
		# Neon is only light.
		null,
		null,
		null,
		_bench(Color(0.42, 0.26, 0.13)),
		_bench(Color(0.36, 0.23, 0.12)),
		_bench(Color(0.12, 0.3, 0.2)),
		_cloth(0),
		_cloth(1),
		_cloth(2),
	]


func _bin() -> Mesh:
	var green := Color(0.13, 0.38, 0.2)
	var tool := MeshTools.begin()
	tool.set_color(STEEL)
	MeshTools.tube(tool, Vector3(0, -0.2, 0.17), Vector3(0, 1.1, 0.17), 0.03, 0.03, 6)
	tool.set_color(green)
	MeshTools.box(tool, Vector3(0, 0.72, 0), Vector3(0.36, 0.5, 0.26))
	MeshTools.box(tool, Vector3(0, 1.05, 0), Vector3(0.4, 0.07, 0.3))
	tool.set_color(green.darkened(0.45))
	MeshTools.box(tool, Vector3(0, 0.99, -0.01), Vector3(0.33, 0.06, 0.24))
	MeshTools.box(tool, Vector3(0, 0.46, 0), Vector3(0.3, 0.04, 0.22))
	tool.set_color(WHITE)
	MeshTools.box(tool, Vector3(0, 0.76, -0.131), Vector3(0.2, 0.13, 0.004))
	return _one(tool, _paint)


# A heap of tied bags; one is blue and one heap comes with a cardboard box.
func _bags(id: int) -> Mesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = 31 + id * 7
	var tool := MeshTools.begin()
	var paper := MeshTools.begin()
	for i in 4 + id:
		var around := i * TAU / (4 + id) + rng.randf() * 0.5
		var out := 0.0 if i == 0 else rng.randf_range(0.2, 0.32)
		var high := rng.randf_range(0.17, 0.24)
		var middle := Vector3(cos(around) * out, high * 0.85, sin(around) * out)
		if i == 0:
			middle.y += 0.16
		tool.set_color(Color(0.05, 0.1, 0.3) if i == id else Color(0.035, 0.035, 0.04))
		_blob(tool, middle, Vector3(rng.randf_range(0.2, 0.26), high, 0.21), rng)
		# The knot.
		var top := middle + Vector3(0, high * 0.86, 0)
		MeshTools.tube(tool, top, top + Vector3(0.02, 0.09, 0.01), 0.02, 0.055, 5)
	var mesh := _one(tool, _bag)
	if id == 2:
		paper.set_color(Color(0.45, 0.32, 0.19))
		MeshTools.box(paper, Vector3(0.24, 0.14, -0.3), Vector3(0.38, 0.28, 0.3))
		paper.set_color(Color(0.55, 0.42, 0.27))
		MeshTools.box(paper, Vector3(0.24, 0.285, -0.3), Vector3(0.05, 0.004, 0.3))
		MeshTools.add(mesh, paper, _paint)
	return mesh


# A full bag: a ball with dents, flat where it sits.
func _blob(tool: SurfaceTool, center: Vector3, radii: Vector3, rng: RandomNumberGenerator) -> void:
	const ACROSS := 9
	const UP := 5
	var points: Array[PackedVector3Array] = []
	for j in UP + 1:
		var row := PackedVector3Array()
		for i in ACROSS:
			var a := TAU * i / ACROSS
			var b := lerpf(-1.2, PI / 2.0, float(j) / UP)
			var way := Vector3(sin(a) * cos(b), sin(b), -cos(a) * cos(b))
			var swell := 1.0 + (rng.randf_range(-0.16, 0.12) if j < UP else 0.0)
			var at := center + way * radii * swell
			row.append(Vector3(at.x, maxf(at.y, 0.01), at.z))
		row.append(row[0])
		points.append(row)
	for j in UP:
		for i in ACROSS:
			var quad := [points[j][i], points[j + 1][i], points[j + 1][i + 1], points[j][i + 1]]
			for k: int in [0, 2, 1, 0, 3, 2]:
				# Half round, half flat: plastic has folds.
				var edge: Vector3 = quad[1] - quad[0]
				var flat := edge.cross(quad[3] - quad[0]).normalized()
				var side: Vector3 = ((quad[k] as Vector3) - center).normalized()
				tool.set_normal((side + flat * signf(flat.dot(side)) * 0.9).normalized())
				tool.set_uv(Vector2.ZERO)
				tool.add_vertex(quad[k])


# `face` paints the front; a warning is a square standing on its corner.
func _sign(face: Callable, warning := false) -> Mesh:
	var tool := MeshTools.begin()
	tool.set_color(STEEL)
	MeshTools.tube(tool, Vector3(0, -0.2, 0.03), Vector3(0, 2.72, 0.03), 0.03, 0.03, 6)
	var edge := _round(PLATE_M, 4 if warning else 18, Vector2(0, PLATE_Y))
	# The back is bare metal.
	tool.set_color(STEEL.darkened(0.2))
	for i in range(1, edge.size() - 1):
		for k: int in [0, i + 1, i]:
			tool.set_normal(Vector3.BACK)
			tool.set_uv(Vector2.ZERO)
			tool.add_vertex(Vector3(-edge[k].x, edge[k].y, 0.0))
	face.call(tool)
	return _one(tool, _paint)


func _no_parking(tool: SurfaceTool) -> void:
	_ringed(tool)
	tool.set_color(INK)
	for bar: Rect2 in [
		Rect2(-0.085, -0.13, 0.05, 0.26),
		Rect2(-0.085, 0.085, 0.17, 0.045),
		Rect2(-0.085, -0.022, 0.14, 0.045),
		Rect2(-0.085, -0.13, 0.17, 0.045),
	]:
		_bar(tool, bar)
	tool.set_color(RED)
	_stroke(tool, Vector2(-0.17, 0.17), Vector2(0.17, -0.17), 0.045, -0.009)


func _speed_limit(tool: SurfaceTool) -> void:
	_ringed(tool)
	tool.set_color(INK)
	# 40, as painted by the city.
	_stroke(tool, Vector2(-0.055, 0.12), Vector2(-0.16, -0.03), 0.04)
	for bar: Rect2 in [
		Rect2(-0.17, -0.055, 0.16, 0.042),
		Rect2(-0.075, -0.12, 0.042, 0.24),
		Rect2(0.03, -0.12, 0.042, 0.24),
		Rect2(0.12, -0.12, 0.042, 0.24),
		Rect2(0.03, 0.08, 0.13, 0.04),
		Rect2(0.03, -0.12, 0.13, 0.04),
	]:
		_bar(tool, bar)


func _people_crossing(tool: SurfaceTool) -> void:
	tool.set_color(INK)
	MeshTools.plate(tool, _round(PLATE_M, 4, Vector2(0, PLATE_Y)), -0.002)
	tool.set_color(YELLOW)
	MeshTools.plate(tool, _round(PLATE_M * 0.92, 4, Vector2(0, PLATE_Y)), -0.005)
	tool.set_color(INK)
	MeshTools.plate(tool, _round(0.032, 10, Vector2(0.01, PLATE_Y + 0.14)), -0.008)
	# Someone in the middle of a step.
	for limb: Array in [
		[Vector2(0.0, 0.1), Vector2(-0.01, -0.03), 0.055],
		[Vector2(-0.01, -0.02), Vector2(0.07, -0.15), 0.034],
		[Vector2(-0.01, -0.02), Vector2(-0.075, -0.15), 0.034],
		[Vector2(0.0, 0.085), Vector2(0.075, 0.01), 0.024],
		[Vector2(0.0, 0.085), Vector2(-0.075, 0.015), 0.024],
	]:
		_stroke(tool, limb[0], limb[1], limb[2])


# The white disc with a red border of every prohibition.
func _ringed(tool: SurfaceTool) -> void:
	tool.set_color(RED)
	MeshTools.plate(tool, _round(PLATE_M, 18, Vector2(0, PLATE_Y)), -0.002)
	tool.set_color(WHITE)
	MeshTools.plate(tool, _round(PLATE_M * 0.8, 18, Vector2(0, PLATE_Y)), -0.005)


func _bar(tool: SurfaceTool, box: Rect2) -> void:
	var corners := PackedVector2Array()
	for corner: Vector2 in [
		box.position + Vector2(0, box.size.y),
		box.end,
		box.position + Vector2(box.size.x, 0),
		box.position,
	]:
		corners.append(corner + Vector2(0, PLATE_Y))
	MeshTools.plate(tool, corners, -0.008)


func _stroke(tool: SurfaceTool, a: Vector2, b: Vector2, wide: float, z := -0.008) -> void:
	var side := (b - a).normalized().orthogonal() * wide * 0.5
	var lift := Vector2(0, PLATE_Y)
	MeshTools.plate(
		tool,
		PackedVector2Array(
			(
				[a + side + lift, a - side + lift, b - side + lift, b + side + lift]
				if side.cross(b - a) > 0.0
				else [a - side + lift, a + side + lift, b + side + lift, b - side + lift]
			)
		),
		z
	)


func _round(radius: float, sides: int, center: Vector2) -> PackedVector2Array:
	var corners := PackedVector2Array()
	for i in sides:
		var a := TAU * i / sides
		corners.append(center + Vector2(sin(a), cos(a)) * radius)
	return corners


# A public telephone in its fibreglass shell, on one leg.
func _phone(color: Color) -> Mesh:
	var tool := MeshTools.begin()
	var radii := Vector3(0.42, 0.5, 0.4)
	var inner := radii * 0.95
	tool.set_color(STEEL.darkened(0.3))
	MeshTools.tube(tool, Vector3(0, -0.2, 0.3), Vector3(0, 1.5, 0.3), 0.045, 0.045, 7)
	MeshTools.box(tool, Vector3(0, 1.42, 0.24), Vector3(0.1, 0.3, 0.1))
	# Open at the front from the chest down; whoever calls puts the head in.
	for part: Array in [
		[Vector2(1.05, TAU - 1.05), Vector2(-0.85, PI / 2.0)],
		[Vector2(-1.05, 1.05), Vector2(0.55, PI / 2.0)],
	]:
		tool.set_color(color)
		MeshTools.egg(tool, SHELL, radii, part[0], part[1])
		tool.set_color(color.lightened(0.35))
		MeshTools.egg(tool, SHELL, inner, part[0], part[1], true)
	tool.set_color(Color(0.16, 0.2, 0.3))
	MeshTools.box(tool, Vector3(0, 1.5, 0.16), Vector3(0.24, 0.36, 0.14))
	tool.set_color(Color(0.7, 0.72, 0.74))
	MeshTools.box(tool, Vector3(0.04, 1.46, 0.086), Vector3(0.11, 0.14, 0.01))
	MeshTools.box(tool, Vector3(0.04, 1.62, 0.086), Vector3(0.12, 0.05, 0.01))
	tool.set_color(INK)
	MeshTools.box(tool, Vector3(-0.075, 1.52, 0.07), Vector3(0.045, 0.24, 0.05))
	return _one(tool, _paint)


func _cone() -> Mesh:
	var orange := Color(0.93, 0.33, 0.05)
	var tool := MeshTools.begin()
	tool.set_color(orange.darkened(0.25))
	MeshTools.box(tool, Vector3(0, 0.02, 0), Vector3(0.38, 0.04, 0.38))
	var from := Vector2(0.145, 0.04)
	for band: Array in [
		[0.26, orange], [0.38, WHITE], [0.48, orange], [0.58, WHITE], [0.7, orange]
	]:
		var to := Vector2(lerpf(0.145, 0.028, (band[0] - 0.04) / 0.66), band[0])
		tool.set_color(band[1])
		MeshTools.tube(tool, Vector3(0, from.y, 0), Vector3(0, to.y, 0), from.x, to.x, 12)
		from = to
	return _one(tool, _paint)


# Folding sheet metal in the colours of a beer, three stools and what is on it.
func _table(color: Color, id: int) -> Mesh:
	var tool := MeshTools.begin()
	tool.set_color(color)
	MeshTools.box(tool, Vector3(0, 0.73, 0), Vector3(0.68, 0.025, 0.68))
	tool.set_color(color.darkened(0.3))
	for side: float in [-1.0, 1.0]:
		for lean: float in [-1.0, 1.0]:
			var foot := Vector3(0.28 * side, 0, 0.26 * lean)
			var top := Vector3(0.28 * side, 0.72, -0.26 * lean)
			MeshTools.tube(tool, foot, top, 0.013, 0.013, 4)
	for k in 3:
		var turn := k * TAU / 3.0 + id * 0.7
		var at := Vector3(cos(turn), 0, sin(turn)) * 0.52
		tool.set_color(color.lerp(WHITE, 0.12))
		MeshTools.box(tool, at + Vector3(0, 0.44, 0), Vector3(0.3, 0.03, 0.3))
		tool.set_color(color.darkened(0.3))
		for foot: Vector3 in [
			Vector3(-0.12, 0, -0.12),
			Vector3(0.12, 0, -0.12),
			Vector3(0.12, 0, 0.12),
			Vector3(-0.12, 0, 0.12)
		]:
			MeshTools.tube(tool, at + foot, at + foot * 0.9 + Vector3(0, 0.44, 0), 0.012, 0.012, 4)
	var glass := Color(0.2, 0.09, 0.02)
	for k in 1 + id:
		var at := Vector3(0.12 - 0.13 * k, 0.745, 0.08 * (k % 2) - 0.05)
		tool.set_color(glass)
		MeshTools.tube(tool, at, at + Vector3(0, 0.17, 0), 0.034, 0.034, 7)
		MeshTools.tube(tool, at + Vector3(0, 0.17, 0), at + Vector3(0, 0.28, 0), 0.03, 0.013, 7)
		tool.set_color(WHITE)
		MeshTools.tube(tool, at + Vector3(0, 0.06, 0), at + Vector3(0, 0.12, 0), 0.036, 0.036, 7)
	tool.set_color(Color(0.8, 0.62, 0.2))
	for k in 3:
		var at := Vector3(0.24 * cos(k * 2.3), 0.745, 0.22 * sin(k * 2.3))
		MeshTools.tube(tool, at, at + Vector3(0, 0.09, 0), 0.024, 0.03, 7)
	return _one(tool, _paint)


# Slats on iron feet. Whoever sits looks at -Z.
func _bench(wood: Color) -> Mesh:
	var tool := MeshTools.begin()
	tool.set_color(DARK)
	for side: float in [-0.66, 0.66]:
		MeshTools.box(tool, Vector3(side, 0.02, 0.02), Vector3(0.07, 0.04, 0.52))
		MeshTools.box(tool, Vector3(side, 0.22, 0.0), Vector3(0.05, 0.4, 0.1))
		MeshTools.box(tool, Vector3(side, 0.41, -0.01), Vector3(0.05, 0.03, 0.46))
		MeshTools.tube(tool, Vector3(side, 0.41, 0.2), Vector3(side, 0.86, 0.31), 0.022, 0.018, 5)
	for k in 5:
		tool.set_color(wood.lightened(0.05 * (k % 3)))
		MeshTools.box(tool, Vector3(0, 0.44, -0.2 + 0.095 * k), Vector3(1.7, 0.03, 0.08))
	for k in 3:
		tool.set_color(wood.lightened(0.04 * (k % 2)))
		var rise := 0.56 + 0.125 * k
		MeshTools.box(
			tool, Vector3(0, rise, 0.215 + 0.245 * (rise - 0.41)), Vector3(1.7, 0.09, 0.025)
		)
	return _one(tool, _paint)


# A cloth on the pavement with what is for sale: caps and bags, umbrellas and
# cases, or books and records.
func _cloth(id: int) -> Mesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = 40 + id
	var tool := MeshTools.begin()
	var ground: Color = [Color(0.09, 0.1, 0.3), Color(0.35, 0.05, 0.08), Color(0.12, 0.13, 0.13)][id]
	tool.set_color(ground)
	MeshTools.box(tool, Vector3(0, 0.006, 0), Vector3(1.9, 0.012, 1.1))
	tool.set_color(ground.lightened(0.35))
	for side: float in [-1.0, 1.0]:
		MeshTools.box(tool, Vector3(0, 0.0125, 0.5 * side), Vector3(1.84, 0.004, 0.03))
	for row in 3:
		for k in 7:
			var at := Vector3(-0.78 + 0.26 * k, 0.012, -0.34 + 0.34 * row)
			at += Vector3(rng.randf_range(-0.03, 0.03), 0, rng.randf_range(-0.03, 0.03))
			tool.set_color(
				Color.from_hsv(rng.randf(), rng.randf_range(0.2, 0.9), rng.randf_range(0.3, 0.95))
			)
			match (id * 2 + row) % 5:
				0:
					MeshTools.egg(
						tool, at, Vector3(0.09, 0.09, 0.1), Vector2(0, TAU), Vector2(0, 1.5)
					)
					MeshTools.box(tool, at + Vector3(0, 0.012, -0.12), Vector3(0.14, 0.012, 0.1))
				1:
					MeshTools.box(tool, at + Vector3(0, 0.07, 0), Vector3(0.2, 0.14, 0.09))
				2:
					MeshTools.tube(
						tool,
						at + Vector3(0, 0.03, -0.14),
						at + Vector3(0, 0.03, 0.12),
						0.012,
						0.035,
						6
					)
				3:
					for n in 2:
						MeshTools.box(
							tool,
							at + Vector3(-0.05 + 0.1 * n, 0.008, 0),
							Vector3(0.075, 0.016, 0.15)
						)
				4:
					MeshTools.box(tool, at + Vector3(0, 0.016, 0), Vector3(0.17, 0.032, 0.23))
	return _one(tool, _paint)


func _one(tool: SurfaceTool, material: Material) -> ArrayMesh:
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, tool, material)
	return mesh
