# What grows in the parks: forest trees and what lives in their shade. The
# order follows dc_world::PropKind, three of each: a tall tree, a low one with
# a thick crown and a palm; philodendrons, ferns and a shrub.
#
# How branches climb towards the light and how scales spread come from reading
# ez-tree and OSM2World's TreeModule (docs/repositorios.md); the code is ours.
extends RefCounted

const MeshTools := preload("res://world/mesh_tools.gd")
const Foliage := preload("res://world/foliage.gd")

var _leaves: Material
var _bark: Material


func _init(leaves: Material, bark: Material) -> void:
	_leaves = leaves
	_bark = bark


func trees() -> Array[Mesh]:
	return [
		_tree(3, Vector2(5.6, 11.6), Vector2(1.5, 3.1), 0.27, 270),
		_tree(8, Vector2(2.0, 6.9), Vector2(1.3, 2.5), 0.17, 290),
		_palm()
	]


func bushes() -> Array[Mesh]:
	return [_philodendron(), _fern(), _shrub()]


## `rise` goes from the fork to the top and `spread` from the shortest to the
## longest limb.
func _tree(dice: int, rise: Vector2, spread: Vector2, thick: float, sprigs: int) -> Mesh:
	const LIMBS := 9
	var rng := RandomNumberGenerator.new()
	rng.seed = dice
	var wood := MeshTools.begin()
	var crown := MeshTools.begin()
	var lean := Vector3(rng.randf_range(-0.5, 0.5), 0, rng.randf_range(-0.5, 0.5))
	var fork := Vector3(0, rise.x, 0) + lean
	# Roots swell out of the soil.
	MeshTools.tube(wood, Vector3(0, -0.4, 0), Vector3(0, 0.12, 0), thick * 2.1, thick * 1.45, 10)
	MeshTools.tube(wood, Vector3(0, 0.12, 0), Vector3(0, 0.7, 0), thick * 1.45, thick, 10)
	MeshTools.tube(wood, Vector3(0, 0.7, 0), fork * 0.55, thick, thick * 0.8, 9)
	MeshTools.tube(wood, fork * 0.55, fork, thick * 0.8, thick * 0.62, 8)
	var tips: Array[Vector3] = []
	for i in LIMBS:
		var t := float(i) / (LIMBS - 1)
		var angle := i * 2.4 + rng.randf() * 0.6
		var reach := rng.randf_range(spread.x, spread.y) * (1.0 - 0.55 * t * t)
		var tip := (
			Vector3(cos(angle) * reach, lerpf(rise.x + 0.7, rise.y, t), sin(angle) * reach) + lean
		)
		# Out first, then up to the light.
		var elbow := fork.lerp(tip, 0.55) + Vector3(0, -0.35 * (1.0 - t), 0)
		MeshTools.tube(wood, fork, elbow, thick * 0.4, thick * 0.24, 5)
		MeshTools.tube(wood, elbow, tip, thick * 0.24, 0.02, 5)
		tips.append(tip)
		tips.append(elbow.lerp(tip, 0.5) + Vector3(rng.randfn(), 0.3, rng.randfn()) * 0.5)
	for i in sprigs:
		var out := Vector3(rng.randfn(), rng.randfn() * 0.6, rng.randfn()).normalized()
		var at := tips[i % tips.size()] + out * rng.randf_range(0.2, 1.35)
		var turn := Basis.from_euler(
			Vector3(rng.randf_range(-1.2, 1.2), rng.randf() * TAU, rng.randf() * TAU)
		)
		var high := clampf((at.y - rise.x) / (rise.y - rise.x), 0, 1)
		var shade := lerpf(0.38, 1.12, high) * rng.randf_range(0.7, 1.2)
		var size := Vector2(1.2, 1.4) * rng.randf_range(0.8, 1.25)
		Foliage.card(crown, at, turn, size, shade, (at - fork).normalized())
	return _made(wood, crown)


