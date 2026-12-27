# Where the cars of the loading reel run: a wet avenue at night, or a tunnel. It is only
# as long as the longest shot, and every shot starts at the same place.
extends Node3D

const FACADE := preload("res://loading/facade.gdshader")
const ROAD := preload("res://loading/road.gdshader")
const FRONT_M := 520.0
const BACK_M := 130.0
const HALF_ROAD := 8.0
const LAMP_EVERY := 24.0
const LED := Color(0.80, 0.90, 1.0)
const SODIUM := Color(1.0, 0.62, 0.28)
## Red from one side and blue from the other: the light of art/brand/DESIGN.md.
const RED := Color("ff1f3d")
const BLUE := Color("2a6bff")

var avenue := Node3D.new()
var tunnel := Node3D.new()
var _dice := RandomNumberGenerator.new()


func _ready() -> void:
	_dice.seed = 525
	add_child(avenue)
	add_child(tunnel)
	_build_air()
	_build_road()
	_build_blocks()
	_build_lamps()
	_build_skyline()
	_build_tunnel()
	go_under(false)


func go_under(on: bool) -> void:
	avenue.visible = not on
	tunnel.visible = on


func _build_air() -> void:
	var sky_look := ProceduralSkyMaterial.new()
	sky_look.sky_top_color = Color(0.006, 0.009, 0.022)
	sky_look.sky_horizon_color = Color(0.10, 0.085, 0.13)
	sky_look.ground_horizon_color = Color(0.05, 0.05, 0.07)
	sky_look.ground_bottom_color = Color(0.01, 0.01, 0.014)
	sky_look.sky_curve = 0.09
	var air := Environment.new()
	air.background_mode = Environment.BG_SKY
	air.sky = Sky.new()
	air.sky.sky_material = sky_look
	air.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	air.ambient_light_color = Color("8c9bbd")
	air.ambient_light_energy = 0.16
	air.tonemap_mode = Environment.TONE_MAPPER_ACES
	air.tonemap_exposure = 1.15
	air.ssr_enabled = true
	air.ssr_max_steps = 32
	air.ssr_depth_tolerance = 1.0
	air.ssao_enabled = true
	air.ssao_intensity = 2.0
	air.glow_enabled = true
	air.glow_intensity = 0.6
	air.glow_strength = 0.9
	air.glow_hdr_threshold = 1.0
	air.fog_enabled = true
	air.fog_light_color = Color("2b3050")
	air.fog_density = 0.0042
	air.fog_sky_affect = 0.5
	air.adjustment_enabled = true
	air.adjustment_contrast = 1.1
	air.adjustment_saturation = 1.18
	var world := WorldEnvironment.new()
	world.environment = air
	add_child(world)


func _build_road() -> void:
	var plane := PlaneMesh.new()
	plane.size = Vector2(26.0, FRONT_M + BACK_M)
	var skin := ShaderMaterial.new()
	skin.shader = ROAD
	plane.material = skin
	var ground := MeshInstance3D.new()
	ground.mesh = plane
	# Out of reach of the lamps that follow each car (reel_car.gd).
	ground.layers = 2
	ground.position.z = (BACK_M - FRONT_M) * 0.5
	ground.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(ground)
	for side: float in [-1.0, 1.0]:
		_box(
			avenue,
			Vector3(side * (HALF_ROAD + 0.1), 0.06, (BACK_M - FRONT_M) * 0.5),
			Vector3(0.2, 0.16, FRONT_M + BACK_M),
			_paint(Color(0.2, 0.2, 0.21), 0.6)
		)


