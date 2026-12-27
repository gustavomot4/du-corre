# What only the old centre has, in the order of dc_world::PropKind: the black
# iron lamp posts of its malls and squares, with one globe and with three, and the
# imperial palms of its gardens. Drawn from photographs of 2015 to 2026 that were
# only looked at; docs/mapa.md says which.
extends RefCounted

const MeshTools := preload("res://world/mesh_tools.gd")
const Foliage := preload("res://world/foliage.gd")
## OLD_LAMP_M and TRIPLE_LAMP_M in lamps.rs: the middle of the lowest globes.
const ONE := 4.1
const THREE := 6.0
## Where the side globes hang, from the post.
const ARM := 0.62
const PALMS := [13.5, 15.5, 17.0]

var _glass: Material
var _leaves: Material
var _iron := StandardMaterial3D.new()
var _trunk := StandardMaterial3D.new()
var _shaft := StandardMaterial3D.new()


func _init(glass: Material, leaves: Material) -> void:
	_glass = glass
	_leaves = leaves
	_iron.albedo_color = Color(0.024, 0.026, 0.028)
	_iron.metallic = 0.35
	_iron.roughness = 0.42
	# Smooth and grey, with the rings of the leaves that fell.
	_trunk.albedo_color = Color(0.262, 0.245, 0.215)
	_trunk.roughness = 0.92
	_shaft.albedo_color = Color(0.105, 0.20, 0.052)
	_shaft.roughness = 0.5


## Three of each.
func all() -> Array[Mesh]:
	var one := _lamp()
	var three := _triple()
	var out: Array[Mesh] = [one, one, one, three, three, three]
	for i in PALMS.size():
		out.append(_palm(i))
	return out


# A round thing from the foot up: x = radius, y = height.
func _turned(tool: SurfaceTool, at: Vector3, profile: Array[Vector2], sides: int) -> void:
	for i in profile.size() - 1:
		var low := at + Vector3(0, profile[i].y, 0)
		var high := at + Vector3(0, profile[i + 1].y, 0)
		MeshTools.tube(tool, low, high, profile[i].x, profile[i + 1].x, sides)


# The globe like an acorn under its iron cap. `middle` is the light itself.
func _globe(iron: SurfaceTool, lit: SurfaceTool, middle: Vector3, big: float) -> void:
	var cup: Array[Vector2] = [
		Vector2(0.03, -0.46), Vector2(0.075, -0.42), Vector2(0.05, -0.36), Vector2(0.12, -0.26)
	]
	var bulb: Array[Vector2] = [
		Vector2(0.115, -0.26), Vector2(0.185, -0.08), Vector2(0.215, 0.08), Vector2(0.21, 0.14)
	]
	var cap: Array[Vector2] = [
		Vector2(0.235, 0.13),
		Vector2(0.24, 0.18),
		Vector2(0.15, 0.27),
		Vector2(0.07, 0.31),
		Vector2(0.025, 0.36),
		Vector2(0.045, 0.40),
		Vector2(0.0, 0.47)
	]
	for part: Array in [[iron, cup], [lit, bulb], [iron, cap]]:
		var profile: Array[Vector2] = []
		for p: Vector2 in part[1]:
			profile.append(p * big)
		_turned(part[0], middle, profile, 10)


# The fluted post on its turned foot, up to `top`.
func _post(iron: SurfaceTool, top: float, thick: float) -> void:
	var foot: Array[Vector2] = [
		Vector2(2.6, -0.25),
		Vector2(2.6, 0.16),
		Vector2(2.2, 0.22),
		Vector2(2.0, 0.62),
		Vector2(1.5, 0.80),
		Vector2(1.7, 0.86),
		Vector2(1.25, 0.95),
		Vector2(1.05, 1.0)
	]
	var profile: Array[Vector2] = []
	for p: Vector2 in foot:
		profile.append(Vector2(p.x * thick, p.y))
	_turned(iron, Vector3.ZERO, profile, 12)
	# Eight sides read as flutes from a car.
	MeshTools.tube(iron, Vector3(0, 1.0, 0), Vector3(0, top, 0), thick, thick * 0.72, 8)
	_turned(
		iron,
		Vector3(0, top, 0),
		[Vector2(thick * 1.3, -0.12), Vector2(thick * 1.3, 0.0), Vector2(thick * 0.6, 0.06)],
		10
	)


