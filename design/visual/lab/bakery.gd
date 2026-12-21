extends "res://block.gd"

const Shop := preload("res://bakehouse.gd")
const OUTPUT := "rodadas/V04/depois/"
const DETAILS := ["front", "window", "coffee", "bread", "awning"]
var store := Shop.new()
var reflection_slot: int
var detail := -1


func measurements_dir() -> String:
	return "rodadas/V04/"


func storefront(side: int,z: float) -> bool:
	return side > 0 and z < -8. and z > -16.


func shop(_iron: Material,_frame: Material):
	store.name = "Bakery"
	add_child(store)
	store.build(not switches.has("no-shadows"))
	reflection_slot = source_positions.size()
	for z in [-14.02,-9.22]:
		reflector(Vector3(8.99,2.62,z),WARM,.47)
	for m in paving:
		m.set_shader_parameter("awning",Vector4(9.22,-12.,1.52,4.))
	set_service("closed" if switches.has("closed") else "closing" if switches.has("closing") else "open")
	# Manter a sequência usada pela vegetação depois dos pães da V03.
	for i in 180*3:
		rng.randf()


func set_service(mode: String):
	store.set_mode(mode)
	var power: float = [.47,.215,.026][Shop.MODES.find(mode)]
	var value := WARM.srgb_to_linear()*power
	for i in range(reflection_slot,reflection_slot+2):
		source_colors[i] = Vector3(value.r,value.g,value.b)
	if source_colors.size() == 14:
		road.set_shader_parameter("radiance",source_colors)


func set_surface(state: String):
	super.set_surface(state)
	store.window_material.set_shader_parameter("wetness",surface_wetness(state))


func rain():
	super.rain()
	# Esconder os pingos sob o toldo e dentro da loja, inclusive na câmera rasante.
	var m := ShaderMaterial.new()
	m.shader = preload("res://sheltered_rain.gdshader")
	weather.draw_pass_1.material = m


func pose(index: int):
	detail = -1
	super.pose(index)


func inspect_bakery(index: int):
	set_view(2)
	detail = index
	match DETAILS[index]:
		"front": camera_at(Vector3(2.35,1.73,-11.47),Vector3(9.6,2.03,-11.72))
		"window": camera_at(Vector3(7.15,1.48,-11.18),Vector3(10.2,1.41,-13.84))
		"coffee":
			var eye := Vector3(9.81,1.86,-10.94) if store.mode == "open" else Vector3(7.82,1.72,-11.21)
			camera_at(eye,Vector3(12.62,1.78,-12.07))
		"bread": camera_at(Vector3(8.31,1.36,-13.57),Vector3(10.3,1.16,-13.88))
		"awning": camera_at(Vector3(5.01,2.29,-6.81),Vector3(9.38,3.06,-10.43))


func _unhandled_key_input(event: InputEvent):
	if event.is_pressed() and not event.is_echo() and not capturing:
		match event.keycode:
			KEY_B:
				if (tour and tour.is_running()) or detail == DETAILS.find("coffee"):
					set_view(2)
				set_service(Shop.MODES[(Shop.MODES.find(store.mode)+1)%3])
				return
			KEY_P:
				inspect_bakery((detail+1)%DETAILS.size())
				return
			KEY_V:
				visit()
				return
	super._unhandled_key_input(event)


func visit():
	set_service("open")
	set_view(2)
	tour = create_tween()
	for shot in 3:
		tour.tween_callback(_cut.bind(shot))
		var last := _shot(shot,1.)
		tour.tween_property(camera,"position",last.origin,4.).set_trans(Tween.TRANS_SINE).set_ease(Tween.EASE_IN_OUT)
		tour.parallel().tween_property(camera,"quaternion",last.basis.get_rotation_quaternion(),4.).set_trans(Tween.TRANS_SINE).set_ease(Tween.EASE_IN_OUT)
	tour.tween_callback(pose.bind(2))


func _cut(shot: int):
	camera.transform = _shot(shot,0.)


func _shot(shot: int,t: float) -> Transform3D:
	var starts := [Vector3(2.,1.7,-4.),Vector3(6.72,1.34,-10.71),Vector3(8.08,1.63,-11.56)]
	var ends := [Vector3(3.6,1.73,-10.6),Vector3(7.15,1.32,-13.93),Vector3(10.66,1.79,-11.41)]
	var a: Vector3 = starts[shot]
	var b: Vector3 = ends[shot]
	var aim: Vector3 = [Vector3(9.,1.93,-12.),Vector3(10.32,1.35,-14.22),Vector3(12.33,1.78,-11.97)][shot]
	var qa := Basis.looking_at(aim-a).get_rotation_quaternion()
	var qb := Basis.looking_at(aim-b).get_rotation_quaternion()
	return Transform3D(Basis(qa.slerp(qb,t)),a.lerp(b,t))


