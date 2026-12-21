extends "res://lab.gd"

const Sidewalk := preload("res://sidewalk.gd")
const WALK_SHADER := preload("res://walk.gdshader")
const REVIEW_DIR := "rodadas/V03/depois/"
var inspection: RefCounted
var paving: Array[ShaderMaterial] = []


func _init():
	views.append_array(["right", "left", "garage"])


func build_pavement(wall: StandardMaterial3D):
	road.set_shader_parameter("crossing_offset", 3.0)
	for kind in 3:
		var m := ShaderMaterial.new()
		m.shader = WALK_SHADER
		m.set_shader_parameter("kind", kind)
		m.set_shader_parameter("diffuse_map", wall.albedo_texture)
		m.set_shader_parameter("rough_map", wall.roughness_texture)
		m.set_shader_parameter("bump_map", wall.normal_texture)
		paving.append(m)
	Sidewalk.new().build(self, paving[0], paving[1], paving[2])
	_tree_beds(wall)
	for side in [-1, 1]:
		# O retângulo mais largo cobre a base dos arcos. Os pneus ficam no plano central.
		_cross_road(side, 7., 9., 16.)
		_cross_road(side, 9., 14., 12.)
		_cross_road(side, 14., 47., 12., Sidewalk.GRADE)
		_returns(side, wall)
		_backdrop(side, wall)


func _tree_beds(concrete: Material):
	var centers := PackedVector2Array()
	for p: Vector3 in tree_origins():
		centers.append(Vector2(p.x,p.z))
		for side in [-1,1]:
			box(concrete,p.x+.465*side,.154,p.z,.07,.046,1.)
			box(concrete,p.x,.154,p.z+.465*side,.86,.046,.07)
	paving[0].set_shader_parameter("tree_centers",centers)


func _cross_road(side: int, start: float, end: float, width: float, grade := 0.):
	var patch := PlaneMesh.new()
	patch.material = road
	patch.size = Vector2((end-start) * sqrt(1.+grade*grade), width)
	var ground := MeshInstance3D.new()
	ground.mesh = patch
	ground.position = Vector3(side*(start+end)*.5, -grade*(end-start)*.5, -30.)
	ground.rotation.z = -side * atan(grade)
	add_child(ground)


func return_bays() -> int:
	return 4


# Empenas na volta da quadra e muros em degraus no trecho em declive.
func _returns(side: int, wall: StandardMaterial3D):
	var sill := material(Color("585c5d"))
	var glass := material(Color("151d27"))
	var lit := material(Color("ffd59a"), .92)
	var trim := material(Color("242b30"))
	var led := material(COLD, 6.)
	for end in [-1, 1]:
		var z: float = -30. + 10.*end
		for bay in return_bays():
			var x := side*(12.95+2.75*bay)
			box(trim, x, 1.44, z-.02*end, 1.95, 1.6, .08)
			for column in 9:
				box(sill, x-.89+.2225*column, 1.44, z-.08*end, .031, 1.66, .04)
			for level in 3:
				var y := 4.9+level*3.
				var pane := lit if (bay*7+level+end+side)%5==0 else glass
				box(pane, x, y, z, 1.72, 1.48, .09)
				box(trim, x, y, z-.07*end, .05, 1.48, .06)
				box(sill, x, y-.77, z-.07*end, 1.84, .09, .28)
		for segment in 6:
			var x := side * (25.+segment*4.)
			var top := 2.4 - segment*.07
			box(wall, x, top*.5-.3, z+.18*end, 4., top+.6, .37)
			box(sill, x, top, z+.18*end, 4., .1, .45)
			box(wall, x-1.93*side, top*.5-.26, z, .22, top+.68, .32)
		var post := Vector3(side*(17. if end>0 else 34.), 0, -30.+6.55*end)
		post.y = Sidewalk.height_at(post.x)
		box(wall, post.x, post.y+3.7, post.z, .2, 7.4, .2)
		box(trim, post.x, post.y+7.35, post.z-1.2*end, .1, .1, 2.45)
		box(led, post.x, post.y+7.24, post.z-2.4*end, .32, .08, .94)
		light(post+Vector3(0,7.,-2.4*end), COLD if end>0 else WARM, 8., 14.)


# Silhuetas fora da área de teste fecham a linha de visão no topo da ladeira.
func backdrop_window(pane: Material, _side: int, x: float, y: float, z: float):
	box(pane,x,y,z,.07,1.35,1.48)


