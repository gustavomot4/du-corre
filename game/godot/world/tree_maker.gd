# Grows the trees of the streets and the parks: limbs that leave the trunk, bend
# to the light and split into twigs, with a clump of leaves at each end. A crown
# made of clumps has the holes and the shadows of a real one.
#
# The rounded normals and the pull of the light come from reading ez-tree
# (docs/repositorios.md); the code is ours.
extends RefCounted

const MeshTools := preload("res://world/mesh_tools.gd")
const Foliage := preload("res://world/foliage.gd")

const TWIGS := 3
## Where each simpler version takes over, m, on a screen 1920 across.
const FAR_M: PackedFloat32Array = [35.0, 100.0]


## What sets one kind of tree apart. Lengths in metres.
class Species:
	var dice := 1
	## Where the trunk splits, and the top of the crown.
	var fork_m := 3.0
	var top_m := 8.0
	## How far from the trunk the lowest limb ends.
	var reach_m := 2.5
	## Radius of the trunk above its foot.
	var thick_m := 0.2
	var limbs := 5
	## 0 spreads its limbs like an umbrella, 1 sends them up.
	var upright := 0.3
	## Half the size of a clump of leaves, and how many pieces are in it.
	var clump_m := Vector3(1.1, 0.8, 1.1)
	var cards := 17
	var card_m := Vector2(1.0, 1.1)
	var leaf := Foliage.Cell.SPRIG
	## Whether some of them flower.
	var flowers := false


## The wood and the leaves, each with what stands for them from afar: fewer
## sides and no twigs, and fewer pieces of leaves but larger ones.
static func grow(kind: Species, bark: Material, leaves: Material) -> ArrayMesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = kind.dice
	var wood: Array[SurfaceTool] = []
	var crown: Array[SurfaceTool] = []
	for i in FAR_M.size() + 1:
		wood.append(MeshTools.begin())
		crown.append(MeshTools.begin())
	_crown(crown, kind, _wood(wood, kind, rng), rng)
	var mesh := ArrayMesh.new()
	MeshTools.shade(mesh, wood[-1], crown[1])
	MeshTools.add_layered(mesh, wood, FAR_M, bark)
	MeshTools.add_layered(mesh, crown, FAR_M, leaves)
	return mesh


# Returns where each clump of leaves goes.
static func _wood(
	wood: Array[SurfaceTool], kind: Species, rng: RandomNumberGenerator
) -> Array[Vector3]:
	var lean := Vector3(rng.randf_range(-0.35, 0.35), 0, rng.randf_range(-0.35, 0.35))
	var fork := Vector3(0, kind.fork_m, 0) + lean
	var bow := Vector3(-lean.z, 0, lean.x) * 0.35
	var thick := kind.thick_m
	# The foot flares out, and starts below the ground for sloping streets.
	var trunk: Array[Vector3] = [
		Vector3(0, -0.4, 0),
		Vector3(0, 0.02, 0),
		Vector3(0, 0.22, 0),
		Vector3(0, 0.6, 0) + lean * 0.06 + bow * 0.4,
		fork * 0.55 + bow,
		fork
	]
	var girth := PackedFloat32Array(
		[thick * 2.0, thick * 1.65, thick * 1.2, thick, thick * 0.84, thick * 0.72]
	)
	for i in wood.size():
		MeshTools.pipe(wood[i], trunk, girth, [10, 6, 4][i])
	var ends: Array[Vector3] = []
	for i in kind.limbs:
		# The last one goes on where the trunk was going.
		var t := float(i) / (kind.limbs - 1)
		var angle := i * 2.4 + rng.randf() * 0.6
		var flat := Vector3(cos(angle), 0, sin(angle))
		var reach := kind.reach_m * (1.0 - 0.8 * pow(t, 1.6)) * rng.randf_range(0.88, 1.0)
		var low := lerpf(kind.fork_m + 1.5, kind.top_m - kind.clump_m.y, 0.85 * t)
		var tip := lean + flat * reach + Vector3(0, low, 0)
		var from := trunk[4].lerp(fork, lerpf(0.72, 1.0, t))
		var knee := from.lerp(tip, 0.5)
		knee += Vector3(0, lerpf(-0.45, 0.5, kind.upright), 0) * (1.0 - t)
		knee += flat * lerpf(0.35, -0.35, kind.upright) * (1.0 - t)
		var root := thick * lerpf(0.42, 0.55, t)
		var limb: Array[Vector3] = []
		var widths := PackedFloat32Array()
		for k in 5:
			var u := k / 4.0
			limb.append(from.lerp(knee, u).lerp(knee.lerp(tip, u), u))
			widths.append(lerpf(root, 0.018, pow(u, 0.75)))
		for k in wood.size():
			MeshTools.pipe(wood[k], limb, widths, [6, 4, 3][k])
		ends.append(tip)
		for k in TWIGS:
			var u := lerpf(0.42, 0.86, (k + rng.randf() * 0.5) / TWIGS)
			var foot := from.lerp(knee, u).lerp(knee.lerp(tip, u), u)
			var side := flat.rotated(
				Vector3.UP, (1.0 if k % 2 else -1.0) * rng.randf_range(0.7, 1.5)
			)
			var long := kind.reach_m * rng.randf_range(0.34, 0.52) * (1.0 - 0.25 * t)
			var end := foot + side * long + Vector3(0, rng.randf_range(0.35, 0.95), 0)
			end.y = minf(end.y, kind.top_m - kind.clump_m.y)
			var middle := foot.lerp(end, 0.5) + Vector3(0, -0.08, 0)
			var twig: Array[Vector3] = [foot, middle, end]
			MeshTools.pipe(wood[0], twig, PackedFloat32Array([0.045, 0.028, 0.01]), 4)
			ends.append(end)
	return ends