func _build_blocks() -> void:
	var spots: Array[Transform3D] = []
	for side: float in [-1.0, 1.0]:
		var z := BACK_M
		while z > -FRONT_M:
			var wide := _dice.randf_range(13.0, 27.0)
			var high := _dice.randf_range(14.0, 40.0)
			if _dice.randf() < 0.4:
				high = _dice.randf_range(45.0, 95.0)
			var back := _dice.randf_range(0.0, 2.5)
			var middle := Vector3(side * (12.6 + back + 9.0), high * 0.5, z - wide * 0.5)
			spots.append(Transform3D(Basis.from_scale(Vector3(18.0, high, wide - 0.4)), middle))
			z -= wide
	var crowd := MultiMesh.new()
	crowd.transform_format = MultiMesh.TRANSFORM_3D
	crowd.use_custom_data = true
	crowd.mesh = BoxMesh.new()
	crowd.instance_count = spots.size()
	for i in spots.size():
		crowd.set_instance_transform(i, spots[i])
		crowd.set_instance_custom_data(i, Color(_dice.randf(), 0, 0, 0))
	var skin := ShaderMaterial.new()
	skin.shader = FACADE
	var node := MultiMeshInstance3D.new()
	node.multimesh = crowd
	node.material_override = skin
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	avenue.add_child(node)


func _build_lamps() -> void:
	var steel := _paint(Color(0.08, 0.085, 0.09), 0.5)
	var glow := _glow(LED, 9.0)
	var hot := _glow(SODIUM, 8.0)
	var z := BACK_M - 10.0
	var count := 0
	while z > -FRONT_M:
		for side: float in [-1.0, 1.0]:
			var warm := count % 5 == 3
			var x := side * (HALF_ROAD + 0.9)
			_box(avenue, Vector3(x, 4.2, z), Vector3(0.14, 8.4, 0.14), steel)
			_box(avenue, Vector3(x - side * 1.2, 8.35, z), Vector3(2.5, 0.09, 0.12), steel)
			var head := Vector3(x - side * 2.4, 8.28, z)
			_box(avenue, head, Vector3(0.95, 0.07, 0.34), hot if warm else glow)
			if z < 70.0 and z > -230.0:
				var lamp := SpotLight3D.new()
				lamp.position = head + Vector3.DOWN * 0.1
				lamp.rotation.x = -PI * 0.5
				lamp.spot_range = 16.0
				lamp.spot_angle = 66.0
				lamp.spot_attenuation = 0.8
				lamp.light_energy = 9.0
				lamp.light_specular = 1.4
				lamp.light_color = SODIUM if warm else LED
				avenue.add_child(lamp)
			count += 1
		z -= LAMP_EVERY
	# Signs that hang from the walls, and what they throw on the road.
	var hues: Array[Color] = [
		Color("ff2a9a"), Color("18d8ff"), Color("ffae3a"), Color("8a38ff"), RED, BLUE
	]
	for i in 34:
		var side := -1.0 if i % 2 == 0 else 1.0
		var at := Vector3(
			side * 11.7, _dice.randf_range(4.8, 9.5), 60.0 - i * 13.5 + _dice.randf_range(-3, 3)
		)
		var hue := hues[_dice.randi() % hues.size()]
		_box(avenue, at, Vector3(1.5, _dice.randf_range(1.0, 3.6), 0.22), _glow(hue, 2.6))
		if at.z > -190.0:
			var spill := OmniLight3D.new()
			spill.position = at - Vector3(side * 1.6, 1.2, 0.0)
			spill.omni_range = 11.0
			spill.light_energy = 3.2
			spill.light_color = hue
			avenue.add_child(spill)


# What tells the Paulista from far away: the lit towers of the antennas on the roofs.
func _build_skyline() -> void:
	for spec: Array in [
		[-46.0, 66.0, 74.0, Color("ff3b30")],
		[8.0, 84.0, 92.0, Color("2f7bff")],
		[58.0, 58.0, 66.0, Color("ffd9a0")],
	]:
		var at := Vector3(spec[0], 0.0, -FRONT_M - 60.0)
		var roof: float = spec[1]
		var high: float = spec[2]
		_box(
			avenue,
			at + Vector3.UP * roof * 0.5,
			Vector3(34, roof, 24),
			_paint(Color(0.05, 0.055, 0.07), 0.9)
		)
		_tower(at + Vector3.UP * roof, high, spec[3])


