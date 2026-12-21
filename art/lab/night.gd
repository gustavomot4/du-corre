extends "res://streetscape.gd"

const NIGHT_DIR := "rounds/V07/"
const SCHEMES := ["led","sodium","mixed"]
const NIGHT_VIEWS := {
	"driver": [Vector3(1.44,1.35,-2.42),Vector3(.63,1.72,-21.)],
	"walker": [Vector3(1.03,1.35,-17.42),Vector3(.32,1.14,-21.)],
	"patrol": [Vector3(.95,1.16,-24.26),Vector3(5.37,1.36,-30.)],
	"turn": [Vector3(1.04,1.55,-16.55),Vector3(7.93,1.18,-22.86)],
	"drizzle": [Vector3(-3.83,2.47,-2.31),Vector3(-5.36,6.6,-7.65)],
	"graphite": [Vector3(-4.88,1.12,-11.87),Vector3(-1.37,1.14,-16.3)],
	"zebra": [Vector3(5.01,1.11,-19.22),Vector3(.33,1.28,-21.45)],
	"reflection": [Vector3(.35,.46,-23.47),Vector3(5.16,.76,-29.81)]
}
var lamps := preload("res://night_lamps.gd").new()
var traffic := preload("res://night_traffic.gd").new()
var walker := preload("res://walker.gd").new()
var setting := "mixed"
var patrol_on := true
var bakery_on := true
var steady := false
var night_index := -1
var rig_ready := false
var phase_time := 0.
var night_walk := false


func measurements_dir() -> String:
	return NIGHT_DIR


func lamp_lens(side: int, index: int, fallback: Material) -> Material:
	return lamps.lens(self,side,index,fallback)


func flasher_lens(_m: StandardMaterial3D, _side: int):
	# A barra com suportes e lentes é filha da viatura nesta versão.
	pass


func vehicles():
	super.vehicles()
	traffic.build(self)


func rain():
	super.rain()
	weather.amount = 9200
	weather.use_fixed_seed = true
	weather.seed = 706
	weather.draw_pass_1.size = Vector3(.0026,.069,.0026)


func _signals():
	# As lentes superiores ficam apagadas. Os anteparos preservam o contorno
	# do foco verde quando há uma luminária na direção da caixa.
	var shell := material(Color("19252b"))
	var opaque := material(Color("291d1c"))
	for side in [-1,1]:
		var x: float = 2.44*side
		for i in 3:
			var y := 4.92+.34*i
			box(shell,x,y+.159,-23.529,.344,.025,.271)
			for s in [-1,1]:
				box(shell,x+.163*s,y+.071,-23.548,.016,.151,.212)
			if i:
				var node := MeshInstance3D.new()
				var disc := CylinderMesh.new()
				disc.top_radius=.143
				disc.bottom_radius=.143
				disc.height=.055
				disc.material=opaque
				node.mesh=disc
				node.rotation.x=PI/2
				node.position=Vector3(x,y,-23.64)
				add_child(node)


func assemble():
	_signals()
	super.assemble()
	walker.build(self)
	lamps.build(self)
	rig_ready = true
	set_day(day)
	# A revisão começa pela rua sem padaria nem viatura.
	if capturing and switches.has("review"):
		configure("led",false,false)
	else:
		configure(setting,bakery_on,patrol_on)


func _ready():
	for id in SCHEMES:
		if switches.has("lamps-"+id):
			setting=id
	patrol_on=not switches.has("no-patrol")
	bakery_on=not switches.has("unlit")
	steady=switches.has("steady")
	super._ready()
	if not capturing and not switches.is_empty() and switches[0] in NIGHT_VIEWS:
		inspect_night(NIGHT_VIEWS.keys().find(switches[0]))