func _made(iron: SurfaceTool, lit: SurfaceTool) -> Mesh:
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, iron, _iron)
	MeshTools.add(mesh, lit, _glass)
	return mesh


func _lamp() -> Mesh:
	var iron := MeshTools.begin()
	var lit := MeshTools.begin()
	_post(iron, ONE - 0.48, 0.075)
	# The two hooks a ladder leaned on.
	MeshTools.tube(
		iron, Vector3(-0.22, ONE - 0.75, 0), Vector3(0.22, ONE - 0.75, 0), 0.018, 0.018, 5
	)
	_globe(iron, lit, Vector3(0, ONE, 0), 1.0)
	return _made(iron, lit)


func _triple() -> Mesh:
	var iron := MeshTools.begin()
	var lit := MeshTools.begin()
	_post(iron, THREE + 0.62, 0.105)
	for way: float in [-1.0, 1.0]:
		# The arm leaves the post low, bends out and carries the globe on its tip.
		var bend: Array[Vector3] = [
			Vector3(0, THREE - 0.95, 0),
			Vector3(way * 0.34, THREE - 0.92, 0),
			Vector3(way * ARM, THREE - 0.72, 0),
			Vector3(way * ARM, THREE - 0.44, 0)
		]
		for i in 3:
			MeshTools.tube(iron, bend[i], bend[i + 1], 0.034, 0.03, 6)
		MeshTools.tube(
			iron, Vector3(0, THREE - 0.55, 0), Vector3(way * 0.36, THREE - 0.88, 0), 0.02, 0.02, 5
		)
		_globe(iron, lit, Vector3(way * ARM, THREE, 0), 1.0)
	_globe(iron, lit, Vector3(0, THREE + 1.12, 0), 1.1)
	return _made(iron, lit)


# Straight as a column, a little thicker half way, a green shaft and the leaves.
func _palm(id: int) -> Mesh:
	const FRONDS := 15
	var rng := RandomNumberGenerator.new()
	rng.seed = 90 + id
	var tall: float = PALMS[id]
	var wood := MeshTools.begin()
	var shaft := MeshTools.begin()
	var crown := MeshTools.begin()
	_turned(
		wood,
		Vector3.ZERO,
		[
			Vector2(0.42, -0.4),
			Vector2(0.36, 0.25),
			Vector2(0.27, 1.2),
			Vector2(0.30, tall * 0.45),
			Vector2(0.20, tall - 1.6)
		],
		10
	)
	for i in 14:
		var y := 1.0 + (tall - 3.0) * i / 14.0
		var r := 0.305 if y < tall * 0.6 else 0.27
		MeshTools.tube(wood, Vector3(0, y, 0), Vector3(0, y + 0.05, 0), r, r, 10)
	var head := Vector3(0, tall - 1.6, 0)
	MeshTools.tube(shaft, head, head + Vector3(0, 0.4, 0), 0.21, 0.24, 9)
	MeshTools.tube(shaft, head + Vector3(0, 0.4, 0), head + Vector3(0, 1.7, 0), 0.24, 0.08, 9)
	for i in FRONDS:
		var age := float(i) / (FRONDS - 1)
		var angle := i * 2.4 + rng.randf() * 0.3
		var lift := lerpf(1.2, 0.05, age)
		var way := Vector3(cos(angle) * cos(lift), sin(lift), sin(angle) * cos(lift))
		var size := Vector2(1.55, lerpf(3.0, 4.7, minf(age * 1.6, 1.0)))
		var shade := lerpf(1.1, 0.68, age) * rng.randf_range(0.9, 1.1)
		var from := head + Vector3(0, 1.62 - 0.25 * age, 0)
		Foliage.frond(crown, from, way, size, lerpf(0.9, 2.5, age), shade)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, wood, _trunk)
	MeshTools.add(mesh, shaft, _shaft)
	MeshTools.add(mesh, crown, _leaves)
	return mesh