func _palm() -> Mesh:
	const FRONDS := 17
	var rng := RandomNumberGenerator.new()
	rng.seed = 21
	var wood := MeshTools.begin()
	var crown := MeshTools.begin()
	var top := Vector3(0.45, 7.4, 0.2)
	var bend := Vector3(0.05, 3.6, 0.0)
	MeshTools.tube(wood, Vector3(0, -0.4, 0), Vector3(0, 0.3, 0), 0.24, 0.16, 9)
	MeshTools.tube(wood, Vector3(0, 0.3, 0), bend, 0.16, 0.13, 8)
	MeshTools.tube(wood, bend, top, 0.13, 0.1, 8)
	MeshTools.tube(wood, top, top + Vector3(0.05, 0.75, 0), 0.12, 0.05, 7)
	for i in FRONDS:
		# The young ones stand; the old ones hang.
		var age := float(i) / (FRONDS - 1)
		var angle := i * 2.4 + rng.randf() * 0.3
		var lift := lerpf(1.25, -0.15, age)
		var way := Vector3(cos(angle) * cos(lift), sin(lift), sin(angle) * cos(lift))
		var size := Vector2(1.05, lerpf(2.1, 2.9, minf(age * 2.0, 1.0)))
		var shade := lerpf(1.15, 0.6, age) * rng.randf_range(0.9, 1.1)
		var from := top + Vector3(0.05, 0.7 - 0.35 * age, 0)
		Foliage.frond(crown, from, way, size, lerpf(0.7, 1.9, age), shade)
	return _made(wood, crown)


func _philodendron() -> Mesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = 31
	var stems := MeshTools.begin()
	var crown := MeshTools.begin()
	for i in 17:
		var angle := i * 2.4 + rng.randf() * 0.4
		var age := float(i) / 16.0
		var flat := Vector3(cos(angle), 0, sin(angle))
		var tip := flat * lerpf(0.18, 0.8, age) + Vector3(0, lerpf(1.15, 0.32, age), 0)
		MeshTools.tube(stems, Vector3(0, -0.1, 0), tip, 0.022, 0.012, 4)
		# The blade hangs from the end of its stem, looking up and outwards.
		var down := lerpf(0.5, 1.15, age)
		var out := (flat * sin(down) * 0.7 + Vector3.UP).normalized()
		var along := (flat * cos(down) - Vector3.UP * sin(down) * 0.75).normalized()
		var across := along.cross(out).normalized()
		var turn := Basis(across, along, across.cross(along))
		var size := Vector2(0.62, 0.7) * rng.randf_range(0.8, 1.2)
		var shade := lerpf(1.1, 0.55, age) * rng.randf_range(0.85, 1.1)
		Foliage.card(crown, tip + along * size.y * 0.3, turn, size, shade, out, Foliage.Cell.BROAD)
	return _made(stems, crown)


func _fern() -> Mesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = 41
	var crown := MeshTools.begin()
	for i in 15:
		var age := float(i) / 14.0
		var angle := i * 2.4 + rng.randf() * 0.4
		var lift := lerpf(1.2, 0.35, age)
		var way := Vector3(cos(angle) * cos(lift), sin(lift), sin(angle) * cos(lift))
		var size := Vector2(0.42, rng.randf_range(0.95, 1.35))
		var shade := lerpf(1.05, 0.6, age) * rng.randf_range(0.85, 1.15)
		Foliage.frond(crown, Vector3(0, 0.02, 0), way, size, lerpf(0.25, 0.6, age), shade)
	return _made(null, crown)


func _shrub() -> Mesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = 51
	var crown := MeshTools.begin()
	for i in 34:
		var out := Vector3(rng.randfn(), absf(rng.randfn()) * 0.9, rng.randfn()).normalized()
		var at := out * Vector3(0.62, 0.85, 0.62) * rng.randf_range(0.55, 1.0) + Vector3(0, 0.15, 0)
		var turn := Basis.from_euler(
			Vector3(rng.randf_range(-0.9, 0.9), rng.randf() * TAU, rng.randf_range(-0.7, 0.7))
		)
		var shade := lerpf(0.45, 1.05, clampf(at.y, 0, 1)) * rng.randf_range(0.8, 1.15)
		var size := Vector2(0.6, 0.7) * rng.randf_range(0.8, 1.2)
		Foliage.card(crown, at, turn, size, shade, out)
	return _made(null, crown)


func _made(wood: SurfaceTool, crown: SurfaceTool) -> Mesh:
	var mesh := ArrayMesh.new()
	if wood != null:
		MeshTools.add(mesh, wood, _bark)
	MeshTools.add(mesh, crown, _leaves)
	return mesh
