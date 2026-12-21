extends "res://bakery.gd"

const DISTRICT := "rodadas/V05/"
const ANGLES := ["avenue","bar","counter","workshop","tires","residential","townhouses","crossing","skyline","return","farther","mural","corner"]
const Front := preload("res://frontage.gd")
const Homes := preload("res://housing.gd")
const StreetLevel := preload("res://street_level.gd")
var builder := Front.new()
var lots := []
var types := []
var angle := -1
var day := false
var gray := false
var sun := DirectionalLight3D.new()
var street_lights := {}
var retail := Node3D.new()
var landscape := RandomNumberGenerator.new()
var horizon := ProceduralSkyMaterial.new()
var fixtures := {}
var street_windows := 0


func material(color: Color, power := 0.) -> StandardMaterial3D:
	var m := super.material(color,power)
	if (color == COLD and power>=6.) or (color==Color("ffe0b5") and power>1.):
		fixtures[m]=power
	return m


func measurements_dir() -> String:
	return DISTRICT


func lot_layout() -> Array:
	return lots


func lot_count() -> int:
	return types.size()


# A sonda da V02 cobre a rua inteira na origem. Com a V05 e o céu procedural
# houve quadros pretos nessa caixa. Usamos céu, luzes locais e a sonda da padaria.
func use_avenue_probe() -> bool:
	return false


func valid_frame(image: Image) -> bool:
	var black := 0
	var white := 0
	var samples := 0
	for y in range(10,image.get_height(),20):
		for x in range(10,image.get_width(),20):
			var rgb := image.get_pixel(x,y)
			if rgb.v<.005:
				black+=1
			if minf(rgb.r,minf(rgb.g,rgb.b))>.995:
				white+=1
			samples+=1
	return black<samples*.15 and white<samples*.09 and not (black>samples*.02 and white>samples*.02)


func tree_origins() -> Array:
	var trees_at := super.tree_origins()
	# Deixar livre a entrada da borracharia e manter a árvore na mesma calçada.
	trees_at[0].z=-2.31
	trees_at[3].z=-52.25
	trees_at[4].z=-54.4
	return trees_at


func pole_z(side: int, n: int) -> float:
	if side==1 and n==2:
		return -40.58
	return super.pole_z(side,n)


func backdrop_window(_pane: Material, side: int, x: float, y: float, z: float):
	var seed_value := roundi(x*43.+y*11.+z*19.)
	box(builder.pane(seed_value),x,y,z,1.48,1.35,.07,Basis(Vector3.UP,-side*PI*.5))


func return_bays() -> int:
	return 0


func custom_fronts(side: int, concrete: StandardMaterial3D) -> bool:
	builder.lab = self
	builder.masonry = concrete
	if side<0:
		retail.name = "LocalLights"
		add_child(retail)
	# Distância até cada divisa em -Z, tipologia, andares sobre o térreo, acabamento.
	var plots := [
		[4.,2,7,109,"shops"],[12.,1,1,81,"bar"],[20.,2,9,92,"garage"],
		[48.,1,2,58,"corner"],[60.,2,6,94,"shops"],[76.,0,0,78,"shops"]
	] if side<0 else [
		[-4.,1,2,87,"shops"],[8.,2,8,103,"garage"],[16.,1,1,82,"bakery"],[20.,0,0,64,"shops"],
		[48.,0,0,73,"workshop"],[60.,2,11,111,"shops"],[76.,1,1,59,"shops"]
	]
	var start := -12.
	for p in plots:
		if start==20.:
			start=40.
		_build_plot(side,start,p[0],p[1],p[2],p[3],p[4])
		start=p[0]
	landscape.seed = 273+side
	var previous: int = plots.back()[1]
	while start < 210.:
		var end := start+landscape.randi_range(2,4)*4.
		if end>202.:
			end=210.
		var kind := (previous+landscape.randi_range(1,2))%3
		var floors := landscape.randi_range(4,14) if kind==2 else landscape.randi_range(1,2)*kind
		_build_plot(side,start,end,kind,floors,landscape.randi_range(125,960),"shops")
		start=end
		previous=kind
	if side==1:
		builder.finish_tubes()
		# Mesmo estado da copa da V04, apesar de trocar a geometria dos lotes.
		for s in 2:
			for k in 17:
				var levels := rng.randi_range(4,19)
				rng.randf()
				for i in (levels-1)*5:
					if rng.randf()<.19:
						rng.randi_range(0,2)
	return true


