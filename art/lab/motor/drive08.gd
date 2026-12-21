extends "res://avenue_drive.gd"

const Model := preload("res://road_model.gd")
var _model := Model.new()
var _review := false
var _turn := 0
var _blink := 0.
var _last_surface := ""
var _fill := DirectionalLight3D.new()
var _probe := ReflectionProbe.new()
var _contact := MeshInstance3D.new()
var _shot := Camera3D.new()
var _test_time := 0.
var _min_y := INF
var _max_y := -INF
var _steer := 0.
var _spin := [false, false, false, false]
var _tested := false
var _display_lamps := false


func _enter_tree() -> void:
	_review = "review" in OS.get_cmdline_user_args()
	var car := get_node("Car") as RigidBody3D
	car.set("spec_path", "res://v08.toml")
	if _review:
		car.set("player_controlled", false)
	_model.mount(car)


func _ready() -> void:
	super._ready()
	add_child(_shot)
	_fill.light_cull_mask = CAR_LAYER
	_fill.light_color = Color("ffe8dc")
	_fill.light_specular = .32
	_fill.light_energy = .245
	_fill.light_volumetric_fog_energy = 0.
	_fill.rotation_degrees = Vector3(-36., -48., 0.)
	add_child(_fill)
	_probe.size = Vector3(22., 13., 38.)
	_probe.box_projection = true
	_probe.cull_mask = 1
	_probe.position = Vector3(1.75, 1.9, 0.)
	_probe.intensity = .85
	add_child(_probe)
	var footprint := PlaneMesh.new()
	footprint.size = Vector2(3.1, 5.2)
	var shadow := ShaderMaterial.new()
	shadow.shader = preload("res://contact.gdshader")
	footprint.material = shadow
	_contact.mesh = footprint
	_contact.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_contact.layers = CAR_LAYER
	add_child(_contact)
	if _review:
		Model.full_hd(get_window())
		_hud.visible = false
		_camera.process_mode = Node.PROCESS_MODE_DISABLED
		_shot.make_current()
		_car.call("set_controls", 0., 0., 0., 1.)
		_photos.call_deferred()


func _unhandled_key_input(event: InputEvent) -> void:
	super._unhandled_key_input(event)
	if event is InputEventKey and event.pressed and not event.echo:
		var signals := {KEY_J: -1, KEY_L: 1, KEY_K: 2}
		if event.keycode in signals:
			var selected := int(signals[event.keycode])
			_turn = 0 if selected == _turn else selected
			_blink = 0.


func _process(delta: float) -> void:
	super._process(delta)
	_model.sync_calipers()
	_ground_shadow()
	var surface := String(lab.get("condition"))
	if _fill.visible == is_day():
		_fill.visible = not is_day()
		_probe.visible = not is_day()
	if absf(_car.position.z - _probe.position.z) > 12.:
		_probe.position.z = _car.position.z
	if surface != _last_surface:
		_last_surface = surface
		var water := 1. if surface == "wet" else (.4 if surface == "damp" else 0.)
		_model.finish.paint(Model.COLOR, water, .55)
	_blink = fmod(_blink + delta, .8)
	if not _display_lamps:
		_model.finish.lights(not is_day(), not is_day(), float(_car.call("brake_light")),
				_turn if _blink < .4 else 0, bool(_car.call("reverse_light")))


func _ground_shadow() -> void:
	# Oclusão aproximada no plano dos quatro apoios. Não projetar no ar.
	_contact.visible = int(_car.call("wheels_in_contact")) == 4
	if not _contact.visible:
		return
	var w := _model.wheels
	var left := (w[0].global_position + w[2].global_position) * .5
	var right := (w[1].global_position + w[3].global_position) * .5
	var front := (w[0].global_position + w[1].global_position) * .5
	var center := (left + right) * .5
	var normal := (center - front).cross(right - left).normalized()
	_contact.position = center - normal * .285
	_contact.look_at(front - normal * .285, normal)


func _physics_process(delta: float) -> void:
	super._physics_process(delta)
	if not _drive_smoke:
		return
	_test_time += delta
	_model.sync_calipers()
	for i in 4:
		var wheel := _model.wheels[i]
		var caliper := _model.calipers[i]
		var center := wheel.position
		var z := -1.245 if i < 2 else 1.245
		var x := -.732 if i % 2 == 0 else .732
		if absf(center.x - x) > .001 or absf(center.z - z) > .001 or center.y > .3381:
			push_error("Pivô fora da ficha de ensaio " + str(center))
			get_tree().quit(1)
			return
		if not caliper.basis.x.is_equal_approx(wheel.basis.x) or caliper.basis.y.y < .999:
			push_error("Eixo da pinça " + caliper.name)
			get_tree().quit(1)
			return
		_min_y = minf(_min_y, center.y)
		_max_y = maxf(_max_y, center.y)
		_steer = maxf(_steer, absf(asin(wheel.basis.x.z)))
		if wheel.basis.y.y < -.8:
			_spin[i] = true
	if not _tested and _test_time > 7.:
		_tested = true
		if false in _spin or _steer < .01 or _max_y - _min_y < .005 or not $Car/Body.transform.is_equal_approx(Transform3D.IDENTITY):
			push_error("Giro, esterço, curso ou carroceria")
			get_tree().quit(1)
			return
		print("OK: V08 rig, four wheels, center y %.5f..%.5f, steer %.2f deg" % [
			_min_y, _max_y, rad_to_deg(_steer)])


