extends Node3D

const COLD := Color("c2ddff")
const WARM := Color("ffac58")
const RED := Color("ff1025")
const BLUE := Color("155aff")
var views := ["chase", "street", "shop", "near", "far", "junction"]
const ROAD_STATES := {"dry": 0.0, "damp": 0.45, "wet": 0.85}
var condition := "wet"
var switches := OS.get_cmdline_user_args()
var environment_settings := Environment.new()
var cache := ProjectSettings.globalize_path("res://../../generated/lab/")
var camera := Camera3D.new()
var road := ShaderMaterial.new()
var groups := {}
var rng := RandomNumberGenerator.new()
var source_positions := PackedVector3Array()
var source_colors := PackedVector3Array()
var traffic_centers := PackedVector2Array()
var flashers: Array[OmniLight3D] = []
var weather := GPUParticles3D.new()
var view := 0
var capturing := false
var tour: Tween

func material(color: Color, power := 0.0) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = color
	if power > 0:
		m.emission_enabled = true
		m.emission = color
		m.emission_energy_multiplier = power
	return m

func texture_file(id: String, channel: String) -> ImageTexture:
	var image := Image.load_from_file(cache + "materials/" + id + "_" + channel + "_2k.jpg")
	image.generate_mipmaps(channel == "nor_gl")
	return ImageTexture.create_from_image(image)

func masonry(id: String, scale_m: float) -> StandardMaterial3D:
	var m := material(Color("c6c7cd"))
	m.albedo_texture = texture_file(id,"diff")
	m.normal_enabled = true
	m.normal_texture = texture_file(id,"nor_gl")
	m.roughness_texture = texture_file(id,"rough")
	m.uv1_triplanar = true
	m.uv1_world_triplanar = true
	m.uv1_scale = Vector3.ONE / scale_m
	m.texture_filter = BaseMaterial3D.TEXTURE_FILTER_LINEAR_WITH_MIPMAPS_ANISOTROPIC
	return m

# Agrupar a geometria estática por material e por trecho permite descartar quarteirões.
func box(m: Material, x: float, y: float, z: float, w: float, h: float, d: float, basis := Basis.IDENTITY):
	var segment := floori(z / 32.0)
	if not groups.has(segment):
		groups[segment] = {}
	if not groups[segment].has(m):
		groups[segment][m] = []
	groups[segment][m].append(Transform3D(basis * Basis.from_scale(Vector3(w,h,d)), Vector3(x,y,z)))

func assemble():
	for batch in groups.values():
		for m in batch:
			var instances := MultiMesh.new()
			var cube := BoxMesh.new()
			cube.material = m
			instances.mesh = cube
			instances.transform_format = MultiMesh.TRANSFORM_3D
			instances.instance_count = batch[m].size()
			for i in instances.instance_count:
				instances.set_instance_transform(i,batch[m][i])
			var node := MultiMeshInstance3D.new()
			node.multimesh = instances
			add_child(node)
	groups.clear()

func light(at: Vector3, color: Color, power: float, radius: float) -> OmniLight3D:
	var lamp := OmniLight3D.new()
	lamp.position = at
	lamp.light_color = color
	lamp.light_energy = power
	lamp.omni_range = radius
	lamp.omni_attenuation = 1.42
	add_child(lamp)
	return lamp

func reflector(at: Vector3, color: Color, intensity: float):
	source_positions.append(at)
	var energy := color.srgb_to_linear()*intensity
	source_colors.append(Vector3(energy.r,energy.g,energy.b))