func _backdrop(side: int, wall: Material):
	var skyline := RandomNumberGenerator.new()
	skyline.seed = 710+side
	var dark := material(Color("1e2830"))
	var amber := material(Color("ffe0b5"),1.65)
	var cool := material(Color("c7deff"),1.2)
	var sodium := material(Color("ffa145"),6.)
	var blue := material(Color("7bbfff"),5.)
	for i in 7:
		var high := skyline.randi_range(3,12)
		var z := -60.+10.*i
		var x := side*(53.+skyline.randf_range(0,8))
		box(wall,x,high*1.5-1.,z,9.,3.*high+2.,10.)
		box(dark,x,high*3.+1.,z,4.,2.,4.)
		for level in range(1,high):
			for window in 4:
				var pane := dark
				if skyline.randf() < .22:
					pane = amber if skyline.randf() < .8 else cool
				backdrop_window(pane,side,x-4.52*side,1.45+3.*level,z-3.6+window*2.4)
	# Uma rua transversal ao fundo, recuada para fora dos 47 m do laboratório.
	box(dark,54.*side,-.67,-30.,14.,.34,68.)
	for end in [-1,1]:
		var z: float = -30.+end*5.3
		box(dark,47.4*side,2.7,z,.16,6.4,.16)
		box(sodium if end>0 else blue,47.4*side,5.94,z,.41,.13,.65)
		light(Vector3(47.4*side,5.65,z), WARM if end>0 else COLD,6.,12.)


func lot_span(k: int) -> Vector2:
	match k:
		12: return Vector2(12,8)
		36: return Vector2(40,8)
	return super.lot_span(k)


func signal_offset() -> float:
	return 8.66


func pole_z(side: int, n: int) -> float:
	if side == -1 and n == 1:
		return -18.8
	if side == 1 and n == 2:
		return -41.6
	return super.pole_z(side,n)


func tree_origins() -> Array:
	var origins := super.tree_origins()
	origins[1].z = -17.25
	origins[3].z = -41.85
	return origins


func railings(iron: Material):
	for run in [Vector2(-11.6, 3.), Vector2(-18.48, -16.4)]:
		var bays := ceili(run.y-run.x)
		for j in range(bays+1):
			var z := lerpf(run.x,run.y,float(j)/bays)
			box(iron,-7.22,.615,z,.068,.95,.068)
			if j < bays:
				for k in range(1,5):
					box(iron,-7.22,.65,z+k*.2*(run.y-run.x)/bays,.026,.76,.026)
		for h in [.29,1.03]:
			box(iron,-7.22,h,(run.x+run.y)*.5,.06,.07,run.y-run.x)
	var amber := material(Color("ffc985"), 3.2)
	var paint := material(Color("ceb271"))
	for side in [-1,1]:
		var z := -2. if side>0 else -14.
		var x: float = side*10.47
		# Pórtico na frente da persiana de 4 m. Vão livre de 3,20 m.
		for end in [-1,1]:
			box(iron,x+.24*side,1.56,z+end*1.7,.78,2.84,.2)
			for j in 4:
				box(paint,x-.16*side,.43+j*.22,z+end*1.7,.025,.08,.17,Basis(Vector3.RIGHT,.5))
		box(iron,x+.24*side,2.95,z,.78,.26,3.6)
		box(amber,x-.16*side,2.91,z,.05,.07,1.2)
		light(Vector3(x-.53*side,2.64,z),WARM,1.65,5.)


func set_surface(state: String):
	super.set_surface(state)
	for m in paving:
		m.set_shader_parameter("wetness", surface_wetness(state))


func pose(index: int):
	match index:
		6: camera_at(Vector3(4.85,.72,-17.75), Vector3(8.05,.26,-22.4))
		7: camera_at(Vector3(-5.,.67,-25.85), Vector3(-8.82,.18,-22.8))
		8: camera_at(Vector3(4.6,.79,1.34), Vector3(8.95,1.,-2.18))
		_: super.pose(index)
	weather.local_coords = true
	weather.position = Vector3(0,9,-25) if index in [5,6,7] else Vector3(0,9,-7)


func camera_at(eye: Vector3, target: Vector3):
	camera.position = eye
	camera.look_at(target)


func _unhandled_key_input(event: InputEvent):
	if event.keycode == KEY_C and event.is_pressed() and not event.is_echo() and not capturing:
		corner_tour()
	else:
		super._unhandled_key_input(event)


