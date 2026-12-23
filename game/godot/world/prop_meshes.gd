# Builds the meshes repeated all over the map: trees, street lamps, traffic
# lights, poles, bus stops and, from thing_meshes.gd, what cars knock over and,
# from grove_meshes.gd, what grows in the parks. The
# order and the meaning of -Z follow dc_world::PropKind. Trees grow like the
# ones in art/lab/canopy.gd, thinned to one mesh each because the city shows
# hundreds at a time.
extends RefCounted

## Parts of a stop in bus_stop.gdshader, which reads them from UV2.
enum StopPart { FRAME, BENCH, STRIP, BOARD, ADVERT, HEADER, LAMP }

const MeshTools := preload("res://world/mesh_tools.gd")
const ThingMeshes := preload("res://world/thing_meshes.gd")
const GroveMeshes := preload("res://world/grove_meshes.gd")
const Foliage := preload("res://world/foliage.gd")
const VARIANTS := 3
const LAMP_HEIGHT := 8.2
const LAMP_ARM := 1.8
const SPRIGS := 300

var leaves := ShaderMaterial.new()
var glass := ShaderMaterial.new()
## Lit from within like the lamps, but the colour of paper.
var paper := ShaderMaterial.new()
var bark := ShaderMaterial.new()
var lens := ShaderMaterial.new()
## These three want what CityMaterials gives, and `paper_map` and `brand_map`.
var stop := ShaderMaterial.new()
var pole := ShaderMaterial.new()
var lamp_post := ShaderMaterial.new()
## `faces` comes from sign_faces.gd, `names` from street_names.gd.
var road_sign := ShaderMaterial.new()
var name_post := ShaderMaterial.new()

var _soil := StandardMaterial3D.new()
var _steel := StandardMaterial3D.new()
var _dark := StandardMaterial3D.new()
var _red := StandardMaterial3D.new()


func _init() -> void:
	leaves.shader = preload("res://world/leaves.gdshader")
	leaves.set_shader_parameter("sprig", Foliage.atlas())
	glass.shader = preload("res://world/lamp_glass.gdshader")
	paper.shader = glass.shader
	paper.set_shader_parameter("sodium_color", Color(1.0, 0.80, 0.52))
	lens.shader = preload("res://world/signal_lens.gdshader")
	bark.shader = preload("res://world/bark.gdshader")
	stop.shader = preload("res://world/bus_stop.gdshader")
	pole.shader = preload("res://world/pole.gdshader")
	lamp_post.shader = pole.shader
	lamp_post.set_shader_parameter("steel", true)
	lamp_post.set_shader_parameter("share", 0.4)
	road_sign.shader = preload("res://world/road_sign.gdshader")
	name_post.shader = preload("res://world/name_post.gdshader")
	_soil.albedo_color = Color(0.14, 0.105, 0.075)
	_soil.roughness = 1.0
	_steel.albedo_color = Color(0.33, 0.35, 0.36)
	_steel.metallic = 0.5
	_steel.roughness = 0.5
	_dark.albedo_color = Color(0.03, 0.032, 0.035)
	_dark.roughness = 0.6
	_red.albedo_color = Color(0.50, 0.035, 0.022)
	_red.roughness = 0.42


## `VARIANTS` meshes for each kind, in the order DcWorld wants them.
func all() -> Array[Mesh]:
	var out: Array[Mesh] = []
	for i in VARIANTS:
		out.append(_tree(i))
	for single: Mesh in [_street_light(), _traffic_light()]:
		for i in VARIANTS:
			out.append(single)
	for i in VARIANTS:
		out.append(_pole(i))
	for single: Mesh in [_bus_stop(), _downlight()]:
		for i in VARIANTS:
			out.append(single)
	out.append_array(ThingMeshes.new(road_sign).all())
	var garden := _garden_lamp()
	for i in VARIANTS:
		out.append(garden)
	var grove := GroveMeshes.new(leaves, bark)
	out.append_array(grove.trees())
	out.append_array(grove.bushes())
	for single: Mesh in [_name_post(), _bus_totem(), _lantern(), _gate()]:
		for i in VARIANTS:
			out.append(single)
	return out