static func _crown(
	crown: Array[SurfaceTool], kind: Species, clumps: Array[Vector3], rng: RandomNumberGenerator
) -> void:
	var box := AABB(clumps[0], Vector3.ZERO)
	for at in clumps:
		box = box.expand(at)
	var middle := box.get_center()
	var half := box.size * 0.5 + kind.clump_m
	for at in clumps:
		var grown := rng.randf_range(0.85, 1.12)
		for i in kind.cards:
			# Spread evenly over an egg, with fewer below.
			var y := 1.0 - 1.7 * (i + 0.5) / kind.cards
			var turn := i * 2.4 + rng.randf() * 0.7
			var out := Vector3(cos(turn) * sqrt(1.0 - y * y), y, sin(turn) * sqrt(1.0 - y * y))
			var deep := rng.randf_range(0.45, 1.0)
			var pieces: Array[SurfaceTool] = [crown[0]]
			for far in range(1, crown.size()):
				if i % (2 << (far - 1)) == 0:
					pieces.append(crown[far])
			_card(pieces, kind, [at, out, deep * grown, middle, half], rng)


# `where` is the clump, the way out of it, how far out, the middle of the crown
# and half its size. Drawn once for each of `pieces`, larger every time.
static func _card(
	pieces: Array[SurfaceTool], kind: Species, where: Array, rng: RandomNumberGenerator
) -> void:
	var out: Vector3 = where[1]
	var center: Vector3 = where[0] + out * kind.clump_m * where[2]
	var loose := Vector3(rng.randfn(), rng.randfn(), rng.randfn())
	# The ends of the twigs look out of the crown.
	var up := (out * 0.9 + loose * 0.45 + Vector3(0, 0.15, 0)).normalized()
	var face := (out + Vector3(rng.randfn(), rng.randfn(), rng.randfn()) * 0.8).normalized()
	var side := up.cross(face).normalized()
	var size := kind.card_m * rng.randf_range(0.8, 1.2)
	var luck := rng.randf_range(0.88, 1.08)
	for far in pieces.size():
		var span := size * pow(1.38, far)
		for corner: Vector2 in [
			Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
		]:
			var at := center + side * (corner.x - 0.5) * span.x + up * (0.5 - corner.y) * span.y
			var place: Vector3 = (at - where[3]) / where[4]
			# Deep in the crown, low in it and under its own clump there is less sky.
			var shade := (
				lerpf(0.5, 1.08, smoothstep(0.15, 0.95, place.length()))
				* lerpf(0.78, 1.12, clampf(place.y * 0.5 + 0.5, 0, 1))
				* lerpf(0.7, 1.08, clampf(out.y * 0.5 + 0.5, 0, 1))
				* luck
			)
			var normal := (place.normalized() * 0.75 + out * 0.6 + Vector3(0, 0.12, 0)).normalized()
			var light := Vector2(shade, 1.0 if kind.flowers else 0.0)
			Foliage.corner_at(pieces[far], at, corner, light, normal, kind.leaf)
