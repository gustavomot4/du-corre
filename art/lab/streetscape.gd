extends "res://district.gd"

const ROUND_DIR := "rounds/V06/"
const STREET_VIEWS := {
	"stop": [Vector3(-3.65,1.63,5.55), Vector3(-7.98,1.56,8.55)],
	"route": [Vector3(-5.24,1.51,8.02), Vector3(-8.43,1.45,7.94)],
	"line": [Vector3(-4.45,3.46,1.08), Vector3(-7.55,5.91,-8.23)],
	"transformer": [Vector3(4.75,5.05,-36.7), Vector3(7.45,6.46,-40.25)],
	"span": [Vector3(4.88,7.03,-20.76), Vector3(7.82,6.38,-32.15)],
	"understory": [Vector3(-4.2,1.6,1.7), Vector3(-7.9,5.3,-2.31)],
	"pruning": [Vector3(1.73,7.43,-13.93), Vector3(8.,6.52,-18.33)],
	"rail": [Vector3(-4.63,1.38,3.72), Vector3(-7.31,1.24,.42)],
	"boulevard": [Vector3(2.8,3.4,5.6), Vector3(-6.8,5.9,-7.3)],
	"commute": [Vector3(-5.46,1.49,12.7), Vector3(-5.53,1.97,.2)]
}
var grid := preload("res://power_grid.gd").new()
var grove := preload("res://canopy.gd").new()
var furniture := preload("res://furniture.gd").new()
var inspection_view := -1


func measurements_dir() -> String:
	return ROUND_DIR


func lamp_lens(_side: int, _index: int, fallback: Material) -> Material:
	return fallback


func power_line(side: int, wall: Material, iron: Material, led: Material):
	grid.build_side(self,side,wall,iron,led)


func railings(iron: Material):
	furniture.build(self,iron)


func trees():
	grove.build(self)


func is_canopy(node: Node) -> bool:
	return node.is_in_group("v06_canopy")


func _shelter_bounds() -> Vector4:
	var p := furniture.roof_center
	var half := furniture.roof_size * .5
	return Vector4(p.x,p.z,half.x,half.y)


func assemble():
	var bounds := _shelter_bounds()
	for m in paving:
		m.set_shader_parameter("stop_bounds",bounds)
	weather.draw_pass_1.material.set_shader_parameter("stop_bounds",bounds)
	weather.draw_pass_1.material.set_shader_parameter("stop_height",furniture.roof_center.y)
	super.assemble()


func set_day(enabled: bool):
	super.set_day(enabled)
	var p := furniture.light_position
	road.set_shader_parameter("stop_light",Vector4(p.x,p.y,p.z,.035 if enabled else 1.))


func pose(index: int):
	inspection_view = -1
	super.pose(index)


func inspect_furniture(index: int):
	set_view(0)
	inspection_view = index
	var shot: Array = STREET_VIEWS.values()[index]
	camera_at(shot[0],shot[1])
	weather.position = Vector3(0,9,camera.position.z)


func _unhandled_key_input(event: InputEvent):
	if not capturing and event.is_pressed() and not event.is_echo() and event.keycode == KEY_M:
		inspect_furniture((inspection_view+1)%STREET_VIEWS.size())
	else:
		super._unhandled_key_input(event)


func _ready():
	super._ready()
	if not capturing and not switches.is_empty() and switches[0] in STREET_VIEWS:
		inspect_furniture(STREET_VIEWS.keys().find(switches[0]))


func save_capture(folder := "", tag := ""):
	var original: String = views[view]
	if inspection_view >= 0:
		views[view] = STREET_VIEWS.keys()[inspection_view]
	super.save_capture(folder,tag)
	views[view] = original


func _expose_street(folder: String):
	# Descartar o histórico temporal do enquadramento anterior.
	for i in 12:
		await RenderingServer.frame_post_draw
	save_capture(folder)


func capture_series():
	if not switches.is_empty():
		var id: String = switches[0]
		if id in STREET_VIEWS:
			inspect_furniture(STREET_VIEWS.keys().find(id))
		elif id in ANGLES:
			inspect_street(ANGLES.find(id))
		elif id in DETAILS:
			inspect_bakery(DETAILS.find(id))
	grove.set_wind_time(1.5)
	var start := Time.get_ticks_msec()
	while Time.get_ticks_msec()-start < 3600:
		await RenderingServer.frame_post_draw
	if not switches.has("review"):
		await _expose_street(ROUND_DIR)
		return
	var folder := ROUND_DIR+"after/"
	for i in [0,1]:
		set_view(i)
		await _expose_street(folder)
	for id in ["avenue","return"]:
		inspect_street(ANGLES.find(id))
		await _expose_street(folder)
	for daylight in [false,true]:
		set_surface("dry" if daylight else "wet")
		set_day(daylight)
		for i in STREET_VIEWS.size():
			inspect_furniture(i)
			await _expose_street(folder)
	set_day(false)
	set_surface("wet")
	if switches.has("frames"):
		await _record_sequence(ROUND_DIR,_survey_cut,_survey_shot)


func _survey_shot(i: int, t: float) -> Transform3D:
	var a: Vector3 = [Vector3(-3.42,1.78,1.93),Vector3(3.11,3.48,-34.1),Vector3(-.75,4.08,5.6)][i]
	var b: Vector3 = [Vector3(-4.72,1.65,7.71),Vector3(4.71,6.92,-38.2),Vector3(-3.46,1.97,-9.72)][i]
	var aim: Vector3 = [Vector3(-7.96,1.54,8.55),Vector3(7.42,6.22,-40.33),Vector3(-6.21,4.1,-17.4)][i]
	var eye := a.lerp(b,t)
	if capturing:
		# A progressão da câmera é senoidal. O vento segue o tempo, sem desacelerar nos cortes.
		grove.set_wind_time(i*4. + acos(clampf(1.-2.*t,-1.,1.))/PI*119./30.)
	return Transform3D(Basis.looking_at(aim-eye),eye)


func _survey_cut(i: int):
	camera.transform = _survey_shot(i,0.)
	weather.position = Vector3(0,9,[6.,-37.,-4.][i])


func smoke_test():
	assert(grid.validate(self), "Rede elétrica inválida")
	assert(furniture.validate(self), "Mobiliário fora da faixa reservada")
	assert(grove.validate(self), "Poda, distância ou coordenadas das árvores inválidas")
	var event := InputEventKey.new()
	event.pressed = true
	event.keycode = KEY_M
	set_view(0)
	for i in STREET_VIEWS.size()+1:
		_unhandled_key_input(event)
		assert(inspection_view == i%STREET_VIEWS.size() and camera.transform.is_finite())
	set_view(0)
	for m in paving:
		assert(m.get_shader_parameter("stop_bounds") == _shelter_bounds())
	assert(weather.draw_pass_1.material.get_shader_parameter("stop_bounds") == _shelter_bounds())
	assert(is_equal_approx(weather.draw_pass_1.material.get_shader_parameter("stop_height"),furniture.roof_center.y))
	for state in [true,false]:
		set_day(state)
		var source: Vector4 = road.get_shader_parameter("stop_light")
		assert(is_equal_approx(source.w,.035 if state else 1.))
		assert(sun.shadow_enabled == (state and not switches.has("no-shadows")))
	print("V06: ", STREET_VIEWS.size()," vistas novas, abrigo, chuva, luz e sombras")
	await super.smoke_test()