func _tree(id: int) -> Mesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = 71 + id * 13
	var wood := MeshTools.begin()
	var crown := MeshTools.begin()
	var height := 7.4 + id * 0.9
	var lean := Vector3(rng.randf_range(-0.4, 0.4), 0, rng.randf_range(-0.4, 0.4))
	var fork := Vector3(0, 2.7 + id * 0.3, 0) + lean
	# The foot flares out, and starts below the ground for sloping streets.
	MeshTools.tube(wood, Vector3(0, -0.35, 0), Vector3(0, 0.05, 0), 0.42, 0.31, 10)
	MeshTools.tube(wood, Vector3(0, 0.05, 0), Vector3(0, 0.4, 0) + fork * 0.03, 0.31, 0.2, 10)
	MeshTools.tube(wood, Vector3(0, 0.4, 0) + fork * 0.03, fork * 0.5, 0.2, 0.15, 10)
	MeshTools.tube(wood, fork * 0.5, fork, 0.15, 0.125, 8)
	var tips: Array[Vector3] = []
	var limbs := 7
	for i in limbs:
		var angle := i * 2.4 + rng.randf() * 0.5
		var reach := rng.randf_range(1.3, 2.5)
		var rise := lerpf(4.6, height, float(i) / (limbs - 1))
		var tip := Vector3(cos(angle) * reach, rise, sin(angle) * reach) + lean
		if i == limbs - 1:
			tip = Vector3(lean.x, height + 0.4, lean.z)
		var elbow := fork.lerp(tip, 0.5) + Vector3(0, -0.25, 0)
		MeshTools.tube(wood, fork, elbow, 0.08, 0.05, 5)
		MeshTools.tube(wood, elbow, tip, 0.05, 0.015, 5)
		tips.append(tip)
		tips.append(
			elbow.lerp(tip, 0.55) + Vector3(rng.randfn(), rng.randfn() * 0.4, rng.randfn()) * 0.5
		)
	for i in SPRIGS:
		var from := tips[i % tips.size()]
		var out := Vector3(rng.randfn(), rng.randfn() * 0.65, rng.randfn()).normalized()
		var at := from + out * rng.randf_range(0.15, 1.25)
		var turn := Basis.from_euler(
			Vector3(rng.randf_range(-1.2, 1.2), rng.randf() * TAU, rng.randf() * TAU)
		)
		# Leaves deep in the crown and low down get less sky.
		var shade := (
			lerpf(0.45, 1.15, clampf((at.y - 3.5) / (height - 3.0), 0, 1))
			* rng.randf_range(0.7, 1.2)
		)
		Foliage.card(
			crown,
			at,
			turn,
			Vector2(0.95, 1.15) * rng.randf_range(0.8, 1.2),
			shade,
			(at - fork).normalized()
		)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, wood, bark)
	MeshTools.add(mesh, crown, leaves)
	# The square of soil left open in the sidewalk.
	var pit := MeshTools.begin()
	MeshTools.box(pit, Vector3(0, -0.13, 0), Vector3(1.1, 0.3, 1.1))
	MeshTools.add(mesh, pit, _soil)
	return mesh


func _street_light() -> Mesh:
	var post := MeshTools.begin()
	var lit := MeshTools.begin()
	var top := Vector3(0, LAMP_HEIGHT + 0.1, 0)
	MeshTools.tube(post, Vector3.ZERO, Vector3(0, 0.9, 0), 0.105, 0.1, 8)
	MeshTools.tube(post, Vector3(0, 0.9, 0), Vector3(0, LAMP_HEIGHT - 0.6, 0), 0.08, 0.055, 8)
	MeshTools.tube(post, Vector3(0, LAMP_HEIGHT - 0.6, 0), top + Vector3(0, 0, -0.5), 0.05, 0.04, 6)
	MeshTools.tube(
		post, top + Vector3(0, 0, -0.5), top + Vector3(0, 0.06, -LAMP_ARM + 0.3), 0.04, 0.035, 6
	)
	MeshTools.box(post, top + Vector3(0, 0.08, -LAMP_ARM), Vector3(0.3, 0.1, 0.78))
	MeshTools.box(lit, top + Vector3(0, 0.02, -LAMP_ARM), Vector3(0.24, 0.03, 0.6))
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, post, lamp_post)
	MeshTools.add(mesh, lit, glass)
	return mesh