func _build_plot(side: int,start: float,end: float,kind: int,floors: int,v: int,use: String):
	var z := -(start+end)*.5
	var w := end-start
	var corner := -side if end==20. else side if start==40. else 0
	var setback := 11.04+.14*(v%4)
	if use=="bakery":
		setback=10.21
	elif use=="bar":
		setback=10.38
	elif use=="workshop":
		setback=10.84
	elif use=="garage":
		setback=11.41
	builder.begin(side,setback,z,w,corner)
	var close := start<70.
	match use:
		"bakery":
			# A caixa da V04 termina na laje. O restante fecha o recuo do sobrado.
			var wall := builder.wall("b8ac94")
			builder.box(wall,0,3.63,-6.,7.99,.74,12.)
			builder.box(wall,0,1.61,-8.125,7.99,3.22,7.75)
		"bar":
			preload("res://snack_bar.gd").new().build(builder)
		"workshop":
			preload("res://workshop.gd").new().build(builder)
		_:
			StreetLevel.new().build(builder,kind,v,close,use=="garage")
	if floors>0:
		var previous := builder.unit_count
		Homes.new().build(builder,kind,floors,v,close)
		street_windows+=builder.unit_count-previous
	lots.append([side*(setback+6.),z,12.,w,builder.extent])
	types.append([kind,v,floors,use])


# O trecho de estudo termina em +12 e -210. Blocos sem detalhe fecham
# a perspectiva para quem olha na direção contrária, sem mudar a área de teste.
func _distant_blocks():

	var base := material(Color("464749"))
	var trim := material(Color("666463"))
	var warm := material(Color("ffe0b5"),1.14)
	var beacon := material(Color("ff5d38"),1.85)
	var blocks := RandomNumberGenerator.new()
	blocks.seed=1001
	for end in [1,-1]:
		var start := 12. if end>0 else -210.
		var distance: float = start+end*51.
		box(base,0,-.124,distance,14.,.24,102.)
		for side in [-1,1]:
			box(trim,side*9.25,.065,distance,4.5,.13,102.)
			for j in 7:
				var z: float = start+end*(7.+j*14.)
				var x: float = side*(17.5+blocks.randf_range(-.4,.48))
				var levels := blocks.randi_range(3,12)
				var shade := builder.wall(["756759","716e66","77655d","515c61"][j%4],j%3)
				box(shade,x,1.55*levels,z,12.2,3.1*levels,13.95)
				box(trim,x,3.1*levels+.88,z,5.,1.76,6.2)
				for level in levels:
					box(trim,x-side*6.11,level*3.1+.05,z,.42,.13,13.94)
					for k in 5:
						var m := builder.pane(blocks.randi())
						box(m,x-side*6.14,level*3.1+1.64,z-5.6+k*2.8,1.78,1.6,.11,Basis(Vector3.UP,-side*PI*.5))
				box(trim,side*7.6,3.92,z,.19,7.84,.19)
				box(trim,side*6.,7.74,z,3.2,.1,.12)
				box(warm,side*4.62,7.62,z,.89,.13,.4)
				if end>0 and j<3:
					light(Vector3(side*4.6,7.4,z),WARM,6.4,13.)
		# Outros edifícios e caixas de elevador quebram a linha de fuga.
		for k in 11:
			var x := -72.+14.*k
			var z: float = start+end*blocks.randf_range(112.,138.)
			var levels := blocks.randi_range(5,16)
			var roof := levels*3.05
			box(base,x,roof*.5,z,14.,roof,13.)
			box(trim,x,roof+.45,z,5.,.9,5.)
			box(beacon,x,roof+1.,z,.21,.18,.21)
			for floor_id in levels:
				for column in 4:
					box(builder.pane(blocks.randi()),x-4.8+3.2*column,1.6+floor_id*3.05,z-6.53*end,1.69,1.34,.08)
	# Em segundo plano, as duas margens também têm uma segunda fileira de torres.
	for side in [-1,1]:
		for i in 12:
			var x: float = side*blocks.randf_range(31.,43.)
			var z := 19.-20.*i
			if absf(z+30.)<16.:
				continue
			var levels := blocks.randi_range(5,18)
			var roof := levels*3.07
			var shade := builder.wall(["696e70","867968","67716f","817369"][i%4],3)
			box(shade,x,roof*.5,z,13.,roof,15.94)
			box(trim,x-1.,roof+.85,z,5.45,1.7,5.41)
			for j in levels:
				var y := j*3.07+1.62
				box(trim,x-6.51*side,y-.69,z,.36,.105,15.92)
				box(trim,x,y-.69,z+7.99,12.96,.105,.3)
				for k in 5:
					var m := builder.pane(blocks.randi())
					box(m,x-6.58*side,y,z-6.+k*2.92,1.95,1.25,.18,Basis(Vector3.UP,-side*PI*.5))
					box(m,x-5.+2.53*k,y,z+8.02,1.45,1.25,.16)