func environment():
	var env := environment_settings
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color("162234")
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color("8996aa")
	env.ambient_light_energy = .32
	env.tonemap_mode = Environment.TONE_MAPPER_ACES
	env.tonemap_exposure = 1.08
	env.glow_enabled = not switches.has("no-glow")
	env.glow_intensity = .44
	env.glow_hdr_threshold = 1.0
	env.ssao_enabled = not switches.has("no-ssao")
	env.ssr_enabled = false
	env.ssr_max_steps = 72
	env.fog_enabled = true
	env.fog_density = .005
	env.fog_light_color = Color("323846")
	env.volumetric_fog_enabled = not switches.has("no-volfog")
	env.volumetric_fog_density = .014
	env.volumetric_fog_length = 90
	env.volumetric_fog_ambient_inject = .12
	env.volumetric_fog_albedo = Color("8595ac")
	var world := WorldEnvironment.new()
	world.environment = env
	add_child(world)
	add_child(camera)
	camera.fov = 45
	camera.far = 300

# A bancada de desempenho ainda carrega esta cena sem os módulos V03.
func build_pavement(wall: StandardMaterial3D):
	for side in [-1,1]:
		box(road,side*27.,-.064,-30,40,.125,12)
	var pavement := masonry("pavement_02",2.12)
	for s in [-1,1]:
		for section in [[-12,24],[36,210]]:
			var start: int = section[0]
			var end: int = section[1]
			box(pavement,s*9,.07,-(start+end)*.5,4,.14,end-start)
			for k in range(start,end):
				box(wall,s*7.07,.09,-k-.5,.16,.18,.988)

func railings(iron: Material):
	# Gradil baixo no bordo esquerdo e balizadores da via.
	for j in range(-3,22):
		box(iron,-7.22,.62,-j,.068,.94,.068)
		for k in 5:
			box(iron,-7.22,.62,-j-k*.2,.026,.76,.026)
	for h in [.29,1.03]:
		box(iron,-7.22,h,-9.45,.06,.07,25.)

func lot_span(k: int) -> Vector2:
	return Vector2(k,12)

func pole_z(side: int, n: int) -> float:
	return -n*21. + (3. if side==1 else -6.)

func signal_offset() -> float:
	return 7.3

# A V04 reserva dois vãos. Outras cenas mantêm o térreo maciço.
func storefront(side: int, z: float) -> bool:
	return false

# As versões antigas conservam o percurso do gerador e os lotes de C1.
func custom_fronts(_side: int, _concrete: StandardMaterial3D) -> bool:
	return false

func use_avenue_probe() -> bool:
	return true

# A bancada V02 e as cenas até a V05 mantêm as luminárias e a malha originais.
func power_line(s: int, wall: Material, iron: Material, led: Material):
	for n in range(10):
		var z := pole_z(s,n)
		var step := (z - pole_z(s,n+1)) / 14.
		box(wall,s*7.48,4,z,.21,8,.21)
		box(iron,s*6,7.98,z,3,.105,.105)
		box(led,s*4.6,7.91,z,.93,.07,.31)
		var lamp := light(Vector3(s*4.6,7.64,z), COLD if n%4!=3 else WARM,9.,14.)
		lamp.shadow_enabled = n<2 and not switches.has("no-shadows")
		if n < 3:
			reflector(lamp.position, COLD, .59)
		for wire in 6:
			for j in 14:
				var phase := PI*(j+.5)/14.
				box(iron,s*(7.48+.055*wire),5.34+wire*.166-.64*sin(phase),z-step*(j+.5),.034,.034,step+.02,Basis(Vector3.RIGHT,-.144/step*cos(phase)))