# The globe on a post along the paths of a park.
func _garden_lamp() -> Mesh:
	var post := MeshTools.begin()
	var lit := MeshTools.begin()
	MeshTools.tube(post, Vector3(0, -0.2, 0), Vector3(0, 0.35, 0), 0.11, 0.09, 8)
	MeshTools.tube(post, Vector3(0, 0.35, 0), Vector3(0, 3.1, 0), 0.05, 0.038, 8)
	MeshTools.tube(post, Vector3(0, 3.1, 0), Vector3(0, 3.18, 0), 0.05, 0.12, 8)
	MeshTools.tube(post, Vector3(0, 3.52, 0), Vector3(0, 3.6, 0), 0.13, 0.02, 8)
	var round_globe := Vector3(0.19, 0.19, 0.19)
	MeshTools.egg(lit, Vector3(0, 3.35, 0), round_globe, Vector2(0, TAU), Vector2(-1.5, 1.5))
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, post, _dark)
	MeshTools.add(mesh, lit, glass)
	return mesh


# The lamp of Liberdade: four paper lanterns in two pairs, over the street and
# over the sidewalk. Their middle is LANTERN_M in dc-world, lamps.rs.
func _lantern() -> Mesh:
	var post := MeshTools.begin()
	var trim := MeshTools.begin()
	var lit := MeshTools.begin()
	MeshTools.tube(post, Vector3(0, -0.2, 0), Vector3(0, 0.8, 0), 0.13, 0.11, 10)
	MeshTools.tube(trim, Vector3(0, 0.8, 0), Vector3(0, 0.9, 0), 0.13, 0.12, 10)
	MeshTools.tube(post, Vector3(0, 0.9, 0), Vector3(0, 6.1, 0), 0.085, 0.06, 10)
	MeshTools.tube(trim, Vector3(0, 6.1, 0), Vector3(0, 6.35, 0), 0.1, 0.01, 8)
	for way: float in [-1.0, 1.0]:
		# The arm rises and turns up at the end, like a roof.
		var bend := [Vector3(0, 5.65, 0), Vector3(0, 5.8, way * 0.6), Vector3(0, 6.02, way * 1.15)]
		for i in 2:
			MeshTools.tube(post, bend[i], bend[i + 1], 0.045, 0.036, 6)
		for hang: Vector2 in [Vector2(0.42, 5.75), Vector2(0.95, 5.93)]:
			var top := hang.y - 0.3
			var at := Vector3(0, top - 0.36, way * hang.x)
			MeshTools.tube(trim, Vector3(0, hang.y, at.z), Vector3(0, top, at.z), 0.012, 0.012, 4)
			MeshTools.tube(
				trim, Vector3(0, top + 0.03, at.z), Vector3(0, top - 0.05, at.z), 0.1, 0.13, 10
			)
			MeshTools.egg(lit, at, Vector3(0.23, 0.33, 0.23), Vector2(0, TAU), Vector2(-1.4, 1.4))
			MeshTools.tube(
				trim, at + Vector3(0, -0.31, 0), at + Vector3(0, -0.38, 0), 0.12, 0.08, 10
			)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, post, _red)
	MeshTools.add(mesh, trim, _dark)
	MeshTools.add(mesh, lit, paper)
	return mesh


