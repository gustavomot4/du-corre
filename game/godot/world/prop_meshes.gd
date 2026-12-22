# Builds the meshes repeated all over the map: trees, street lamps, traffic
# lights, poles and bus stops. The order and the meaning of -Z follow
# dc_world::PropKind. Trees grow like the ones in art/lab/canopy.gd, thinned to
# one mesh each because the city shows hundreds at a time.
extends RefCounted

const VARIANTS := 3
const LAMP_HEIGHT := 8.2
const LAMP_ARM := 1.8
const SPRIGS := 260

var leaves := ShaderMaterial.new()
var glass := ShaderMaterial.new()

var _bark := StandardMaterial3D.new()
var _steel := StandardMaterial3D.new()
var _concrete := StandardMaterial3D.new()
var _dark := StandardMaterial3D.new()
var _lens := ShaderMaterial.new()


func _init() -> void:
	leaves.shader = preload("res://world/leaves.gdshader")
	leaves.set_shader_parameter("sprig", _sprig())
	glass.shader = preload("res://world/lamp_glass.gdshader")
	_lens.shader = preload("res://world/signal_lens.gdshader")
	_bark.albedo_color = Color(0.17, 0.135, 0.1)
	_bark.roughness = 0.95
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
	for single: Mesh in [_street_light(), _traffic_light(), _pole(), _bus_stop()]:
		for i in VARIANTS:
			out.append(single)
	return out


func _tree(id: int) -> Mesh:
	var rng := RandomNumberGenerator.new()
	rng.seed = 71 + id * 13
	var wood := _tool()
	var crown := _tool()
	var height := 7.4 + id * 0.9
	var lean := Vector3(rng.randf_range(-0.4, 0.4), 0, rng.randf_range(-0.4, 0.4))
	var fork := Vector3(0, 2.7 + id * 0.3, 0) + lean
	_tube(wood, Vector3.ZERO, fork * 0.5, 0.2, 0.15, 8)
	_tube(wood, fork * 0.5, fork, 0.15, 0.125, 8)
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
		_tube(wood, fork, elbow, 0.08, 0.05, 5)
		_tube(wood, elbow, tip, 0.05, 0.015, 5)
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
	_add(mesh, wood, _bark)
	_add(mesh, crown, leaves)
	return mesh


func _street_light() -> Mesh:
	var post := _tool()
	var lit := _tool()
	var top := Vector3(0, LAMP_HEIGHT + 0.1, 0)
	_tube(post, Vector3.ZERO, Vector3(0, 0.9, 0), 0.105, 0.1, 8)
	_tube(post, Vector3(0, 0.9, 0), Vector3(0, LAMP_HEIGHT - 0.6, 0), 0.08, 0.055, 8)
	_tube(post, Vector3(0, LAMP_HEIGHT - 0.6, 0), top + Vector3(0, 0, -0.5), 0.05, 0.04, 6)
	_tube(post, top + Vector3(0, 0, -0.5), top + Vector3(0, 0.06, -LAMP_ARM + 0.3), 0.04, 0.035, 6)
	_box(post, top + Vector3(0, 0.08, -LAMP_ARM), Vector3(0.3, 0.1, 0.78))
	_box(lit, top + Vector3(0, 0.02, -LAMP_ARM), Vector3(0.24, 0.03, 0.6))
	var mesh := ArrayMesh.new()
	_add(mesh, post, _steel)
	_add(mesh, lit, glass)
	return mesh


# A column on the sidewalk with an arm over the road, as São Paulo hangs them,
# and a second head at eye level. The lenses face the traffic at -Z.
func _traffic_light() -> Mesh:
	var post := _tool()
	var cases := _tool()
	var lenses := _tool()
	var arm := Vector3(-3.6, 5.7, 0)
	_tube(post, Vector3.ZERO, Vector3(0, 5.6, 0), 0.085, 0.07, 8)
	_tube(post, Vector3(0, 5.3, 0), arm, 0.055, 0.04, 6)
	for head: Vector3 in [arm + Vector3(0, -0.55, 0), Vector3(0, 2.9, -0.16)]:
		_box(cases, head, Vector3(0.36, 1.06, 0.2))
		_box(cases, head + Vector3(0, 0, 0.11), Vector3(0.56, 1.26, 0.02))
		_face(lenses, head + Vector3(0, 0, -0.106), Vector2(0.32, 0.98))
	var mesh := ArrayMesh.new()
	_add(mesh, post, _steel)
	_add(mesh, cases, _dark)
	_add(mesh, lenses, _lens)
	return mesh