func environment():
	super.environment()
	var sky := Sky.new()
	sky.sky_material=horizon
	environment_settings.sky=sky
	environment_settings.background_mode=Environment.BG_SKY
	environment_settings.reflected_light_source=Environment.REFLECTION_SOURCE_SKY
	# Uma contribuição fria e difusa simula a luz recebida das quadras vizinhas.
	sun.rotation_degrees = Vector3(-32,-39,0)
	sun.light_specular = .16
	add_child(sun)


func assemble():
	_distant_blocks()
	for node in get_children():
		if node is OmniLight3D:
			street_lights[node]=node.light_energy
	# V04 mantém o vetor de 14 fontes. Estes dois pontos pertencem só à V05.
	road.set_shader_parameter("retail",true)
	weather.draw_pass_1.material.set_shader_parameter("retail",true)
	for m in paving:
		m.set_shader_parameter("retail",true)
	super.assemble()
	set_day(switches.has("day"))
	set_gray(switches.has("gray"))


func set_gray(enabled: bool):
	gray=enabled
	environment_settings.adjustment_enabled=gray
	environment_settings.adjustment_saturation=0. if gray else 1.


func set_day(enabled: bool):
	day=enabled
	var env := environment_settings
	horizon.sky_top_color=Color("426480" if day else "060d1a")
	horizon.sky_horizon_color=Color("abc0c9" if day else "4b4243")
	horizon.ground_horizon_color=horizon.sky_horizon_color
	horizon.ground_bottom_color=Color("524c46" if day else "101420")
	horizon.sky_curve=.24
	horizon.sun_angle_max=7.
	horizon.sun_curve=.05
	for m in fixtures:
		m.emission_energy_multiplier=.012 if day else fixtures[m]
	env.ambient_light_color=Color("dce7f2" if day else "94a6c0")
	env.ambient_light_energy=.68 if day else .35
	env.fog_light_color=Color("aabccc" if day else "323846")
	env.fog_density=.0022 if day else .0048
	env.volumetric_fog_density=.0014 if day else .012
	sun.light_color=Color("fff3d7" if day else "abbddd")
	sun.light_energy=1.18 if day else .074
	env.tonemap_exposure=.86 if day else 1.08
	sun.shadow_enabled=day and not switches.has("no-shadows")
	sun.directional_shadow_max_distance=130.
	for m in builder.windows.values():
		m.set_shader_parameter("daylight",day)
	for node in street_lights:
		node.light_energy=street_lights[node]*(.035 if day else 1.)
	for node in builder.lamps:
		node.light_energy=builder.lamps[node]*(.41 if day else 1.)


func pose(index: int):
	angle=-1
	super.pose(index)


