# The room of the garage: a small workshop at night, built from boxes and
# cylinders when the scene opens. The car stands at the origin facing -Z, with
# its nose towards the roller door.
extends Node3D

const Vao := preload("res://shared/ui/vao.gd")
const FloorMirror := preload("res://shared/graphics/floor_mirror.gd")
const SurfaceTextures := preload("res://world/surface_textures.gd")
const CONCRETE := preload("res://garage/concrete.gdshader")
const RIBBED := preload("res://garage/ribbed.gdshader")

## Half width, height and half length of the room, m.
const ROOM := Vector3(6.2, 3.9, 6.6)
const DOOR := Vector2(3.4, 2.7)
const TUBE_X := 1.75
const TUBE_Z: Array[float] = [-3.3, 0.2, 3.7]
const TUBE_COLOR := Color("dbe9ff")
const TUBE_GLOW := 5.5
const STREET := Color("ff9a3d")
const NEON_RED := Color("ff2149")
const NEON_BLUE := Color("1f63ff")
const NEON_SIZE := Vector2i(1280, 320)
const NEON_AT := Vector3(0.05, 1.95, ROOM.z - 0.06)

## How long the room is captured for its own reflections before it is kept.
const PROBE_FRAMES := 12
const ALL_LAYERS := 0xFFFFF

## The lights of the room and how strong each one is with everything on.
var _lights := {}
var _probe: ReflectionProbe
var _floor := _concrete(true)
var _slab: MeshInstance3D
var _tubes := _glow(TUBE_COLOR, TUBE_GLOW)
var _dimming: Tween
var _level := 1.0

var _steel := _paint(Color("3a3f45"), 0.5, 0.6)
var _dark := _paint(Color("101215"), 0.75, 0.1)
var _rubber := _paint(Color("0e0f10"), 0.86, 0.0)
var _wood := _paint(Color("4a3423"), 0.7, 0.0)
var _red := _paint(Color("8e1a16"), 0.36, 0.25)
var _blue := _paint(Color("1c3f73"), 0.42, 0.25)
var _chrome := _paint(Color("c4c9ce"), 0.22, 0.9)


func _ready() -> void:
	_build_shell()
	_build_door()
	_build_ceiling()
	_build_bench()
	_build_tyres()
	_build_corner()
	_build_neon()
	_light()


## Turns the tubes down to this share of their light, to show off what glows.
func dim(share: float) -> void:
	if is_equal_approx(share, _level):
		return
	if _dimming != null:
		_dimming.kill()
	_dimming = create_tween()
	_dimming.tween_method(_set_level, _level, share, 0.45).set_trans(Tween.TRANS_SINE)


## Waxes the floor and gives it the reflection of the room, or takes both away with null.
func polish(picture: Texture2D) -> void:
	_floor.set_shader_parameter("mirror_map", picture)
	_slab.set_instance_shader_parameter("mirror", 0.0 if picture == null else 1.0)
	# Without the coarse picture of the probe, or every lamp shows twice.
	_probe.reflection_mask = ALL_LAYERS & ~(0 if picture == null else FloorMirror.LAYER)
	if _probe.update_mode == ReflectionProbe.UPDATE_ONCE:
		_settle()


func _set_level(share: float) -> void:
	_level = share
	for light: Light3D in _lights:
		light.light_energy = _lights[light] * share
	_tubes.emission_energy_multiplier = TUBE_GLOW * share
	_probe.intensity = share


func _build_shell() -> void:
	var walls := _concrete(false)
	_slab = _box(self, Vector3(ROOM.x * 2, 0.2, ROOM.z * 2), Vector3(0, -0.1, 0), _floor)
	_slab.layers = FloorMirror.LAYER
	for side: float in [-1.0, 1.0]:
		var at := Vector3(side * (ROOM.x + 0.1), ROOM.y * 0.5, 0)
		_box(self, Vector3(0.2, ROOM.y, ROOM.z * 2 + 0.4), at, walls)
	_box(self, Vector3(ROOM.x * 2, ROOM.y, 0.2), Vector3(0, ROOM.y * 0.5, ROOM.z + 0.1), walls)
	# The front wall leaves the hole of the door.
	var beside := ROOM.x - DOOR.x * 0.5
	for side: float in [-1.0, 1.0]:
		var middle := Vector3(side * (DOOR.x + beside) * 0.5, ROOM.y * 0.5, -ROOM.z - 0.1)
		_box(self, Vector3(beside, ROOM.y, 0.2), middle, walls)
	var above := ROOM.y - DOOR.y
	_box(self, Vector3(DOOR.x, above, 0.2), Vector3(0, DOOR.y + above * 0.5, -ROOM.z - 0.1), walls)
	var ground := StaticBody3D.new()
	var plane := CollisionShape3D.new()
	plane.shape = WorldBoundaryShape3D.new()
	ground.add_child(plane)
	add_child(ground)