# The gate over the street in Liberdade. The pillars stand where the posts of
# PropKind::Gate are, in dc-world, block.rs.
func _gate() -> Mesh:
	const HALF := 5.5
	const TIE := 6.35
	const TOP := 7.9
	var red := MeshTools.begin()
	var black := MeshTools.begin()
	for way: float in [-1.0, 1.0]:
		var foot := Vector3(way * HALF, 0, 0)
		var head := Vector3(way * (HALF - 0.28), TOP, 0)
		MeshTools.tube(black, foot + Vector3(0, -0.6, 0), foot.lerp(head, 0.12), 0.47, 0.43, 18)
		MeshTools.tube(red, foot.lerp(head, 0.12), head, 0.37, 0.31, 18)
		MeshTools.tube(red, head - Vector3(0, 0.26, 0), head, 0.31, 0.44, 18)
	MeshTools.box(red, Vector3(0, TIE, 0), Vector3(HALF * 2.0 + 1.9, 0.52, 0.3))
	MeshTools.box(red, Vector3(0, (TIE + TOP) * 0.5, 0), Vector3(0.62, TOP - TIE, 0.24))
	MeshTools.box(black, Vector3(0, (TIE + TOP) * 0.5 + 0.05, 0), Vector3(0.5, 0.8, 0.3))
	# The lintel curves up towards its ends, under a black ridge.
	const PIECES := 14
	const REACH := HALF + 1.75
	for i in PIECES:
		var x := [lerpf(-REACH, REACH, float(i) / PIECES), lerpf(-REACH, REACH, (i + 1.0) / PIECES)]
		var rise := x.map(func(v: float) -> float: return TOP + 0.62 * pow(absf(v) / REACH, 2.6))
		_beam(red, x, rise, 0.0, 0.42, 0.3)
		_beam(red, x, rise, 0.42, 0.72, 0.4)
		_beam(black, x, rise, 0.72, 0.92, 0.52)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, red, _red)
	MeshTools.add(mesh, black, _dark)
	return mesh


# A piece of a lintel from x[0] to x[1], whose underside is at y[0] and y[1].
func _beam(tool: SurfaceTool, x: Array, y: Array, low: float, high: float, half: float) -> void:
	var ends := []
	for i in 2:
		for corner: Vector2 in [
			Vector2(low, -half), Vector2(high, -half), Vector2(high, half), Vector2(low, half)
		]:
			ends.append(Vector3(x[i], y[i] + corner.x, corner.y))
	var sides := [
		[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7], [3, 2, 1, 0], [4, 5, 6, 7]
	]
	for side: Array in sides:
		var way: Vector3 = (ends[side[1]] - ends[side[0]]).cross(ends[side[2]] - ends[side[0]])
		for k: int in [0, 2, 1, 0, 3, 2]:
			tool.set_normal(way.normalized())
			tool.set_uv(Vector2.ZERO)
			tool.add_vertex(ends[side[k]])


# A round lamp in the ceiling; the origin is where its light comes from.
func _downlight() -> Mesh:
	var ring := MeshTools.begin()
	var lit := MeshTools.begin()
	MeshTools.tube(ring, Vector3(0, 0.05, 0), Vector3(0, -0.02, 0), 0.34, 0.31, 14)
	MeshTools.tube(lit, Vector3(0, -0.01, 0), Vector3(0, -0.03, 0), 0.26, 0.25, 14)
	MeshTools.tube(lit, Vector3(0, -0.029, 0), Vector3(0, -0.03, 0), 0.25, 0.0, 14)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, ring, _dark)
	MeshTools.add(mesh, lit, glass)
	return mesh


# A column on the sidewalk with an arm over the road, as São Paulo hangs them,
# and a second head at eye level. The lenses face the traffic at -Z.
func _traffic_light() -> Mesh:
	var post := MeshTools.begin()
	var cases := MeshTools.begin()
	var lenses := MeshTools.begin()
	var arm := Vector3(-3.6, 5.7, 0)
	MeshTools.tube(post, Vector3.ZERO, Vector3(0, 5.6, 0), 0.085, 0.07, 8)
	MeshTools.tube(post, Vector3(0, 5.3, 0), arm, 0.055, 0.04, 6)
	for head: Vector3 in [arm + Vector3(0, -0.55, 0), Vector3(0, 2.9, -0.16)]:
		MeshTools.box(cases, head, Vector3(0.36, 1.06, 0.2))
		MeshTools.box(cases, head + Vector3(0, 0, 0.11), Vector3(0.56, 1.26, 0.02))
		_face(lenses, head + Vector3(0, 0, -0.106), Vector2(0.32, 0.98))
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, post, _steel)
	MeshTools.add(mesh, cases, _dark)
	MeshTools.add(mesh, lenses, lens)
	return mesh