func street():
	road.shader = preload("res://wet.gdshader")
	for key in {"diffuse_map":"diff", "rough_map":"rough", "bump_map":"nor_gl"}:
		road.set_shader_parameter(key,texture_file("asphalt_02",{"diffuse_map":"diff", "rough_map":"rough", "bump_map":"nor_gl"}[key]))
	var surface := PlaneMesh.new()
	surface.size = Vector2(14,236)
	surface.material = road
	var ground := MeshInstance3D.new()
	ground.mesh = surface
	ground.position.z = -100
	add_child(ground)
	if use_avenue_probe():
		var probe := ReflectionProbe.new()
		probe.position = Vector3(1.75,2.35,0)
		probe.size = Vector3(22,12,30)
		probe.box_projection = true
		add_child(probe)
	var wall := masonry("concrete_wall_004",2.)
	build_pavement(wall)
	var iron := material(Color("232934"))
	var dark := material(Color("111824"))
	var shutter := material(Color("48505a"))
	var frame := material(Color("878885"))
	var led := material(COLD,9.)
	var lit := [material(Color("ffd697"),1.4),material(COLD,.72),material(WARM,.46)]
	for s in [-1,1]:
		var sections := [] if custom_fronts(s,wall) else [[-12,24],[36,210]]
		for section in sections:
			var start: int = section[0]
			var end: int = section[1]
			for k in range(start,end-10,12):
				var floors := rng.randi_range(4,19)
				var edge: float = s*(11.+rng.randf_range(0,.55))
				var lot := lot_span(k)
				var center := -lot.x - lot.y*.5
				var raised := storefront(s,-lot.x-2.) or storefront(s,-lot.x-lot.y+2.)
				var base := 3.23 if raised else 0.
				box(wall,edge+s*6,1.5*floors+base*.5,center,12,3*floors-base,lot.y-.02)
				for floor_id in range(1,floors):
					var height := 3.*floor_id+.54
					box(frame,edge-s*.14,height,center,.35,.13,lot.y)
					for j in 5:
						var z := -lot.x-1.2-j*2.4
						var pane: Material = lit[rng.randi_range(0,2)] if rng.randf()<.19 else dark
						# Manter a sequência de sorteios fora das esquinas.
						if (j+1)*2.4 > lot.y:
							continue
						box(pane,edge-s*.05,height+1.31,z,.12,1.68,1.55)
						box(iron,edge-s*.15,height+1.31,z,.075,1.7,.062)
						if j%3==0:
							box(wall,edge-s*.39,height+.4,z,.8,.73,1.95)
				for j in int(lot.y/4):
					var z := -lot.x-2.-j*4.
					if storefront(s,z):
						continue
					if raised:
						box(wall,edge+s*6,base*.5,z,11.998,base,3.998)
					box(iron,edge-s*.12,1.54,z,.32,2.92,3.85)
					for slat in 29:
						box(shutter,edge-s*.29,.24+slat*.096,z,.07,.087,3.72)
					box(wall,edge-s*.54,3.21,z,1.12,.22,4)
		power_line(s,wall,iron,led)
		var offset := signal_offset()
		box(iron,offset*s,2.95,-23.8,.14,5.9,.14)
		box(iron,(offset+2.4)*.5*s,5.85,-23.8,offset-2.25,.1,.1)
		box(dark,2.44*s,5.26,-23.8,.46,1.16,.28)
		var lens := CylinderMesh.new()
		lens.top_radius = .15
		lens.bottom_radius = .15
		lens.height = .1
		lens.material = material(Color("00ffac"),6.)
		var signal_lens := MeshInstance3D.new()
		signal_lens.mesh = lens
		signal_lens.rotation.x = PI/2
		signal_lens.position = Vector3(2.44*s,4.92,-23.62)
		add_child(signal_lens)
		reflector(signal_lens.position,Color("00ffac"),.48)
		light(signal_lens.position+Vector3.BACK*.2,Color("00ffaa"),1.5,6.5)
	railings(iron)
	for z in [-4.,-12.,-20.,-42.,-50.,-58.]:
		for x in [-3.5,0.,3.5]:
			box(frame,x,.015,z,.115,.03,.082)
	shop(iron,frame)