func _build_door() -> void:
	var sheet := ShaderMaterial.new()
	sheet.shader = RIBBED
	# Not quite shut: the street's sodium light comes in under it.
	const GAP := 0.16
	_box(
		self,
		Vector3(DOOR.x, DOOR.y - GAP, 0.05),
		Vector3(0, GAP + (DOOR.y - GAP) * 0.5, -ROOM.z - 0.08),
		sheet
	)
	_box(self, Vector3(DOOR.x, 0.07, 0.09), Vector3(0, GAP, -ROOM.z - 0.08), _steel)
	_box(self, Vector3(DOOR.x + 0.3, 0.34, 0.36), Vector3(0, DOOR.y + 0.1, -ROOM.z + 0.12), _steel)
	for side: float in [-1.0, 1.0]:
		var rail := Vector3(side * DOOR.x * 0.5, DOOR.y * 0.5, -ROOM.z - 0.02)
		_box(self, Vector3(0.09, DOOR.y, 0.14), rail, _steel)
	var outside := _glow(STREET, 2.2)
	_box(self, Vector3(DOOR.x, GAP + 0.1, 0.02), Vector3(0, 0.08, -ROOM.z - 0.6), outside)


func _build_ceiling() -> void:
	var sheet := ShaderMaterial.new()
	sheet.shader = RIBBED
	sheet.set_shader_parameter("horizontal", false)
	sheet.set_shader_parameter("pitch_m", 0.19)
	sheet.set_shader_parameter("color", Color("565c62"))
	_box(self, Vector3(ROOM.x * 2, 0.06, ROOM.z * 2), Vector3(0, ROOM.y + 0.03, 0), sheet)
	for i in 5:
		var z := lerpf(-ROOM.z + 0.8, ROOM.z - 0.8, i / 4.0)
		_box(self, Vector3(ROOM.x * 2, 0.16, 0.09), Vector3(0, ROOM.y - 0.08, z), _steel)
	for side: float in [-1.0, 1.0]:
		for z in TUBE_Z:
			var at := Vector3(side * TUBE_X, ROOM.y - 0.62, z)
			_box(self, Vector3(0.2, 0.05, 2.5), at + Vector3(0, 0.055, 0), _steel)
			for tube: float in [-0.05, 0.05]:
				_rod(self, 0.017, 2.4, at + Vector3(tube, 0, 0), Vector3.BACK, _tubes, 10)
			for end: float in [-1.0, 1.0]:
				_rod(self, 0.006, 0.5, at + Vector3(0, 0.32, end), Vector3.UP, _dark, 6)