## The cables of tools/osm-import (wires.rs) end at these insulators. One pole in
## three carries a transformer, another the boxes of the telephone companies.
func _pole(id: int) -> Mesh:
	var post := MeshTools.begin()
	var iron := MeshTools.begin()
	var grey := MeshTools.begin()
	MeshTools.tube(post, Vector3(0, -0.3, 0), Vector3(0, 9.4, 0), 0.17, 0.11, 8)
	MeshTools.box(iron, Vector3(0, 8.7, -0.3), Vector3(0.1, 0.1, 1.6))
	for z: float in [-0.95, -0.4, 0.35]:
		MeshTools.tube(iron, Vector3(0, 8.74, z), Vector3(0, 8.93, z), 0.05, 0.03, 6)
	MeshTools.box(iron, Vector3(0, 7.2, -0.14), Vector3(0.08, 0.7, 0.06))
	for y: float in [6.95, 7.25, 7.45]:
		MeshTools.tube(iron, Vector3(-0.06, y, -0.18), Vector3(0.06, y, -0.18), 0.04, 0.04, 6)
	MeshTools.box(iron, Vector3(0, 5.6, -0.16), Vector3(0.3, 0.08, 0.1))
	if id == 1:
		MeshTools.tube(grey, Vector3(0, 7.55, 0.42), Vector3(0, 8.4, 0.42), 0.27, 0.27, 12)
		MeshTools.tube(grey, Vector3(0, 8.4, 0.42), Vector3(0, 8.46, 0.42), 0.29, 0.24, 12)
		MeshTools.box(iron, Vector3(0, 7.6, 0.2), Vector3(0.5, 0.08, 0.5))
	elif id == 2:
		MeshTools.box(grey, Vector3(0.5, 5.48, -0.2), Vector3(0.5, 0.2, 0.16))
		MeshTools.box(grey, Vector3(0, 4.7, -0.2), Vector3(0.32, 0.45, 0.18))
		# A coil of spare cable, as on every other corner.
		for i in 12:
			var a := TAU * i / 12.0
			var b := TAU * (i + 1) / 12.0
			MeshTools.tube(
				iron,
				Vector3(-0.42 + cos(a) * 0.26, 5.3 + sin(a) * 0.26, -0.24),
				Vector3(-0.42 + cos(b) * 0.26, 5.3 + sin(b) * 0.26, -0.24),
				0.035,
				0.035,
				5
			)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, post, pole)
	MeshTools.add(mesh, iron, _dark)
	if id > 0:
		MeshTools.add(mesh, grey, _steel)
	return mesh


# The road is at -Z and the buses come from -X, where the advert stands.
func _bus_stop() -> Mesh:
	var tool := MeshTools.begin()
	tool.set_uv2(Vector2(StopPart.FRAME, 0))
	for x: float in [-1.75, 1.75]:
		MeshTools.box(tool, Vector3(x, 1.15, 0.36), Vector3(0.09, 2.7, 0.09))
	MeshTools.box(tool, Vector3(-1.75, 1.15, -0.72), Vector3(0.09, 2.7, 0.07))
	MeshTools.box(tool, Vector3(0, 2.53, -0.1), Vector3(3.9, 0.09, 1.5))
	MeshTools.box(tool, Vector3(0, 2.37, -0.83), Vector3(3.9, 0.24, 0.04))
	MeshTools.box(tool, Vector3(0, 0.86, 0.38), Vector3(3.42, 0.3, 0.03))
	MeshTools.box(tool, Vector3(0, 2.0, 0.38), Vector3(3.42, 0.05, 0.05))
	# The box of the advert, and the board of the lines behind those who wait.
	MeshTools.box(tool, Vector3(-1.75, 1.35, -0.18), Vector3(0.12, 1.85, 1.06))
	MeshTools.box(tool, Vector3(1.32, 1.5, 0.37), Vector3(0.52, 0.72, 0.05))
	tool.set_uv2(Vector2(StopPart.BENCH, 0))
	MeshTools.box(tool, Vector3(0.1, 0.46, 0.16), Vector3(2.2, 0.05, 0.36))
	for x: float in [-0.8, 1.0]:
		MeshTools.box(tool, Vector3(x, 0.17, 0.2), Vector3(0.06, 0.54, 0.24))
	tool.set_uv2(Vector2(StopPart.LAMP, 0))
	MeshTools.box(tool, Vector3(0.1, 2.46, -0.1), Vector3(3.0, 0.03, 0.1))
	tool.set_uv2(Vector2(StopPart.STRIP, 0))
	_sheet(tool, Vector3(0, 2.37, -0.852), Vector2(1.9, 0.18), Vector3.FORWARD)
	_sheet(tool, Vector3(0, 2.37, -0.808), Vector2(1.9, 0.18), Vector3.BACK)
	tool.set_uv2(Vector2(StopPart.BOARD, 0))
	_sheet(tool, Vector3(1.32, 1.5, 0.343), Vector2(0.45, 0.6), Vector3.FORWARD)
	tool.set_uv2(Vector2(StopPart.ADVERT, 0))
	_sheet(tool, Vector3(-1.812, 1.35, -0.18), Vector2(1.0, 1.75), Vector3.LEFT)
	_sheet(tool, Vector3(-1.688, 1.35, -0.18), Vector2(1.0, 1.75), Vector3.RIGHT)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, tool, stop)
	return mesh