func _record_tour():
	await _record_sequence("rodadas/V04/",_cut,_shot)


func _record_sequence(version: String, cut: Callable, path_at: Callable):
	var folder := cache+version+"quadros/"
	DirAccess.make_dir_recursive_absolute(folder)
	weather.speed_scale = 1.
	set_service("open")
	set_view(2)
	for shot in 3:
		cut.call(shot)
		for i in 36:
			await RenderingServer.frame_post_draw
		for i in 120:
			camera.transform = path_at.call(shot,.5-.5*cos(PI*i/119.))
			await RenderingServer.frame_post_draw
			var image := get_viewport().get_texture().get_image()
			var path := folder+"%03d.jpg"%(120*shot+i)
			if not valid_frame(image):
				push_error("Imagem saturada ou escura demais em "+path)
				return
			if image.save_jpg(path,.97) != OK:
				push_error("Falha ao salvar " + path)
				return
	print("Passeio gravado em ",folder)


func _ready():
	super._ready()
	if not capturing and not switches.is_empty() and switches[0] in DETAILS:
		inspect_bakery(DETAILS.find(switches[0]))


func capture_series():
	if not switches.is_empty() and switches[0] in DETAILS:
		inspect_bakery(DETAILS.find(switches[0]))
	var start := Time.get_ticks_msec()
	while Time.get_ticks_msec()-start < 3200:
		await RenderingServer.frame_post_draw
	if not switches.has("review"):
		await _still("")
		return
	for i in [0,1,2,8]:
		set_view(i)
		await _still(OUTPUT)
	for i in DETAILS.size():
		inspect_bakery(i)
		await _still(OUTPUT)
	for mode in ["closing","closed"]:
		set_service(mode)
		set_view(2)
		await _still(OUTPUT)
		inspect_bakery(0)
		await _still(OUTPUT)
	set_service("open")
	if switches.has("frames"):
		await _record_tour()


func _still(folder: String):
	for i in 42:
		await RenderingServer.frame_post_draw
	save_capture(folder)


func save_capture(folder := "",tag := ""):
	var suffix := "" if store.mode == "open" else "-"+store.mode
	var name_before: String = views[view]
	if detail >= 0:
		views[view] = DETAILS[detail]
	super.save_capture(folder,tag+suffix)
	views[view] = name_before


func smoke_test():
	var event := InputEventKey.new()
	event.pressed = true
	event.keycode = KEY_B
	for state in ["closing","closed","open"]:
		_unhandled_key_input(event)
		assert(store.mode == state)
		assert(store.terrace.visible == (state == "open"))
		assert(store.blinds[0].visible == (state == "closed"))
		assert(store.blinds[1].visible == (state == "closed"))
		assert(store.blinds[2].visible == (state != "open"))
		assert(store.door.position.z > 1.6 if state == "open" else is_zero_approx(store.door.position.z))
		var expected: float = {"open": .47, "closing": .215, "closed": .026}[state]
		for i in range(reflection_slot, reflection_slot+2):
			assert(is_equal_approx(source_colors[i].x,expected))
		assert(store.probe.visible == (state == "open"))
	# A última tomada cruza o trilho entre os batentes, longe das duas mesas.
	for i in 121:
		var eye := _shot(2,i/120.).origin
		assert(eye.z > -12.1 and eye.z < -10.7 and eye.x < 11.82)
	var cups := store.get_node("TurnedBarware") as MeshInstance3D
	for i in cups.mesh.get_surface_count():
		var buffers := cups.mesh.surface_get_arrays(i)
		var indices: PackedInt32Array = buffers[Mesh.ARRAY_INDEX] if buffers[Mesh.ARRAY_INDEX] != null else PackedInt32Array()
		if indices.size() > 0:
			assert(indices.has(0), "Malha indexada com vértices iniciais invisíveis")
	event.keycode = KEY_P
	for i in DETAILS.size():
		_unhandled_key_input(event)
		assert(detail == i)
	event.keycode = KEY_V
	_unhandled_key_input(event)
	await get_tree().create_timer(.35).timeout
	assert(camera.position.x > 2.)
	event.keycode = KEY_B
	_unhandled_key_input(event)
	assert(not tour.is_running() and store.mode == "closing" and view == 2)
	set_service("open")
	set_view(0)
	print("V04: três estados, cinco detalhes e passeio da padaria")
	await super.smoke_test()