func inspect_street(index: int):
	set_view(0)
	angle=index
	match ANGLES[index]:
		"avenue": camera_at(Vector3(-.14,2.62,-2.30),Vector3(-8.2,2.61,-12.83))
		"bar": camera_at(Vector3(-3.04,1.68,-12.6),Vector3(-10.38,1.94,-7.8))
		"counter": camera_at(Vector3(-8.63,1.54,-7.46),Vector3(-12.44,1.46,-7.93))
		"workshop": camera_at(Vector3(2.92,1.68,-47.21),Vector3(10.91,2.78,-44.02))
		"tires": camera_at(Vector3(8.43,1.56,-44.4),Vector3(13.18,1.78,-45.6))
		"residential": camera_at(Vector3(.31,13.75,-10.03),Vector3(-11.63,12.72,-15.84))
		"townhouses": camera_at(Vector3(-1.7,2.71,-17.34),Vector3(10.84,4.35,-11.2))
		"crossing": camera_at(Vector3(4.61,2.81,-26.24),Vector3(-9.,4.,-42.74))
		"skyline": camera_at(Vector3(1.,10.6,-3.),Vector3(-4.,8.68,-39.))
		"return": camera_at(Vector3(-1.8,1.92,-39.7),Vector3(.4,3.15,-8.))
		"corner": camera_at(Vector3(-.1,2.14,-32.34),Vector3(-12.18,9.24,-17.06))
		"mural": camera_at(Vector3(-8.6,1.68,-31.76),Vector3(-15.49,2.32,-40.))
		"farther": camera_at(Vector3(1.27,2.18,-88.),Vector3(.6,4.89,-124.))
	weather.position=Vector3(0,9,camera.position.z)


func _unhandled_key_input(event: InputEvent):
	if event.is_pressed() and not event.is_echo() and not capturing:
		match event.keycode:
			KEY_A: inspect_street((angle+1)%ANGLES.size())
			KEY_D: set_day(not day)
			KEY_G: set_gray(not gray)
			KEY_T: survey()
			_: super._unhandled_key_input(event)


func _ready():
	super._ready()
	if not capturing and not switches.is_empty() and switches[0] in ANGLES:
		inspect_street(ANGLES.find(switches[0]))


func save_capture(folder := "",tag := ""):
	var previous: String = views[view]
	if angle>=0:
		views[view]=ANGLES[angle]
	super.save_capture(folder,tag+("-day" if day else "")+("-gray" if gray else ""))
	views[view]=previous


func capture_series():
	if not switches.is_empty() and switches[0] in DETAILS:
		inspect_bakery(DETAILS.find(switches[0]))
	elif not switches.is_empty() and switches[0] in ANGLES:
		inspect_street(ANGLES.find(switches[0]))
	var start := Time.get_ticks_msec()
	while Time.get_ticks_msec()-start<3500:
		await RenderingServer.frame_post_draw
	if not switches.has("review"):
		await _still("")
		return
	for i in [0,1,2,8]:
		set_view(i)
		await _still(DISTRICT+"depois/")
	for i in ANGLES.size():
		inspect_street(i)
		await _still(DISTRICT+"depois/")
	set_gray(true)
	for i in [5,6]:
		inspect_street(i)
		await _still(DISTRICT+"depois/")
	set_gray(false)
	set_surface("dry")
	set_day(true)
	for i in ANGLES.size():
		if ANGLES[i] in ["counter","tires"]:
			continue
		inspect_street(i)
		await _still(DISTRICT+"depois/")
	set_day(false)
	set_surface("wet")
	if switches.has("frames"):
		await _record_sequence(DISTRICT,_survey_cut,_survey_shot)


func survey():
	set_view(0)
	tour = create_tween()
	for i in 3:
		tour.tween_callback(_survey_cut.bind(i))
		tour.tween_property(camera,"transform",_survey_shot(i,1.),4.).set_trans(Tween.TRANS_SINE).set_ease(Tween.EASE_IN_OUT)
	tour.tween_callback(pose.bind(0))