func _look(offset: Vector3, target: Vector3, fov: float) -> void:
	_shot.fov = fov
	_shot.position = _car.position + offset
	_shot.look_at(_car.position + target)


func _still(key: String, count := 12) -> void:
	for i in count:
		await RenderingServer.frame_post_draw
	Model.save_frame(get_viewport(), "after/" + key + ".png")


func _photos() -> void:
	lab.call("set_day", true)
	set_surface_state("dry")
	_look(Vector3(-3.65, 1.13, -5.23), Vector3(0., .72, -.05), 28.)
	await _still("dia", 52)
	if int(_car.call("wheels_in_contact")) != 4:
		push_error("Contato antes do passeio")
		get_tree().quit(1)
		return
	print("V08: contact y ", _model.wheels.map(func(w): return w.global_position.y - .29))
	_look(Vector3(-4.1, 2.6, 10.), Vector3(0., .78, -1.), 32.)
	await _still("distancia")
	_look(Vector3(-2.08, .44, -1.95), Vector3(-.703, .417, -1.22), 32.)
	await _still("roda")
	set_surface_state("wet")
	lab.call("set_day", false)
	_look(Vector3(-3.2, 1.19, 4.48), Vector3(0., .8, -.1), 32.)
	await _still("noite", 20)
	_look(Vector3(3.45, .93, -4.85), Vector3(0., .73, -.22), 31.)
	await _still("chuva")
	_look(Vector3(1.52, 1.13, -2.48), Vector3(.46, .696, -1.73), 28.)
	await _still("gotas")
	$Car/HoodCamera.make_current()
	await _still("capo")
	_shot.make_current()
	_look(Vector3(-.24, 1.31, 4.9), Vector3(0., .824, 1.58), 31.)
	_display_lamps = true
	for key in ["lanterna", "freio", "seta", "re"]:
		_model.finish.lights(true, true, 1. if key == "freio" else 0., -1 if key == "seta" else 0, key == "re")
		await _still(key)
	_display_lamps = false
	if "frames" in OS.get_cmdline_user_args():
		await _film()
	print("OK: V08 review")
	get_tree().quit()


func _start_drive() -> void:
	# Mesma passagem da prova do adaptador, contornando o carro em (1.75, -54).
	var path := PackedVector3Array([
		Vector3(1.75, 0., 2.), Vector3(1.75, 0., -14.), Vector3(1.25, 0., -28.),
		Vector3(1.90, 0., -38.), Vector3(4.85, 0., -48.), Vector3(4.85, 0., -60.),
		Vector3(1.75, 0., -72.), Vector3(1.75, 0., -92.)])
	if not bool(_car.call("follow_route", path, false)):
		push_error("Falha na rota")
	_car.call("limit_route_speed", 0., float(_car.call("route_length")), 41.)


func _film() -> void:
	var speed := 0.
	for i in range(-14, 360):
		if i == 41:
			_start_drive()
		if i == 182 or i == 246:
			_turn = 1 if i == 182 else -1
			_blink = 0.
		if i == 221 or i == 290:
			_turn = 0
		if i < 114:
			var t := maxf(0., i / 114.)
			_look(Vector3(-3.95 + 2.6 * t, .8 + .49 * t, -4.6 - .95 * t), Vector3(0., .76, -.2), 31.)
		elif i < 201:
			var t := (i - 114.) / 87.
			_look(Vector3(-4.6, .72 + .36 * t, -1.75 + 4.15 * t), Vector3(0., .7, -.34), 38.)
		else:
			var t := (i - 201.) / 159.
			_look(Vector3(-2.6 + 3.25 * t, 1.09 + 1.65 * t, 4.6 + 1.8 * t), Vector3(0., .8, -1.2 * t), 34. + 6. * t)
		await RenderingServer.frame_post_draw
		if i >= 0:
			Model.save_frame(get_viewport(), "frames/%03d.jpg" % i)
		speed = maxf(speed, float(_car.call("speed_kmh")))
	print("V08: 360 frames, %.1f km/h, z %.1f m" % [speed, _car.position.z])
	if speed < 30. or _car.position.z > -60.:
		push_error("Rota incompleta")