func shop(iron: Material,frame: Material):
	var tile := material(Color("772522"))
	var bakery := material(Color("ffcf8c"),1.65)
	box(tile,10.32,2,-11,1.1,4,6.5)
	box(iron,9.75,1.64,-11,.13,2.89,6.2)
	box(tile,9.45,.45,-11,.8,.68,6.18)
	var bun := SphereMesh.new()
	bun.radial_segments = 10
	bun.rings = 5
	bun.material = material(Color("e39740"),.28)
	var rolls := MultiMesh.new()
	rolls.transform_format = MultiMesh.TRANSFORM_3D
	rolls.use_colors = true
	rolls.mesh = bun
	rolls.instance_count = 180
	var bread := MultiMeshInstance3D.new()
	bread.multimesh = rolls
	add_child(bread)
	for j in 3:
		var y := .83+j*.42
		box(frame,9.48,y,-11,.67,.045,6.16)
		box(bakery,9.21,y+.36,-11,.05,.035,6.12)
		for k in 60:
			var size := Vector3(.28,.05,.124)*rng.randf_range(.82,1.07)
			var p := Vector3(9.32+.245*(k%2),y+.073,-13.86+floori(k/2.)*.196)
			rolls.set_instance_transform(j*60+k,Transform3D(Basis(Vector3.UP,rng.randf_range(-.32,.32)).scaled_local(size),p))
			rolls.set_instance_color(j*60+k,Color.WHITE*rng.randf_range(.46,1.))
	for z in [-9.5,-12.5]:
		box(bakery,9.25,2.66,z,.18,.055,2.1)
		box(frame,8.42,.88,z,.68,.055,.68)
		box(iron,8.42,.51,z,.075,.75,.075)
		box(iron,8.42,.17,z,.46,.06,.46)
		for side in [-1,1]:
			box(tile,8.42,.6,z+side*.61,.39,.055,.4)
			box(tile,8.42,.81,z+side*.8,.39,.44,.05)
			for dx in [-.15,.15]:
				for dz in [-.15,.15]:
					box(tile,8.42+dx,.37,z+side*.61+dz,.04,.46,.04)
	var pane := material(Color(.36,.52,.62,.17))
	pane.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	pane.roughness = .1
	box(pane,9.11,1.44,-11,.025,1.25,6.1)
	for i in 7:
		box(iron,9.09,1.6,-14+i,.085,2.9,.055)
	for i in 28:
		var m := tile if i%2 else frame
		box(m,9.1,3.03,-14.375+i*.25,1.82,.11,.25,Basis(Vector3.BACK,.22))
		box(m,8.22,2.76,-14.375+i*.25,.09,.26,.25)
	var sign_label := Label3D.new()
	sign_label.text = "PADARIA"
	sign_label.font_size = 108
	sign_label.pixel_size = .008
	sign_label.modulate = Color(3.,1.7,.75)
	sign_label.position = Vector3(9.58,3.62,-11)
	sign_label.rotation.y = -PI/2
	add_child(sign_label)
	for z in [-9.3,-12.7]:
		light(Vector3(8.94,2.28,z),WARM,3.2,6.)
		reflector(Vector3(8.94,2.28,z),WARM,.44)

func branch(a: Vector3,b: Vector3,diameter: float,m: Material):
	var trunk := CylinderMesh.new()
	trunk.radial_segments = 7
	trunk.rings = 1
	trunk.height = a.distance_to(b)
	trunk.bottom_radius = diameter*.5
	trunk.top_radius = diameter*.29
	trunk.material = m
	var part := MeshInstance3D.new()
	part.mesh = trunk
	part.position = (a+b)*.5
	part.basis = Basis(Quaternion(Vector3.UP,(b-a).normalized()))
	add_child(part)

func tree_origins() -> Array:
	return [Vector3(-8,0,-5),Vector3(-8,0,-16),Vector3(8,0,-19),Vector3(-8,0,-40),Vector3(8,0,-43),Vector3(8,0,-62)]