# Work bench along the back wall, with the board where every tool has a place.
func _build_bench() -> void:
	var bench := Node3D.new()
	bench.position = Vector3(3.1, 0, ROOM.z - 0.36)
	add_child(bench)
	_box(bench, Vector3(3.8, 0.06, 0.68), Vector3(0, 0.9, 0), _wood)
	_box(bench, Vector3(3.8, 0.04, 0.62), Vector3(0, 0.32, 0), _steel)
	for x: float in [-1.8, 0.0, 1.8]:
		_box(bench, Vector3(0.07, 0.88, 0.58), Vector3(x, 0.44, 0), _steel)
	# A vice, a grinder, tins and a battery.
	_box(bench, Vector3(0.12, 0.12, 0.24), Vector3(-1.45, 0.99, -0.2), _blue)
	_box(bench, Vector3(0.16, 0.05, 0.08), Vector3(-1.45, 1.06, -0.32), _chrome)
	_rod(bench, 0.09, 0.05, Vector3(-0.72, 1.06, -0.05), Vector3.RIGHT, _dark, 20)
	_rod(bench, 0.09, 0.05, Vector3(-0.44, 1.06, -0.05), Vector3.RIGHT, _dark, 20)
	_box(bench, Vector3(0.24, 0.13, 0.14), Vector3(-0.58, 1.05, -0.05), _steel)
	for i in 5:
		var tint: Material = [_red, _blue, _steel, _red, _chrome][i]
		var tall := 0.14 + 0.05 * (i * 7 % 3)
		var at := Vector3(0.45 + i * 0.17, 0.93 + tall * 0.5, 0.12 - 0.05 * (i % 2))
		_rod(bench, 0.055, tall, at, Vector3.UP, tint, 16)
	_box(bench, Vector3(0.26, 0.2, 0.18), Vector3(1.55, 1.03, 0.0), _dark)
	for i in 4:
		var at := Vector3(-1.3 + i * 0.72, 0.42, 0.02)
		_box(bench, Vector3(0.5, 0.2 + 0.06 * (i % 2), 0.4), at, [_wood, _dark, _blue, _wood][i])

	var board := Vector3(0, 1.72, 0.32)
	_box(bench, Vector3(3.2, 1.05, 0.03), board, _paint(Color("22262b"), 0.8, 0.0))
	for i in 11:
		var long := 0.46 - 0.028 * i
		var x := -1.42 + i * 0.13
		_box(
			bench, Vector3(0.022, long, 0.012), board + Vector3(x, 0.4 - long * 0.5, -0.03), _chrome
		)
		_rod(bench, 0.024, 0.014, board + Vector3(x, 0.4, -0.03), Vector3.BACK, _chrome, 12)
	for i in 6:
		var at := board + Vector3(0.22 + i * 0.2, 0.22, -0.03)
		_box(bench, Vector3(0.012, 0.26, 0.012), at, _chrome)
		_box(bench, Vector3(0.036, 0.12, 0.034), at + Vector3(0, 0.18, 0), [_red, _blue][i % 2])
	for i in 3:
		var at := board + Vector3(0.3 + i * 0.42, -0.3, -0.03)
		_box(bench, Vector3(0.03, 0.26, 0.02), at, _wood)
		_box(bench, Vector3(0.14, 0.05, 0.04), at + Vector3(0, 0.14, 0), _steel)


func _build_tyres() -> void:
	var rack := Node3D.new()
	rack.position = Vector3(ROOM.x - 0.4, 0, 1.6)
	add_child(rack)
	for z: float in [-1.5, 0.0, 1.5]:
		_box(rack, Vector3(0.5, 2.3, 0.05), Vector3(0, 1.15, z), _steel)
	for level in 3:
		var y := 0.28 + level * 0.76
		for x: float in [-0.17, 0.17]:
			_box(rack, Vector3(0.04, 0.04, 3.0), Vector3(x, y, 0), _steel)
		for i in 12:
			var z := -1.34 + i * 0.235 + (0.06 if i > 5 else 0.0)
			if (level * 5 + i * 3) % 11 == 4:
				continue
			_tyre(rack, Vector3(0, y + 0.27, z), Vector3.BACK)
	for i in 4:
		_tyre(self, Vector3(-ROOM.x + 0.62, 0.1 + i * 0.195, 4.6), Vector3.UP)
	for i in 2:
		_tyre(self, Vector3(-ROOM.x + 0.7, 0.1 + i * 0.195, 3.8), Vector3.UP)