# Where the sidewalk has no room for a roof. Its board looks along the street.
func _bus_totem() -> Mesh:
	var tool := MeshTools.begin()
	tool.set_uv2(Vector2(StopPart.FRAME, 0))
	MeshTools.box(tool, Vector3(0, 1.35, 0), Vector3(0.1, 3.1, 0.1))
	MeshTools.box(tool, Vector3(0, 2.3, 0), Vector3(0.12, 0.88, 0.5))
	for way: Vector3 in [Vector3.LEFT, Vector3.RIGHT]:
		tool.set_uv2(Vector2(StopPart.HEADER, 0))
		_sheet(tool, Vector3(0, 2.6, 0) + way * 0.062, Vector2(0.45, 0.2), way)
		tool.set_uv2(Vector2(StopPart.BOARD, 0))
		_sheet(tool, Vector3(0, 2.19, 0) + way * 0.062, Vector2(0.45, 0.6), way)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, tool, stop)
	return mesh


# An upright quad facing `way`, UV from the top left as seen from there.
func _sheet(tool: SurfaceTool, center: Vector3, size: Vector2, way: Vector3) -> void:
	var across := Vector3.UP.cross(way)
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		tool.set_normal(way)
		tool.set_uv(corner)
		var up := Vector3.UP * (0.5 - corner.y) * size.y
		tool.add_vertex(center + across * (corner.x - 0.5) * size.x + up)


# The names of two streets at their corner, one plate over the other, written on
# both sides. name_post.gdshader turns the lower one to its street.
func _name_post() -> Mesh:
	const PLATE := Vector3(1.2, 0.45, 0.05)
	var tool := MeshTools.begin()
	MeshTools.tube(tool, Vector3(0, -0.2, 0), Vector3(0, 2.44, 0), 0.03, 0.03, 6)
	MeshTools.tube(tool, Vector3(0, 2.44, 0), Vector3(0, 2.95, 0), 0.02, 0.02, 6)
	for y: float in [2.22, 2.7]:
		var center := Vector3(0, y, 0)
		MeshTools.box(tool, center, PLATE)
		for side: float in [-1.0, 1.0]:
			var lift := Vector3(0, 0, side * (PLATE.z * 0.5 + 0.002))
			MeshTools.panel(tool, center + lift, Vector2(PLATE.x, PLATE.y), side > 0.0)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, tool, name_post)
	return mesh


# An upright quad facing -Z, UV from the top left as seen from the front.
func _face(tool: SurfaceTool, center: Vector3, size: Vector2) -> void:
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		tool.set_normal(Vector3.FORWARD)
		tool.set_uv(corner)
		tool.add_vertex(center + Vector3((0.5 - corner.x) * size.x, (0.5 - corner.y) * size.y, 0))
