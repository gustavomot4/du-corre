extends RefCounted

# Metros, em coordenadas da bancada. Avenida |x| = 7..11,65 e z = -210..12.
# Transversal |x| = 9..47 e |z + 30| = 6..10. Centro dos arcos em (±9, -22/-38).
# Cada reta parte da tangência. A primeira travessia fica a 1 m, com vão de
# 1,40 m e abas de 0,30 m. Garagens em z = -2 (+x) e -14 (-x), 3,20 m + abas de 0,60 m.
const GRADE := 0.015
const RADIUS := 2.0
const HEIGHT := 0.14
const FOOT := 0.003
const CURB := 0.16
const JOINT := 0.012
const RAMP_SLOPE := (HEIGHT - FOOT) / (RADIUS - CURB)

var paving := SurfaceTool.new()
var edging := SurfaceTool.new()
var warning := SurfaceTool.new()
var studs: Array[Transform3D] = []


static func height_at(x: float) -> float:
	return -GRADE * maxf(0.0, absf(x) - 14.0)


func build(lab, pavement: Material, curb: Material, tactile: Material) -> void:
	studs.clear()
	for tool in [paving, edging, warning]:
		tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	paving.set_material(pavement)
	edging.set_material(curb)
	warning.set_material(tactile)
	for side in [-1, 1]:
		for end in [-1, 1]:
			var across := Vector3(side, 0, 0)
			var along := Vector3(0, 0, end)
			var center := Vector3(9 * side, 0, -30 + 8 * end)
			_corner(center, across, along)
			var garage := -1.0
			if end > 0:
				garage = 20.0 if side > 0 else 8.0
			_straight(center - RADIUS * across, across, along, 34 if end > 0 else 172, false, garage)
			_straight(center - RADIUS * along, along, across, 38, true)

	var mesh := ArrayMesh.new()
	for tool in [paving, edging, warning]:
		tool.index()
		tool.commit(mesh)
	var node := MeshInstance3D.new()
	node.name = "Sidewalks"
	node.mesh = mesh
	lab.add_child(node)
	_add_studs(node, tactile)


# A base toca a sarjeta mesmo na junta. O chanfro encolhe no rebaixo e
# a borda de trás da guia é compartilhada com o piso, sem fresta longitudinal.
func _profile(base: Vector3, inward: Vector3, height: float, joint: bool) -> PackedVector3Array:
	var groove := 0.005 * height / HEIGHT if joint else 0.0
	var top := height - groove
	return PackedVector3Array([
		base,
		base + inward * groove + Vector3.UP * (top - minf(0.018, top * 0.7)),
		base + inward * 0.018 + Vector3.UP * top,
		base + inward * CURB + Vector3.UP * height,
	])


func _join_curb(a: PackedVector3Array, b: PackedVector3Array) -> void:
	var outside := a[0] - a[3]
	outside.y = 0.0
	_quad(edging, a[0], b[0], b[1], a[1], outside)
	_quad(edging, a[1], b[1], b[2], a[2])
	_quad(edging, a[2], b[2], b[3], a[3])


func _corner(center: Vector3, across: Vector3, along: Vector3) -> void:
	var cuts: Array[float] = []
	for i in 13:
		var angle := i * PI / 24.0
		if i == 4 or i == 8:
			cuts.append(angle - JOINT / RADIUS)
			cuts.append(angle + JOINT / RADIUS)
		cuts.append(angle)
	cuts.sort()
	var previous := PackedVector3Array()
	var apex := center + Vector3.UP * HEIGHT
	for angle in cuts:
		var inward := across * cos(angle) + along * sin(angle)
		var joint := is_equal_approx(angle, PI / 6.0) or is_equal_approx(angle, PI / 3.0)
		var row := _profile(center - inward * RADIUS, inward, HEIGHT, joint)
		if not previous.is_empty():
			_join_curb(previous, row)
			_triangle(paving, previous[3], row[3], apex, Vector3.UP)
		previous = row