func _survey_shot(i: int,t: float) -> Transform3D:
	var a: Vector3 = [Vector3(.54,2.13,-.55),Vector3(1.81,2.18,-41.88),Vector3(-3.54,4.17,-28.45)][i]
	var b: Vector3 = [Vector3(-3.35,1.79,-11.53),Vector3(3.18,1.74,-50.32),Vector3(-4.54,2.5,-12.35)][i]
	var target: Vector3 = [Vector3(-10.54,2.25,-8.),Vector3(11.,2.72,-44.51),Vector3(10.5,4.,-11.7)][i]
	return Transform3D(Basis.looking_at(target-a).slerp(Basis.looking_at(target-b),t),a.lerp(b,t))


func _survey_cut(i: int):
	camera.transform=_survey_shot(i,0.)
	weather.position=Vector3(0,9,camera.position.z+[-5.,-6.,8.][i])


func smoke_test():
	var swatch := Image.create(100,100,false,Image.FORMAT_RGB8)
	swatch.fill(Color.BLACK)
	assert(not valid_frame(swatch))
	swatch.fill(Color.WHITE)
	assert(not valid_frame(swatch))
	swatch.fill(Color("282b30"))
	assert(valid_frame(swatch))
	var next := {-1: -12., 1: -12.}
	var profiles := {}
	var last := {-1:-1, 1:-1}
	var uses := {}
	for i in lots.size():
		var p: Array = lots[i]
		var side := signi(int(p[0]))
		var start: float = -p[1]-p[3]*.5
		var end: float = start+p[3]
		assert(is_equal_approx(next[side],start) and p[4]>3.99)
		next[side] = 40. if is_equal_approx(end,20.) else end
		var property: Array = types[i]
		assert(start==40. or last[side] != property[0], "Fachadas consecutivas da mesma família")
		last[side]=property[0]
		profiles[Vector2i(property[0],property[1]%3)]=true
		uses[property[3]]=true
		if property[3]=="garage":
			var position_z := -14. if side<0 else -2.
			assert(position_z-1.6>=-end and position_z+1.6<=-start)
	assert(next[-1]==210. and next[1]==210.)
	for k in [1,2]:
		for style in 3:
			assert(profiles.has(Vector2i(k,style)),"Falta variante residencial")
	for use in ["bar","garage","bakery","workshop","corner"]:
		assert(uses.has(use))
	var event := InputEventKey.new()
	event.pressed=true
	for tree: Vector3 in tree_origins():
		if tree.x>0.:
			assert(absf(tree.z+45.31)>2.85,"Árvore em frente ao box da oficina")
		else:
			assert(absf(tree.z+8.)>4.5,"Árvore em frente ao bar")
	for key in [KEY_A,KEY_D,KEY_G,KEY_T]:
		event.keycode=key
		match key:
			KEY_A:
				for i in ANGLES.size():
					_unhandled_key_input(event)
					assert(i==angle and camera.transform.is_finite())
			KEY_D:
				_unhandled_key_input(event)
				assert(day and builder.windows.values()[0].get_shader_parameter("daylight"))
				_unhandled_key_input(event)
				assert(not day and not sun.shadow_enabled)
			KEY_G:
				_unhandled_key_input(event)
				assert(gray and environment_settings.adjustment_enabled)
				_unhandled_key_input(event)
				assert(not gray)
			KEY_T:
				_unhandled_key_input(event)
				await get_tree().create_timer(.41).timeout
				assert(camera.position.distance_to(_survey_shot(0,0.).origin) < .65)
				set_view(0)
				assert(not tour.is_running())
	for i in 3:
		for j in 121:
			var eye := _survey_shot(i,j/120.).origin
			assert(absf(eye.x)<5. and eye.y>1.5)
			if not switches.has("no-traffic"):
				for p in traffic_centers:
					assert(Vector2(eye.x,eye.z).distance_to(p)>2.1)
	print("V05: ",lots.size()," lotes, ",street_windows," vãos, ", builder.shop_ids," pontos por tipo, ",ANGLES.size()," vistas extras")
	await super.smoke_test()