func _rain_light():
	var points := PackedVector3Array()
	var colors := PackedVector3Array()
	for item in lamps.fixtures:
		points.append(item.at)
		var tint: Color = item.light.light_color.srgb_to_linear()
		colors.append(Vector3(tint.r,tint.g,tint.b)*item.light.light_energy/9.)
	var drops: ShaderMaterial = weather.draw_pass_1.material
	drops.set_shader_parameter("lamps",points)
	drops.set_shader_parameter("hues",colors)
	drops.set_shader_parameter("drizzle",not day)


func set_gray(enabled: bool):
	super.set_gray(enabled)
	if not day:
		environment_settings.adjustment_enabled=true
		environment_settings.adjustment_saturation=0. if gray else 1.09


func set_day(enabled: bool):
	super.set_day(enabled)
	if not rig_ready:
		return
	var env := environment_settings
	env.adjustment_contrast=1. if day else 1.045
	env.glow_intensity=.44 if day else .51
	env.glow_hdr_threshold=1. if day else 1.14
	env.ssao_intensity=2. if day else 2.36
	env.ssao_radius=1. if day else .83
	if not day:
		horizon.sky_top_color=Color("050e20")
		horizon.sky_horizon_color=Color("495573")
		horizon.ground_horizon_color=horizon.sky_horizon_color
		env.ambient_light_color=Color("839dc9")
		env.ambient_light_energy=.297
		env.fog_light_color=Color("293b57")
		env.fog_density=.0041
		env.volumetric_fog_density=.0105
		env.volumetric_fog_albedo=Color("91a7c4")
		env.volumetric_fog_ambient_inject=.095
		sun.light_color=Color("a2bcf0")
		sun.light_energy=.059
		for light_node in get_children():
			if light_node is SpotLight3D and light_node!=traffic.bounce:
				light_node.light_energy=7.35
				light_node.light_volumetric_fog_energy=.13
	else:
		env.volumetric_fog_albedo=Color("8595ac")
		env.volumetric_fog_ambient_inject=.12
		for light_node in get_children():
			if light_node is SpotLight3D and light_node!=traffic.bounce:
				light_node.light_energy=.4
	set_gray(gray)
	road.set_shader_parameter("night_glints",0. if day else 1.)
	lamps.apply(self,setting)
	_rain_light()
	traffic.apply(self,patrol_on,0.)


func set_service(mode: String):
	super.set_service(mode)
	if not bakery_on:
		# Isolar a luz sem mudar a posição da porta, das persianas ou das mesas.
		for lamp in store.illumination:
			lamp.visible=false
			lamp.light_energy=0.
		for m in store.bulbs:
			m.emission_energy_multiplier=0.
		store.probe.visible=false
		for i in range(reflection_slot,reflection_slot+2):
			source_colors[i]=Vector3.ZERO
		road.set_shader_parameter("radiance",source_colors)


func set_surface(state: String):
	super.set_surface(state)
	if rig_ready:
		walker.root.visible=state!="dry"
		_drop_cover()


func _drop_cover():
	var p:=walker.root.position
	weather.draw_pass_1.material.set_shader_parameter("umbrella",Vector3(p.x+.15,p.z+.04,.57 if walker.root.visible else 0.))


func configure(scheme: String, bakery: bool, patrol: bool):
	setting=scheme
	bakery_on=bakery
	patrol_on=patrol
	set_service(store.mode)
	lamps.apply(self,scheme)
	_rain_light()
	traffic.apply(self,patrol,0.)


func start_flashers():
	# A V07 usa uma transição contínua em vez dos dois tweens da bancada.
	set_process(not steady and not switches.has("smoke") and not flashers.is_empty())


func _process(delta: float):
	if not rig_ready or capturing or not patrol_on or steady:
		return
	phase_time+=delta
	traffic.apply(self,true,.78*sin(TAU*phase_time*.72))


func pose(index: int):
	if rig_ready and night_walk:
		walker.walk(-1.)
		_drop_cover()
		night_walk=false
	night_index=-1
	super.pose(index)