func trees():
	var bark := material(Color("392d24"))
	var green := material(Color("324627"))
	green.cull_mode = BaseMaterial3D.CULL_DISABLED
	var leaf := SurfaceTool.new()
	leaf.begin(Mesh.PRIMITIVE_TRIANGLES)
	for v in [Vector3(0,0,-1),Vector3(-.45,0,0),Vector3(0,.14,1),Vector3(0,.14,1),Vector3(.45,0,0),Vector3(0,0,-1)]:
		leaf.add_vertex(v)
	leaf.generate_normals()
	leaf.set_material(green)
	var foliage := leaf.commit()
	for origin in tree_origins():
		var fork: Vector3 = origin+Vector3(.12,3.25,.1)
		branch(origin,fork,.49,bark)
		var canopy := MultiMesh.new()
		canopy.transform_format = MultiMesh.TRANSFORM_3D
		canopy.use_colors = true
		canopy.mesh = foliage
		canopy.instance_count = 18000
		for j in 12:
			var top := fork + Vector3(cos(j*2.4)*1.77,rng.randf_range(1.7,4.5),sin(j*2.4)*2.45)
			var elbow := fork.lerp(top,.54)+Vector3(.16,-.26,.08)
			branch(fork,elbow,.175,bark)
			branch(elbow,top,.103,bark)
			for k in 1500:
				var point := top+Vector3(rng.randfn(0,.87),rng.randfn(0,.72),rng.randfn(0,.93))
				var basis := Basis.from_euler(Vector3(rng.randf()*PI,rng.randf()*TAU,rng.randf()*PI))
				canopy.set_instance_transform(j*1500+k,Transform3D(basis.scaled(Vector3.ONE*rng.randf_range(.08,.19)),point))
				canopy.set_instance_color(j*1500+k,Color.WHITE*rng.randf_range(.42,1.))
		var tree := MultiMeshInstance3D.new()
		tree.multimesh = canopy
		add_child(tree)

func flasher_lens(m: StandardMaterial3D, side: int):
	box(m,5.2,1.54,-30+side*.34,.3,.13,.64)

func vehicles():
	var file := GLTFDocument.new()
	var state := GLTFState.new()
	if file.append_from_file(cache+"hatch.glb",state)!=OK:
		get_tree().quit(1)
		return
	var model := file.generate_scene(state)
	for node in model.find_children("*","MeshInstance3D",true,false):
		var m: StandardMaterial3D = node.mesh.surface_get_material(0)
		match node.name:
			"pintura","pinturaDet":
				m.albedo_color = Color("959fad")
				m.metallic = .46
				m.roughness = .24
				m.clearcoat_enabled = true
				m.clearcoat = .9
			"lanterna","brake":
				m.emission_enabled = true
				m.emission = RED
				m.emission_energy_multiplier = 1.48
			"vidroEscuro":
				m.albedo_color = Color("0a1622")
				m.roughness = .12
	for pos in [Vector3(-1.75,0,-16),Vector3(1.75,0,-54),Vector3(-4.9,0,-73),Vector3(5.2,0,-30)]:
		if switches.has("no-traffic"):
			break
		var other := model.duplicate()
		other.position = pos
		other.rotation.y = PI*.5 if pos.x<5 else PI
		add_child(other)
		traffic_centers.append(Vector2(pos.x,pos.z))
	model.position.x = 1.75
	model.rotation.y = PI*.5
	add_child(model)
	var plate := Label3D.new()
	plate.text = "DU CORRE"
	plate.position = Vector3(1.75,.36,1.977)
	plate.font_size = 72
	plate.pixel_size = .00084
	add_child(plate)
	for side in [-1,1]:
		if not switches.has("no-traffic"):
			var color := BLUE if side>0 else RED
			var m := material(color,11.)
			flasher_lens(m,side)
			flashers.append(light(Vector3(5.18+side*.59,1.79,-30+side*.54),color,14.,9.))
		light(Vector3(1.75+side*.65,.88,2.12),RED,.08,1.36)
		reflector(Vector3(1.75+side*.65,.88,1.92),RED,.24)
		var head := SpotLight3D.new()
		head.position = Vector3(1.75+side*.65,.66,-2.04)
		head.rotation.x = -.1
		head.spot_range = 27
		head.spot_angle = 29
		head.light_color = COLD
		head.light_energy = 9
		add_child(head)