func _straight(origin: Vector3, inward: Vector3, axis: Vector3, length: int,
		cross_street: bool, garage := -1.0) -> void:
	var cuts: Array[float] = [0.0, 0.30, 1.70, float(length)]
	for meter in range(1, length):
		cuts.append(meter - JOINT)
		cuts.append(float(meter))
		cuts.append(meter + JOINT)
	if garage > 0:
		for offset in [-2.2, -1.6, 1.6, 2.2]:
			cuts.append(garage + offset)
	cuts.sort()

	var previous := PackedVector3Array()
	var last := 0.0
	for s in cuts:
		var base := origin + axis * s
		if cross_street:
			base.y = height_at(base.x)
		var blend := smoothstep(0.70, 1.00, absf(s - 1.0))
		if garage > 0:
			blend = minf(blend, smoothstep(1.60, 2.20, absf(s - garage)))
		var height := lerpf(FOOT, HEIGHT, blend)
		var joint := s > 0 and s < length and is_equal_approx(s, roundf(s))
		var row := _profile(base, inward, height, joint)
		var landing := base + inward * RADIUS + Vector3.UP * HEIGHT
		for depth in [0.40, 0.70]:
			row.append(row[3].lerp(landing, (depth - CURB) / (RADIUS - CURB)))
		row.append(landing)
		row.append(base + inward * (4.0 if cross_street else 4.65) + Vector3.UP * HEIGHT)
		if not previous.is_empty():
			_join_curb(previous, row)
			var alert := absf((last + s) * 0.5 - 1.0) < 0.70
			# O fundo da transversal já cobre os primeiros 2 m do recuo da avenida.
			var stop := 7 if cross_street or last >= RADIUS else 6
			for i in range(3, stop):
				var tool := warning if i == 4 and alert else paving
				_quad(tool, previous[i], row[i], row[i + 1], previous[i + 1])
		previous = row
		last = s
	_stud_strip(origin, inward, axis)


func _stud_strip(origin: Vector3, inward: Vector3, axis: Vector3) -> void:
	var up := (Vector3.UP - inward * RAMP_SLOPE).normalized()
	var basis := Basis(axis, up, axis.cross(up))
	for i in 20:
		for j in 4:
			var depth := 0.445 + 0.07 * j
			var height := FOOT + RAMP_SLOPE * (depth - CURB)
			var point := origin + axis * (0.335 + 0.07 * i) + inward * depth + Vector3.UP * height
			studs.append(Transform3D(basis, point + up * 0.002))


func _add_studs(parent: Node, tactile: Material) -> void:
	var button := CylinderMesh.new()
	button.material = tactile
	button.top_radius = 0.010
	button.bottom_radius = 0.015
	button.height = 0.006
	button.radial_segments = 8
	button.rings = 0
	button.cap_bottom = false
	var batch := MultiMesh.new()
	batch.transform_format = MultiMesh.TRANSFORM_3D
	batch.mesh = button
	batch.instance_count = studs.size()
	for i in studs.size():
		batch.set_instance_transform(i, studs[i])
	var node := MultiMeshInstance3D.new()
	node.name = "TactileStuds"
	node.multimesh = batch
	parent.add_child(node)


func _quad(tool: SurfaceTool, a: Vector3, b: Vector3, c: Vector3, d: Vector3,
		outside := Vector3.UP) -> void:
	_triangle(tool, a, b, c, outside)
	_triangle(tool, a, c, d, outside)


# O Godot lê a face frontal em sentido horário. Refletir o quarteirão troca
# esse sentido, e as abas das rampas nem sempre formam quadriláteros planos.
func _triangle(tool: SurfaceTool, a: Vector3, b: Vector3, c: Vector3, outside: Vector3) -> void:
	var normal := (c - a).cross(b - a).normalized()
	var reverse := normal.dot(outside) < 0.0
	tool.set_normal(-normal if reverse else normal)
	tool.add_vertex(a)
	tool.add_vertex(c if reverse else b)
	tool.add_vertex(b if reverse else c)