# Tool cabinet, drums and a jack.
func _build_corner() -> void:
	var cabinet := Node3D.new()
	cabinet.position = Vector3(-ROOM.x + 0.36, 0, 0.6)
	add_child(cabinet)
	_box(cabinet, Vector3(0.5, 0.86, 1.0), Vector3(0, 0.55, 0), _red)
	_box(cabinet, Vector3(0.42, 0.42, 0.94), Vector3(-0.02, 1.2, 0), _red)
	for i in 5:
		var y := 0.24 + i * 0.165
		_box(cabinet, Vector3(0.012, 0.012, 0.98), Vector3(0.252, y - 0.082, 0), _dark)
		_box(cabinet, Vector3(0.03, 0.018, 0.8), Vector3(0.262, y + 0.03, 0), _chrome)
	for i in 3:
		_box(cabinet, Vector3(0.02, 0.014, 0.74), Vector3(0.195, 1.09 + i * 0.12, 0), _chrome)
	for x: float in [-0.18, 0.18]:
		for z: float in [-0.42, 0.42]:
			_rod(cabinet, 0.055, 0.04, Vector3(x, 0.06, z), Vector3.RIGHT, _dark, 14)

	var tints := [_blue, _red, _blue]
	for i in 3:
		var at := Vector3(-ROOM.x + 0.5 + 0.12 * (i % 2), 0.44, -2.1 - i * 0.68)
		_rod(self, 0.29, 0.88, at, Vector3.UP, tints[i], 28)
		for y: float in [-0.44, -0.15, 0.15, 0.44]:
			_rod(self, 0.3, 0.02, at + Vector3(0, y, 0), Vector3.UP, tints[i], 28)

	var jack := Node3D.new()
	jack.position = Vector3(3.6, 0, -2.7)
	jack.rotation.y = 0.5
	add_child(jack)
	_box(jack, Vector3(0.3, 0.12, 0.72), Vector3(0, 0.12, 0), _red)
	_rod(jack, 0.05, 0.08, Vector3(0, 0.23, -0.28), Vector3.UP, _dark, 16)
	_rod(jack, 0.016, 1.15, Vector3(0, 0.62, 0.62), Vector3(0, 1, 0.45), _chrome, 10)
	for x: float in [-0.17, 0.17]:
		for z: float in [-0.3, 0.3]:
			_rod(jack, 0.055, 0.05, Vector3(x, 0.055, z), Vector3.RIGHT, _dark, 14)
	for i in 4:
		var stand := Vector3(ROOM.x - 0.7, 0.16, -2.9 - i * 0.42)
		_rod(self, 0.02, 0.32, stand, Vector3.UP, _red, 8)
		_box(self, Vector3(0.24, 0.02, 0.24), stand - Vector3(0, 0.15, 0), _red)


# The name in dark letters with the light behind: red on one side, blue on the
# other, as in the logo.
func _build_neon() -> void:
	var view := SubViewport.new()
	view.size = NEON_SIZE
	view.transparent_bg = true
	view.render_target_update_mode = SubViewport.UPDATE_ONCE
	var sheet := Control.new()
	sheet.size = NEON_SIZE
	sheet.draw.connect(_paint_neon.bind(sheet))
	view.add_child(sheet)
	add_child(view)
	var tube := StandardMaterial3D.new()
	tube.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	tube.albedo_color = Color.BLACK
	tube.albedo_texture = view.get_texture()
	tube.emission_enabled = true
	tube.emission = Color.BLACK
	tube.emission_operator = BaseMaterial3D.EMISSION_OP_ADD
	tube.emission_texture = view.get_texture()
	tube.emission_energy_multiplier = 2.2
	var plane := QuadMesh.new()
	plane.size = Vector2(3.0, 0.75)
	var sign := MeshInstance3D.new()
	sign.mesh = plane
	sign.material_override = tube
	sign.position = NEON_AT
	sign.rotation.y = PI
	sign.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(sign)


func _paint_neon(on: Control) -> void:
	const TEXT := "DU CORRE"
	const POINTS := 236
	var font := Vao.font()
	var pen := Vector2((NEON_SIZE.x - Vao.width(TEXT, POINTS)) * 0.5, 244)
	for ring: Vector2 in [
		Vector2(60, 0.05), Vector2(44, 0.09), Vector2(32, 0.16), Vector2(20, 1.0)
	]:
		var x := pen.x
		for i in TEXT.length():
			var tone := NEON_RED.lerp(NEON_BLUE, smoothstep(0.25, 0.75, i / 7.0))
			tone.a = ring.y
			on.draw_string_outline(
				font,
				Vector2(x, pen.y),
				TEXT[i],
				HORIZONTAL_ALIGNMENT_LEFT,
				-1,
				POINTS,
				int(ring.x),
				tone
			)
			x += Vao.width(TEXT[i], POINTS)
	on.draw_string(font, pen, TEXT, HORIZONTAL_ALIGNMENT_LEFT, -1, POINTS, Color("07080b"))