func corner_tour():
	set_view(6)
	tour = create_tween()
	# A câmera interativa interpola no motor. O script só monta as poses ao apertar C.
	for side in [1,-1]:
		tour.tween_callback(_start_side.bind(side))
		for i in range(1,61):
			var key := _curb_pose(i/60.,side)
			tour.tween_property(camera,"position",key.origin,.1)
			tour.parallel().tween_property(camera,"quaternion",key.basis.get_rotation_quaternion(),.1)
	tour.tween_callback(pose.bind(0))
	tour.tween_callback(func(): view = 0)


func _start_side(side: int):
	view = 6 if side>0 else 7
	camera.transform = _curb_pose(0.,side)


func _curb_pose(t: float, side: int) -> Transform3D:
	# Um quarto de volta com tangentes retas. O alvo acompanha a guia de dentro da pista.
	var angle := clampf((t-.25)*PI, 0., PI*.5)
	var radial := Vector3(side*cos(angle),0,sin(angle))
	var center := Vector3(9.*side,0,-22.) + Vector3(maxf(t-.75,0.)*14.*side,0,maxf(.25-t,0.)*14.)
	var ahead := Vector3(side*sin(angle),0,-cos(angle))
	var eye := center-4.15*radial+Vector3.UP*.68
	var target := center-2.*radial+ahead*1.8+Vector3.UP*.18
	return Transform3D(Basis.looking_at(target-eye),eye)


func capture_series():
	# No primeiro uso o Forward+ pode desenhar a avenida antes de compilar
	# o material da calçada. A compilação usa tempo real, mesmo com FPS fixo.
	var start := Time.get_ticks_msec()
	while Time.get_ticks_msec()-start < 3000:
		await RenderingServer.frame_post_draw
	if not switches.has("review"):
		await super.capture_series()
		return
	for i in views.size():
		set_view(i)
		await _expose()
	for side in [1,-1]:
		view = 6 if side>0 else 7
		for point in [["curve", .5], ["grade", 1.]]:
			camera.transform = _curb_pose(point[1],side)
			await _expose("-"+point[0])
	if OS.get_cmdline_user_args().has("frames"):
		await _record_tour()


func _record_tour():
	var folder := cache+"rodadas/V03/quadros/"
	DirAccess.make_dir_recursive_absolute(folder)
	weather.speed_scale = 1.
	for side in [1,-1]:
		camera.transform = _curb_pose(0., side)
		# Estabilizar o histórico temporal após cada corte entre calçadas.
		for i in 36:
			await RenderingServer.frame_post_draw
		for i in 180:
			camera.transform = _curb_pose(i/180., side)
			await RenderingServer.frame_post_draw
			var frame := get_viewport().get_texture().get_image()
			var path := folder + "%03d.jpg" % (i if side > 0 else i+180)
			if frame.save_jpg(path,.97) != OK:
				push_error("Falha ao gravar " + path)
				return
	print("Passeio gravado em ",folder)


func _expose(suffix := ""):
	for i in 36:
		await RenderingServer.frame_post_draw
	save_capture(REVIEW_DIR, suffix)


func lot_layout() -> Array:
	return []


func lot_count() -> int:
	return 34


func assemble():
	if not traffic_centers.is_empty():
		road.set_shader_parameter("parked",traffic_centers)
		road.set_shader_parameter("parked_contact",true)
	if OS.get_cmdline_user_args().has("smoke"):
		inspection = preload("res://check_block.gd").new()
		inspection.read_layout(groups,lot_layout())
	super.assemble()


func measurements_dir() -> String:
	return "rodadas/V03/"


func smoke_test():
	inspection.run(self)
	for state in ["dry","damp","wet"]:
		set_surface(state)
		for m in paving:
			assert(is_equal_approx(m.get_shader_parameter("wetness"), surface_wetness(state)))
	var event := InputEventKey.new()
	event.keycode = KEY_C
	event.pressed = true
	_unhandled_key_input(event)
	for side in [1,-1]:
		await get_tree().create_timer(3.).timeout
		var expected := _curb_pose(.5,side)
		assert(camera.position.distance_to(expected.origin) < .2)
		assert(camera.basis.z.dot(expected.basis.z) > .99)
		if side>0:
			await get_tree().create_timer(3.).timeout
	await tour.finished
	assert(view == 0 and camera.position.is_equal_approx(Vector3(1.75,2.38,7.18)))
	await super.smoke_test()