func _tower(foot: Vector3, high: float, hue: Color) -> void:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var floors := 14
	var bar := BoxMesh.new()
	for i in floors:
		var low := float(i) / floors
		var top := float(i + 1) / floors
		var wide := lerpf(11.0, 1.2, pow(low, 0.6))
		var thin := lerpf(11.0, 1.2, pow(top, 0.6))
		for corner in 4:
			var a := Vector2.from_angle(PI * 0.25 + corner * PI * 0.5) * 0.7071
			var b := Vector2.from_angle(PI * 0.25 + (corner + 1) * PI * 0.5) * 0.7071
			var p := Vector3(a.x * wide, low * high, a.y * wide)
			var q := Vector3(a.x * thin, top * high, a.y * thin)
			var r := Vector3(b.x * thin, top * high, b.y * thin)
			for pair: Array in [[p, q], [p, r], [q, r]]:
				tool.append_from(bar, 0, _beam(pair[0], pair[1], 0.42))
	var node := MeshInstance3D.new()
	node.mesh = tool.commit()
	node.material_override = _glow(hue, 3.2)
	node.position = foot
	avenue.add_child(node)


func _build_tunnel() -> void:
	var long := FRONT_M + BACK_M
	var middle := (BACK_M - FRONT_M) * 0.5
	var tile := _paint(Color(0.30, 0.31, 0.33), 0.22)
	var dark := _paint(Color(0.05, 0.052, 0.058), 0.7)
	for side: float in [-1.0, 1.0]:
		_box(tunnel, Vector3(side * 8.0, 2.0, middle), Vector3(0.4, 4.0, long), tile)
		_box(
			tunnel,
			Vector3(side * 7.7, 0.45, middle),
			Vector3(0.5, 0.9, long),
			_paint(Color(0.62, 0.5, 0.08), 0.5)
		)
	_box(tunnel, Vector3(0, 5.4, middle), Vector3(17.0, 0.4, long), dark)
	for side: float in [-1.0, 1.0]:
		_box(tunnel, Vector3(side * 7.2, 4.7, middle), Vector3(2.4, 1.6, long), dark)
	var tube := _glow(Color(0.86, 0.93, 1.0), 5.0)
	var amber := _glow(SODIUM, 4.0)
	var z := BACK_M
	var count := 0
	while z > -FRONT_M:
		for x: float in [-4.4, 4.4]:
			_box(tunnel, Vector3(x, 5.12, z), Vector3(0.34, 0.07, 3.4), tube)
		if count % 3 == 0:
			for side: float in [-1.0, 1.0]:
				_box(tunnel, Vector3(side * 7.77, 2.9, z), Vector3(0.05, 0.12, 1.6), amber)
		if z < 40.0 and z > -190.0 and count % 2 == 0:
			for x: float in [-4.4, 4.4]:
				var lamp := OmniLight3D.new()
				lamp.position = Vector3(x, 4.8, z)
				lamp.omni_range = 11.0
				lamp.light_energy = 2.6
				lamp.light_specular = 1.6
				lamp.light_color = Color(0.86, 0.93, 1.0)
				tunnel.add_child(lamp)
		count += 1
		z -= 6.0


static func _beam(from: Vector3, to: Vector3, wide: float) -> Transform3D:
	var way := to - from
	var up := Vector3.RIGHT if absf(way.normalized().y) > 0.95 else Vector3.UP
	var turn := Basis.looking_at(way, up)
	return Transform3D(
		turn * Basis.from_scale(Vector3(wide, wide, way.length())), (from + to) * 0.5
	)


static func _box(holder: Node3D, at: Vector3, size: Vector3, skin: Material) -> MeshInstance3D:
	var mesh := BoxMesh.new()
	mesh.size = size
	mesh.material = skin
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.position = at
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	holder.add_child(node)
	return node


static func _paint(color: Color, rough: float, metal := 0.0) -> StandardMaterial3D:
	var skin := StandardMaterial3D.new()
	skin.albedo_color = color
	skin.roughness = rough
	skin.metallic = metal
	return skin


static func _glow(color: Color, power: float) -> StandardMaterial3D:
	var skin := _paint(Color.BLACK, 0.6)
	skin.emission_enabled = true
	skin.emission = color
	skin.emission_energy_multiplier = power
	return skin