func _pole() -> Mesh:
	var post := _tool()
	var iron := _tool()
	_tube(post, Vector3.ZERO, Vector3(0, 9.4, 0), 0.17, 0.11, 8)
	_box(iron, Vector3(0, 8.7, 0), Vector3(2.0, 0.1, 0.1))
	_box(iron, Vector3(0, 7.2, 0), Vector3(0.1, 0.9, 0.12))
	for x: float in [-0.85, -0.3, 0.3, 0.85]:
		_tube(iron, Vector3(x, 8.75, 0), Vector3(x, 8.95, 0), 0.05, 0.035, 5)
	var mesh := ArrayMesh.new()
	_add(mesh, post, _concrete)
	_add(mesh, iron, _dark)
	return mesh


func _bus_stop() -> Mesh:
	var frame := _tool()
	var panel := _tool()
	for x: float in [-1.7, 1.7]:
		_box(frame, Vector3(x, 1.25, 0.35), Vector3(0.09, 2.5, 0.09))
	_box(frame, Vector3(0, 2.52, -0.1), Vector3(3.9, 0.1, 1.5))
	_box(frame, Vector3(0, 0.48, 0.3), Vector3(2.2, 0.06, 0.38))
	_box(panel, Vector3(0, 2.45, -0.1), Vector3(3.2, 0.03, 0.1))
	var mesh := ArrayMesh.new()
	_add(mesh, frame, _dark)
	_add(mesh, panel, glass)
	return mesh


func _tool() -> SurfaceTool:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	return tool


func _add(mesh: ArrayMesh, tool: SurfaceTool, material: Material) -> void:
	tool.commit(mesh)
	mesh.surface_set_material(mesh.get_surface_count() - 1, material)


func _tube(tool: SurfaceTool, a: Vector3, b: Vector3, ra: float, rb: float, sides: int) -> void:
	var way := (b - a).normalized()
	var side := (Vector3.RIGHT if absf(way.x) < 0.9 else Vector3.UP).cross(way).normalized()
	for i in sides:
		var n0 := side.rotated(way, TAU * i / sides)
		var n1 := side.rotated(way, TAU * (i + 1) / sides)
		var quad := [[a + n0 * ra, n0], [b + n0 * rb, n0], [b + n1 * rb, n1], [a + n1 * ra, n1]]
		for k: int in [0, 2, 1, 0, 3, 2]:
			tool.set_normal(quad[k][1])
			tool.set_uv(Vector2.ZERO)
			tool.add_vertex(quad[k][0])


func _box(tool: SurfaceTool, center: Vector3, size: Vector3) -> void:
	for axis in 3:
		for way: float in [-1.0, 1.0]:
			var n := Vector3.ZERO
			n[axis] = way
			var u := Vector3.ZERO
			u[(axis + 1) % 3] = size[(axis + 1) % 3] * 0.5
			var v := Vector3.ZERO
			v[(axis + 2) % 3] = size[(axis + 2) % 3] * 0.5 * way
			var middle := center + n * size[axis] * 0.5
			var corners := [middle - u - v, middle + u - v, middle + u + v, middle - u + v]
			for k: int in [0, 2, 1, 0, 3, 2]:
				tool.set_normal(n)
				tool.set_uv(Vector2.ZERO)
				tool.add_vertex(corners[k])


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


# A twig with leaflets on both sides, drawn once at start.
func _sprig() -> Texture2D:
	const SIZE := 128
	var image := Image.create(SIZE, SIZE, false, Image.FORMAT_RGBA8)
	for y in range(22, SIZE - 2):
		image.fill_rect(Rect2i(63, y, 2, 1), Color(0.5, 0.5, 0.5))
	for i in 11:
		var row := floori(i * 0.5)
		var start := Vector2(64, 112 - row * 17 + (i % 2) * 5)
		var way := Vector2(
			(46.0 - absf(row - 2.0) * 4.0) * (1.0 if i % 2 else -1.0), -16.0 - row * 3.0
		)
		if i == 10:
			way = Vector2(2, -30)
			start = Vector2(64, 32)
		for y in range(maxi(0, start.y + way.y - 12), mini(SIZE, start.y + 12)):
			for x in SIZE:
				var v := Vector2(x, y) - start
				var t := way.dot(v) / way.length_squared()
				if t < 0.0 or t > 1.0:
					continue
				var across := way.cross(v) / way.length()
				if absf(across) > pow(sin(t * PI), 0.7) * 9.5 * (1.2 - 0.45 * t):
					continue
				var shade := 0.6 + 0.22 * t + (0.14 if across > 0.0 else 0.0)
				image.set_pixel(x, y, Color(shade, shade, shade))
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)
