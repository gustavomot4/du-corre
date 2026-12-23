# Builds the meshes repeated all over the map: trees, street lamps, traffic
# lights, poles, bus stops and, from thing_meshes.gd, what cars knock over. The
# order and the meaning of -Z follow dc_world::PropKind. Trees grow like the
# ones in art/lab/canopy.gd, thinned to one mesh each because the city shows
# hundreds at a time.
extends RefCounted

const MeshTools := preload("res://world/mesh_tools.gd")
const ThingMeshes := preload("res://world/thing_meshes.gd")
const VARIANTS := 3
const LAMP_HEIGHT := 8.2
const LAMP_ARM := 1.8
const SPRIGS := 300

var leaves := ShaderMaterial.new()
var glass := ShaderMaterial.new()
var bark := ShaderMaterial.new()
var lens := ShaderMaterial.new()

var _soil := StandardMaterial3D.new()
var _steel := StandardMaterial3D.new()
var _concrete := StandardMaterial3D.new()
var _dark := StandardMaterial3D.new()


func _init() -> void:
	leaves.shader = preload("res://world/leaves.gdshader")
	leaves.set_shader_parameter("sprig", _sprig())
	glass.shader = preload("res://world/lamp_glass.gdshader")
	lens.shader = preload("res://world/signal_lens.gdshader")
	bark.shader = preload("res://world/bark.gdshader")
	_soil.albedo_color = Color(0.14, 0.105, 0.075)
	_soil.roughness = 1.0
	_steel.albedo_color = Color(0.33, 0.35, 0.36)
	_steel.metallic = 0.5
	_steel.roughness = 0.5
	_concrete.albedo_color = Color(0.36, 0.35, 0.33)
	_concrete.roughness = 0.9
	_dark.albedo_color = Color(0.03, 0.032, 0.035)
	_dark.roughness = 0.6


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
	out.append_array(ThingMeshes.new().all())
	var garden := _garden_lamp()
	for i in VARIANTS:
		out.append(garden)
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
		_card(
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
	MeshTools.add(mesh, post, _steel)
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
	MeshTools.add(mesh, post, _concrete)
	MeshTools.add(mesh, iron, _dark)
	if id > 0:
		MeshTools.add(mesh, grey, _steel)
	return mesh


func _bus_stop() -> Mesh:
	var frame := MeshTools.begin()
	var panel := MeshTools.begin()
	for x: float in [-1.7, 1.7]:
		MeshTools.box(frame, Vector3(x, 1.25, 0.35), Vector3(0.09, 2.5, 0.09))
	MeshTools.box(frame, Vector3(0, 2.52, -0.1), Vector3(3.9, 0.1, 1.5))
	MeshTools.box(frame, Vector3(0, 0.48, 0.3), Vector3(2.2, 0.06, 0.38))
	MeshTools.box(panel, Vector3(0, 2.45, -0.1), Vector3(3.2, 0.03, 0.1))
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, frame, _dark)
	MeshTools.add(mesh, panel, glass)
	return mesh


# An upright quad facing -Z, UV from the top left as seen from the front.
func _face(tool: SurfaceTool, center: Vector3, size: Vector2) -> void:
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		tool.set_normal(Vector3.FORWARD)
		tool.set_uv(corner)
		tool.add_vertex(center + Vector3((0.5 - corner.x) * size.x, (0.5 - corner.y) * size.y, 0))


func _card(
	tool: SurfaceTool, at: Vector3, turn: Basis, size: Vector2, shade: float, out: Vector3
) -> void:
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		# Normals from the crown, not the card: the tree is lit as one volume.
		tool.set_normal(out)
		tool.set_uv(corner)
		tool.set_uv2(Vector2(shade, 0))
		tool.add_vertex(
			at + turn * Vector3((corner.x - 0.5) * size.x, (0.5 - corner.y) * size.y, 0)
		)


# A leafy branch end, drawn once at start: many small leaves around three twigs.
func _sprig() -> Texture2D:
	const SIZE := 256
	var rng := RandomNumberGenerator.new()
	rng.seed = 5
	var image := Image.create(SIZE, SIZE, false, Image.FORMAT_RGBA8)
	# Leaf-coloured everywhere, or the edges would turn dark in the mipmaps.
	image.fill(Color(0.6, 0.6, 0.6, 0.0))
	var foot := Vector2(SIZE * 0.5, SIZE - 6)
	for twig: Vector2 in [Vector2(128, 24), Vector2(46, 84), Vector2(212, 78)]:
		for k in 60:
			var p := foot.lerp(twig, k / 60.0)
			image.fill_rect(Rect2i(int(p.x) - 1, int(p.y) - 1, 2, 2), Color(0.35, 0.3, 0.25))
		for i in 15:
			var t := 0.28 + 0.74 * i / 14.0
			var base := foot.lerp(twig, minf(t, 1.0))
			var side := 1.0 if i % 2 else -1.0
			var turn := side * rng.randf_range(0.5, 1.25) * (0.15 if i == 14 else 1.0)
			var way := (twig - foot).normalized().rotated(turn) * rng.randf_range(34, 48)
			_leaf(image, base, way, rng.randf_range(0.72, 1.0))
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)


func _leaf(image: Image, start: Vector2, way: Vector2, tone: float) -> void:
	var box := Rect2(start, Vector2.ZERO).expand(start + way).grow(12)
	box = box.intersection(Rect2(1, 1, image.get_width() - 2, image.get_height() - 2))
	for y in range(int(box.position.y), int(box.end.y)):
		for x in range(int(box.position.x), int(box.end.x)):
			var v := Vector2(x, y) - start
			var t := way.dot(v) / way.length_squared()
			if t < 0.0 or t > 1.0:
				continue
			var across := way.cross(v) / way.length()
			if absf(across) > pow(sin(t * PI), 0.8) * 10.0 * (1.15 - 0.4 * t):
				continue
			# One half catches more light; the rib is a thin line.
			var shade := tone * (0.62 + 0.2 * t + (0.13 if across > 0.0 else 0.0))
			if absf(across) < 0.8:
				shade *= 0.8
			image.set_pixel(x, y, Color(shade, shade, shade))