func _light() -> void:
	# Each row of tubes is one strip of light, so the paint shows long soft
	# lines. One light per tube would cost three times as much.
	for side: float in [-1.0, 1.0]:
		var lamp := AreaLight3D.new()
		lamp.position = Vector3(side * TUBE_X, ROOM.y - 0.66, TUBE_Z[1])
		lamp.rotation.x = -PI * 0.5
		lamp.area_size = Vector2(0.24, 9.4)
		lamp.area_range = 9.0
		lamp.light_color = TUBE_COLOR
		lamp.light_energy = 7.0
		lamp.light_specular = 0.22
		lamp.shadow_enabled = true
		lamp.shadow_blur = 1.0
		add_child(lamp)
		_lights[lamp] = lamp.light_energy
	for spec: Array in [
		[NEON_AT + Vector3(1.1, 0, -0.6), NEON_RED, 0.9, 5.0],
		[NEON_AT + Vector3(-1.1, 0, -0.6), NEON_BLUE, 1.0, 5.0],
		[Vector3(0, 0.35, -ROOM.z + 0.3), STREET, 0.8, 3.6],
		[Vector3(-1.2, 1.5, -5.0), TUBE_COLOR, 0.55, 5.5],
	]:
		var fill := OmniLight3D.new()
		fill.position = spec[0]
		fill.light_color = spec[1]
		fill.light_energy = spec[2]
		fill.omni_range = spec[3]
		fill.light_specular = 0.2
		add_child(fill)
		if spec[1] == TUBE_COLOR:
			_lights[fill] = fill.light_energy
	var probe := ReflectionProbe.new()
	probe.size = Vector3(ROOM.x * 2, ROOM.y, ROOM.z * 2)
	probe.position.y = ROOM.y * 0.5
	probe.origin_offset.y = -0.6
	probe.interior = true
	probe.box_projection = true
	probe.ambient_mode = ReflectionProbe.AMBIENT_DISABLED
	probe.update_mode = ReflectionProbe.UPDATE_ALWAYS
	# The car is what reflects, not what is reflected.
	probe.cull_mask = 1 | FloorMirror.LAYER
	probe.max_distance = 30.0
	add_child(probe)
	_probe = probe
	_settle()


# One capture is all the room needs, but the very first came out broken in one garage
# out of ten, and everything that shines stayed black and white until the player left.
# Later ones never did. So it looks a few times before it keeps the picture.
func _settle() -> void:
	for _i in PROBE_FRAMES:
		await get_tree().process_frame
		if not is_inside_tree():
			return
	_probe.update_mode = ReflectionProbe.UPDATE_ONCE


func _concrete(is_floor: bool) -> ShaderMaterial:
	var out := ShaderMaterial.new()
	out.shader = CONCRETE
	out.set_shader_parameter("is_floor", is_floor)
	var maps := SurfaceTextures.new().load_all("pavement_02" if is_floor else "concrete_wall_004")
	out.set_shader_parameter("has_maps", not maps.is_empty())
	for key: StringName in maps:
		out.set_shader_parameter(key, maps[key])
	return out


static func _paint(color: Color, roughness: float, metallic: float) -> StandardMaterial3D:
	var out := StandardMaterial3D.new()
	out.albedo_color = color
	out.roughness = roughness
	out.metallic = metallic
	return out


static func _glow(color: Color, energy: float) -> StandardMaterial3D:
	var out := _paint(Color.BLACK, 1.0, 0.0)
	out.emission_enabled = true
	out.emission = color
	out.emission_energy_multiplier = energy
	return out


func _box(parent: Node3D, size: Vector3, at: Vector3, material: Material) -> MeshInstance3D:
	var mesh := BoxMesh.new()
	mesh.size = size
	return _place(parent, mesh, Transform3D(Basis.IDENTITY, at), material)


func _rod(
	parent: Node3D,
	radius: float,
	length: float,
	at: Vector3,
	way: Vector3,
	material: Material,
	sides: int
) -> void:
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = length
	mesh.radial_segments = sides
	mesh.rings = 1
	_place(parent, mesh, Transform3D(Basis(Quaternion(Vector3.UP, way.normalized())), at), material)


func _tyre(parent: Node3D, at: Vector3, axle: Vector3) -> void:
	var mesh := TorusMesh.new()
	mesh.inner_radius = 0.175
	mesh.outer_radius = 0.29
	mesh.rings = 28
	mesh.ring_segments = 10
	var basis := Basis(Quaternion(Vector3.UP, axle)).scaled_local(Vector3(1, 1.6, 1))
	_place(parent, mesh, Transform3D(basis, at), _rubber)


func _place(parent: Node3D, mesh: Mesh, at: Transform3D, material: Material) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.material_override = material
	node.transform = at
	parent.add_child(node)
	return node