func inspect_night(index: int):
	set_view(0)
	night_index=index
	var shot: Array=NIGHT_VIEWS.values()[index]
	camera_at(shot[0],shot[1])
	weather.position=Vector3(0,9,camera.position.z-4.)


func _unhandled_key_input(event: InputEvent):
	if event.is_pressed() and not event.is_echo() and not capturing:
		match event.keycode:
			KEY_N: inspect_night((night_index+1)%NIGHT_VIEWS.size())
			KEY_L: configure(SCHEMES[(SCHEMES.find(setting)+1)%3],bakery_on,patrol_on)
			KEY_I: configure(setting,not bakery_on,patrol_on)
			KEY_O: configure(setting,bakery_on,not patrol_on)
			KEY_H:
				steady=not steady
				traffic.apply(self,patrol_on,0.)
				start_flashers()
			_: super._unhandled_key_input(event)


func save_capture(folder := "",tag := ""):
	var old: String=views[view]
	if night_index>=0:
		views[view]=NIGHT_VIEWS.keys()[night_index]
	super.save_capture(folder,tag)
	views[view]=old


func _take(tag := "",folder := NIGHT_DIR+"after/"):
	for i in 14:
		await RenderingServer.frame_post_draw
	save_capture(folder,tag)


func _aim(id: String):
	if id in NIGHT_VIEWS:
		inspect_night(NIGHT_VIEWS.keys().find(id))
	elif id in STREET_VIEWS:
		inspect_furniture(STREET_VIEWS.keys().find(id))
	elif id in ANGLES:
		inspect_street(ANGLES.find(id))
	elif id in DETAILS:
		inspect_bakery(DETAILS.find(id))
	elif id in views:
		set_view(views.find(id))


func capture_series():
	grove.set_wind_time(1.5)
	if not switches.is_empty():
		_aim(switches[0])
	var start:=Time.get_ticks_msec()
	while Time.get_ticks_msec()-start<3600:
		await RenderingServer.frame_post_draw
	if not switches.has("review"):
		await _take("",NIGHT_DIR)
		return
	for scheme in SCHEMES:
		configure(scheme,false,false)
		await _take("-"+scheme)
	configure("mixed",true,false)
	await _take("-quiet")
	_aim("driver")
	await _take("-quiet")
	configure("mixed",true,true)
	for id in ["chase","street","avenue","return","stop","commute","line","boulevard"]+NIGHT_VIEWS.keys():
		_aim(id)
		await _take()
	_aim("patrol")
	for phase in [-1.,1.]:
		traffic.apply(self,true,phase)
		await _take("-red" if phase<0. else "-blue")
	traffic.apply(self,true,0.)
	_aim("chase")
	for effect in ["glow","ssao","shadows","volfog"]:
		_isolate(effect,false)
		await _take("-no-"+effect)
		_isolate(effect,true)
	_aim("shop")
	await _take()
	store.probe.visible=false
	await _take("-no-probe")
	store.probe.visible=true
	_aim("street")
	environment_settings.ssr_enabled=true
	await _take()
	environment_settings.ssr_enabled=false
	_aim("driver")
	set_gray(true)
	await _take()
	set_gray(false)
	set_day(true)
	set_surface("dry")
	await _take()
	set_day(false)
	set_surface("wet")
	if switches.has("frames"):
		await _record_sequence(NIGHT_DIR,_survey_cut,_survey_shot)


func _isolate(effect: String, enabled: bool):
	match effect:
		"glow": environment_settings.glow_enabled=enabled
		"ssao": environment_settings.ssao_enabled=enabled
		"volfog": environment_settings.volumetric_fog_enabled=enabled
		"shadows":
			for item in lamps.fixtures:
				item.light.shadow_enabled=enabled and item.index<2


func survey():
	set_view(0)
	tour=create_tween()
	for i in 3:
		tour.tween_callback(_survey_cut.bind(i))
		tour.tween_method(_move_camera.bind(i),0.,4.,4.)
	tour.tween_callback(pose.bind(0))