func rain():
	var drop := BoxMesh.new()
	drop.size = Vector3(.002,.085,.002)
	var m := material(Color(.66,.78,1.,.15))
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	drop.material = m
	var motion := ParticleProcessMaterial.new()
	motion.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	motion.emission_box_extents = Vector3(11,.1,16)
	motion.direction = Vector3(.06,-1.,0)
	motion.spread = 3.
	motion.initial_velocity_min = 8
	motion.initial_velocity_max = 10
	weather.process_material = motion
	weather.draw_pass_1 = drop
	weather.amount = 4800
	weather.position = Vector3(0,9,-7)
	weather.preprocess = 1.
	weather.visibility_aabb = AABB(Vector3(-14,-18,-18),Vector3(28,22,36))
	add_child(weather)

func pose(index: int):
	var poses := [Vector3(1.75,2.38,7.18),Vector3(-2.,1.21,5.25),Vector3(2.,1.7,-4),
		Vector3(3.5,1.85,6.8), Vector3(3.5,1.85,6.8), Vector3(1.,18.,-25.)]
	var targets := [Vector3(1.75,1.2,-3.5),Vector3(1.75,1.,-.8),Vector3(9.,1.85,-12),
		Vector3(3.5,0.,3.8), Vector3(3.5,0.,-23.2), Vector3(0.,0.,-30.)]
	camera.position = poses[index]
	camera.look_at(targets[index])

func set_view(index: int):
	if tour:
		tour.kill()
	view = index
	pose(index)

func surface_wetness(state: String) -> float:
	return 0. if switches.has("dry-floor") else ROAD_STATES[state]

func set_surface(state: String):
	condition = state
	weather.emitting = state == "wet" and not switches.has("no-drops")
	weather.visible = weather.emitting
	road.set_shader_parameter("wetness", surface_wetness(state))

func capture_series():
	for i in 36:
		await RenderingServer.frame_post_draw
	save_capture()

func _ready():
	rng.seed = 34
	var args := switches
	capturing = args.has("capture")
	if capturing:
		get_window().content_scale_mode = Window.CONTENT_SCALE_MODE_VIEWPORT
		get_window().content_scale_size = Vector2i(1920,1080)
	environment()
	street()
	preload("res://drainage.gd").new().build(self)
	vehicles()
	for lamp in flashers:
		reflector(lamp.position,lamp.light_color,1.4)
	# Manter as duas posições finais do vetor de reflexos, mesmo sem giroflex.
	if switches.has("no-traffic"):
		for i in 2:
			reflector(Vector3(0,1,0),Color.BLACK,0.)
	assert(source_positions.size() == 14)
	road.set_shader_parameter("sources",source_positions)
	road.set_shader_parameter("radiance",source_colors)
	if not switches.has("no-trees"):
		trees()
	rain()
	assemble()
	set_surface(args[1] if args.size() > 1 and args[1] in ROAD_STATES else "wet")
	environment_settings.ssr_enabled = args.has("ssr")
	set_view(views.find(args[0]) if args.size() and args[0] in views else 0)
	if capturing:
		weather.speed_scale = 0.
		await capture_series()
		get_tree().quit()
	else:
		if args.has("smoke"):
			call_deferred("smoke_test")
		start_flashers()

func start_flashers():
	for index in flashers.size():
		var blink := create_tween().set_loops()
		var name_id := "pulse_b" if index else "pulse_a"
		road.set_shader_parameter(name_id,1.)
		var param := "shader_parameter/" + name_id
		blink.tween_property(flashers[index],"light_energy",.2 if index else 23.,.18)
		blink.parallel().tween_property(road,param,.02 if index else 1.6,.18)
		blink.tween_property(flashers[index],"light_energy",23. if index else .2,.18)
		blink.parallel().tween_property(road,param,1.6 if index else .02,.18)