func _move_camera(seconds: float, shot: int):
	camera.transform=_survey_shot(shot,.5-.5*cos(PI*seconds/4.))


func _survey_shot(i: int, t: float) -> Transform3D:
	var a: Vector3=[Vector3(1.73,2.48,7.95),Vector3(3.64,1.76,-15.24),Vector3(-3.7,1.73,-26.7)][i]
	var b: Vector3=[Vector3(-.32,1.78,2.91),Vector3(3.38,1.59,-17.32),Vector3(1.17,1.67,-24.89)][i]
	var aim: Vector3=[Vector3(-.35,1.53,-13.7),Vector3(.21,1.14,-21.),Vector3(5.42,1.35,-30.)][i]
	var eye:=a.lerp(b,t)
	# A câmera acelera e desacelera. O passo mantém velocidade constante
	# nas duas primeiras tomadas, inclusive na mudança de enquadramento.
	var u:=acos(clampf(1.-2.*t,-1.,1.))/PI
	var seconds:=i*4.+u*(119./30. if capturing else 4.)
	if i==1:
		aim.x=.30+(seconds-6.)*walker.SPEED
	if night_walk and i<2:
		walker.walk(seconds)
		_drop_cover()
	if capturing:
		grove.set_wind_time(seconds)
		traffic.apply(self,true,0. if steady else .64*sin(TAU*seconds*.72))
	return Transform3D(Basis.looking_at(aim-eye),eye)


func _survey_cut(i: int):
	night_walk=true
	camera.transform=_survey_shot(i,0.)
	weather.position=Vector3(0,9,[-2.,-20.,-29.][i])


func smoke_test():
	assert(walker.validate(self),"Pedestre fora da faixa")
	var origin:=walker.root.position
	var last_x:=-7.
	for i in 241:
		walker.walk(i/30.)
		assert(walker.root.position.x>last_x and absf(walker.root.position.z+21.)<.1)
		last_x=walker.root.position.x
	walker.walk(-1.)
	assert(walker.root.position.is_equal_approx(origin))
	assert(walker.validate(self))
	var exposure:=environment_settings.tonemap_exposure
	for id in SCHEMES:
		configure(id,false,false)
		assert(lamps.validate(self) and traffic.validate(self),"Falha ao isolar a iluminação")
		assert(is_equal_approx(environment_settings.tonemap_exposure,exposure))
		assert(not store.probe.visible and source_colors[reflection_slot]==Vector3.ZERO)
		for lamp in store.illumination:
			assert(not lamp.visible and lamp.light_energy==0.)
	configure("mixed",true,false)
	assert(store.probe.visible and source_colors[reflection_slot].x>0.)
	configure("mixed",true,true)
	for phase in [-1.,1.,0.]:
		traffic.apply(self,true,phase)
		assert(traffic.validate(self))
	var event:=InputEventKey.new()
	event.pressed=true
	for key in [KEY_L,KEY_I,KEY_O,KEY_H]:
		event.keycode=key
		var previous:=[setting,bakery_on,patrol_on,steady]
		for i in (3 if key==KEY_L else 2):
			_unhandled_key_input(event)
			assert(traffic.validate(self) and lamps.validate(self))
			assert(([setting,bakery_on,patrol_on,steady]==previous)==(i==(2 if key==KEY_L else 1)))
	event.keycode=KEY_N
	for i in NIGHT_VIEWS.size():
		_unhandled_key_input(event)
		assert(night_index==i and camera.transform.is_finite())
	set_day(true)
	assert(lamps.validate(self))
	set_day(false)
	assert(lamps.validate(self))
	set_surface("dry")
	assert(not walker.root.visible)
	set_surface("wet")
	assert(walker.root.visible and weather.draw_pass_1.material.get_shader_parameter("drizzle"))
	set_view(0)
	print("V07: três esquemas, exposição ",exposure,", padaria e viatura isoladas, oito vistas e pedestre")
	await super.smoke_test()