func is_canopy(node: Node) -> bool:
	return node is MultiMeshInstance3D and node.multimesh.instance_count == 18000

func smoke_test():
	assert(environment_settings.ssao_enabled == not switches.has("no-ssao"))
	assert(environment_settings.glow_enabled == not switches.has("no-glow"))
	assert(environment_settings.volumetric_fog_enabled == not switches.has("no-volfog"))
	assert(flashers.size() == (0 if switches.has("no-traffic") else 2))
	var shadows := 0
	var crowns := 0
	for node in get_children():
		if node is Light3D and node.shadow_enabled:
			shadows += 1
		if is_canopy(node):
			crowns += 1
	assert(shadows == (0 if switches.has("no-shadows") else 4))
	assert(crowns == (0 if switches.has("no-trees") else 6))
	var start := camera.position
	for key in range(KEY_1 + views.size() - 1, KEY_1 - 1, -1) + [KEY_R,KEY_U,KEY_R,KEY_S,KEY_S,KEY_SPACE]:
		var event := InputEventKey.new()
		event.keycode = key
		event.pressed = true
		_unhandled_key_input(event)
		await get_tree().process_frame
		if key >= KEY_1 and key < KEY_1 + views.size():
			assert(view == key - KEY_1)
		if key == KEY_R or key == KEY_U:
			assert(weather.emitting == (condition == "wet" and not switches.has("no-drops")))
			assert(is_equal_approx(road.get_shader_parameter("wetness"), surface_wetness(condition)))
			if key == KEY_U:
				assert(condition == "damp")
		if key == KEY_SPACE:
			assert(not environment_settings.ssr_enabled and condition == "wet")
	await get_tree().create_timer(.8).timeout
	assert(camera.position.distance_to(start) > .01)
	await tour.finished
	assert(camera.position.is_equal_approx(start))
	print("OK: ", views.size(), " vistas, piso seco, úmido, chuva, SSR e passeio")
	get_tree().quit()

func valid_frame(_image: Image) -> bool:
	return true

func save_capture(folder := "", tag := ""):
	var frame := get_viewport().get_texture().get_image()
	var suffix := "" if condition == "wet" else "-" + condition
	if environment_settings.ssr_enabled:
		suffix += "-ssr"
	var path: String = cache+folder+views[view]+tag+suffix+(".png" if capturing else "-manual.png")
	if not valid_frame(frame):
		push_error("Imagem saturada ou escura demais em "+path)
		return
	if frame.save_png(path) != OK:
		push_error("Falha ao gravar a imagem.")
	print("Captura ",path," ",frame.get_size())

func _unhandled_key_input(event: InputEvent):
	if capturing or not event.is_pressed() or event.is_echo():
		return
	match event.keycode:
		KEY_ESCAPE: get_tree().quit()
		KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9:
			if event.keycode - KEY_1 < views.size():
				set_view(event.keycode-KEY_1)
		KEY_F:
			get_window().mode = Window.MODE_WINDOWED if get_window().mode == Window.MODE_FULLSCREEN else Window.MODE_FULLSCREEN
		KEY_R: set_surface("dry" if condition == "wet" else "wet")
		KEY_U: set_surface("damp")
		KEY_S: environment_settings.ssr_enabled = not environment_settings.ssr_enabled
		KEY_F12: save_capture()
		KEY_SPACE:
			set_view(0)
			tour = create_tween()
			tour.tween_property(camera,"position",Vector3(-1.4,3.25,8.6),4.).set_trans(Tween.TRANS_SINE)
			tour.parallel().tween_property(camera,"rotation:y",-.36,4.).set_trans(Tween.TRANS_SINE)
			tour.tween_property(camera,"position",Vector3(1.75,2.38,7.18),1.).set_trans(Tween.TRANS_SINE)
			tour.parallel().tween_property(camera,"rotation:y",0.,1.).set_trans(Tween.TRANS_SINE)
