# Fotos de fundo das propostas de menu: garagem, cidade à noite e peças soltas, sem o menu
# por cima. Usa garagem, carreira e ajustes de mentira: nunca abre os arquivos do jogador.
#
# onde=garagem|cidade|pista|rodas  sai=<pasta>
# fotos="nome|giro:altura:dist[:x:y:z]|luz|farol|encaixe=id,...|olho|cobre x:cobre y"
# Na garagem, `luz` é a parte da luz da sala (0 a 1), `farol` acende o carro e `olho` é a
# peça vista de dentro do carro. Na cidade, `rua=`, `hora=` e `tempo=` valem para
# todas, `luz` são os segundos de espera e "placar" no lugar do giro usa a câmera do jogo com o HUD.
extends SceneTree

const PG := preload("res://shared/garage/player_garage.gd")
const PC := preload("res://shared/career/player_career.gd")
const GS := preload("res://shared/settings/game_settings.gd")
const WheelMeshes := preload("res://cars/wheel_meshes.gd")

var opt := {"cor": "farol", "carro": "gole", "pecas": "", "rua": "Rua Augusta", "hora": "21.5"}
var garage: RefCounted
var store: RefCounted


func _initialize() -> void:
	# O dono pode estar jogando ao lado, e o controle dele não é para cá.
	Input.set("ignore_joypad_on_unfocused_application", true)
	for a in OS.get_cmdline_user_args():
		var kv := a.split("=", true, 1)
		if kv.size() > 1:
			opt[kv[0]] = kv[1]
	PC.file = "user://menu_fundo.toml"
	GS.use(GS.new("user://menu_fundo.cfg"))
	GS.shared().call("choose", GS.GRAPHICS, "top")
	GS.shared().call("choose", GS.POLICE, "off")
	store = PG.new("")
	PG.use(store)
	garage = store.get("garage")
	garage.call("drive", opt["carro"])
	garage.call("set_paint", opt["cor"])
	put_on(opt["pecas"])
	run.call_deferred()


func put_on(parts: String) -> void:
	for pair in parts.split(",", false):
		var kv := pair.split("=")
		if kv[0] == "neon-cor":
			garage.call("set_tint", "neon", kv[1])
		elif not bool(garage.call("install", kv[0], kv[0] + "/" + kv[1])):
			print("quadros SEM PECA ", pair)


func run() -> void:
	match opt["onde"]:
		"garagem":
			await in_garage()
		"cidade":
			await in_city()
		"pista":
			await on_track()
		"rodas":
			await wheels()
	PC.close()
	for e: String in ["toml", "cfg"]:
		DirAccess.remove_absolute(ProjectSettings.globalize_path("user://menu_fundo." + e))
	quit()


func in_garage() -> void:
	PC.follow_settings()
	PG.use(store)
	var room := (load("res://garage/garage.tscn") as PackedScene).instantiate()
	root.add_child(room)
	(room.get_node("Screen") as CanvasLayer).visible = false
	await wait(50)
	var camera := room.get_node("Camera") as Camera3D
	var car := room.get_node("Car")
	for line in (opt["fotos"] as String).split(";", false):
		var p := (line + "|||||||").split("|")
		if not p[4].is_empty():
			put_on(p[4])
			store.call("dress", car)
			car.call("park")
		(room.get_node("Workshop") as Node).call("dim", float(p[2]) if p[2] else 1.0)
		car.get_node("Body").set("running_lights", p[3] == "1")
		var free := p[6].split_floats(":")
		camera.call("set_covered", Vector2(free[0], free[1]) if free.size() > 1 else Vector2.ZERO)
		if p[5].is_empty():
			var v := p[1].split_floats(":")
			var at := Vector3(v[3], v[4], v[5]) if v.size() > 5 else Vector3(0, 0.62, 0)
			camera.call("look", at, v[0], v[1], v[2])
		else:
			room.set("_shot", p[5])
			room.call("_point")
			await wait(20)
		camera.call("jump")
		await wait(int(opt.get("espera", "45")))
		await shot(p[0])


func in_city() -> void:
	var city := (load("res://world/paulista.tscn") as PackedScene).instantiate()
	city.get_node("World").set("folder", opt["map"])
	city.set("hour", float(opt["hora"]))
	city.set("weather", opt.get("tempo", "wet"))
	city.set("start_name", opt["rua"])
	root.add_child(city)
	var car: RigidBody3D = city.get_node("Car")
	car.set("player_controlled", false)
	while bool(city.call("is_covered")):
		await process_frame
	print("quadros ruas ", city.call("start_names"))
	var hud: CanvasLayer = city.get_node("Hud")
	var game_eye := root.get_camera_3d()
	var eye := Camera3D.new()
	eye.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	eye.far = 3000.0
	root.add_child(eye)
	for line in (opt["fotos"] as String).split(";", false):
		var p := (line + "|||||||").split("|")
		if p[3].begins_with("anda"):
			var world := city.get_node("World")
			var way: Variant = world.call(
				"route_along", opt["rua"], car.global_position, -car.global_basis.z
			)
			car.call("follow_route", way, false)
		var by_game := p[1] == "placar"
		if not p[4].is_empty():
			GS.shared().call("choose", GS.SPEEDOMETER, p[4])
			GS.shared().call("choose", GS.MAP, p[4])
		hud.visible = by_game
		var v := p[1].split_floats(":")
		for i in int(maxf(float(p[2]), 0.3) * 60.0):
			if by_game:
				game_eye.make_current()
			else:
				eye.make_current()
				aim(eye, car, v)
			await process_frame
		await shot(p[0])


func on_track() -> void:
	var track := (load("res://tracks/circuit.tscn") as PackedScene).instantiate()
	root.add_child(track)
	(track.get_node("Hud") as CanvasLayer).visible = false
	var car: RigidBody3D = track.get_node("Car")
	car.set("player_controlled", false)
	var eye := Camera3D.new()
	eye.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	eye.far = 3000.0
	root.add_child(eye)
	for line in (opt["fotos"] as String).split(";", false):
		var p := line.split("|")
		for i in 60:
			eye.make_current()
			aim(eye, car, p[1].split_floats(":"))
			await process_frame
		await shot(p[0])


# giro:altura:dist[:alvo x:alvo y:alvo z:lente:desvio x:desvio y], em volta do carro.
# O desvio empurra o quadro sem girar a câmera, em partes da tela.
func aim(eye: Camera3D, car: Node3D, v: PackedFloat64Array) -> void:
	var at := car.get_global_transform_interpolated()
	var target := at * (Vector3(v[3], v[4], v[5]) if v.size() > 5 else Vector3(0, 0.7, 0))
	eye.fov = v[6] if v.size() > 6 else 40.0
	var yaw := deg_to_rad(v[0])
	var pitch := deg_to_rad(v[1])
	var back := Vector3(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch)) * v[2]
	eye.look_at_from_position(target + at.basis * back, target)
	var tall := 2.0 * tan(deg_to_rad(eye.fov) * 0.5) * v[2]
	eye.h_offset = -tall * 16.0 / 9.0 * (v[7] if v.size() > 7 else 0.0)
	eye.v_offset = -tall * (v[8] if v.size() > 8 else 0.0)


# Cada roda sozinha, com fundo transparente, para a vitrine de peças.
func wheels() -> void:
	var view := SubViewport.new()
	view.size = Vector2i(560, 560)
	view.transparent_bg = true
	view.own_world_3d = true
	view.msaa_3d = Viewport.MSAA_8X
	view.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	root.add_child(view)
	var world := WorldEnvironment.new()
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0, 0, 0, 0)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color("9fb4d8")
	env.ambient_light_energy = 0.35
	env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	var sky := Sky.new()
	var paint := ProceduralSkyMaterial.new()
	paint.sky_top_color = Color("dfe8f5")
	paint.sky_horizon_color = Color("6d7a90")
	paint.ground_horizon_color = Color("2a3140")
	paint.ground_bottom_color = Color("0a0d12")
	sky.sky_material = paint
	env.sky = sky
	env.tonemap_mode = Environment.TONE_MAPPER_ACES
	world.environment = env
	view.add_child(world)
	for lamp: Array in [
		[Vector3(-35, 60, 0), Color("ffffff"), 1.7], [Vector3(20, 150, 0), Color("6298ee"), 0.8]
	]:
		var light := DirectionalLight3D.new()
		light.rotation_degrees = lamp[0]
		light.light_color = lamp[1]
		light.light_energy = lamp[2]
		view.add_child(light)
	var eye := Camera3D.new()
	eye.fov = 24.0
	view.add_child(eye)
	eye.look_at_from_position(Vector3(1.42, 0.1, -0.52), Vector3(0.02, 0, 0))
	var tyre := MeshInstance3D.new()
	var rubber := StandardMaterial3D.new()
	rubber.albedo_color = Color("17191d")
	rubber.roughness = 0.82
	view.add_child(tyre)
	for style: String in WheelMeshes.WHEELS:
		var rim: float = WheelMeshes.BIG_RIM if style in WheelMeshes.BIG else WheelMeshes.RIM
		var ring := TorusMesh.new()
		ring.inner_radius = rim - 0.004
		ring.outer_radius = WheelMeshes.TYRE
		ring.rings = 96
		ring.ring_segments = 32
		ring.material = rubber
		tyre.mesh = ring
		# O toro é um círculo na seção; o pneu é mais largo que alto.
		var wide := WheelMeshes.TYRE_HALF * 2.0 / (WheelMeshes.TYRE - rim)
		tyre.basis = Basis(Vector3.BACK, PI * 0.5) * Basis.from_scale(Vector3(1, wide, 1))
		var wheel := MeshInstance3D.new()
		wheel.mesh = WheelMeshes.wheel(style)
		view.add_child(wheel)
		await wait(6)
		await RenderingServer.frame_post_draw
		view.get_texture().get_image().save_png("%s/roda-%s.png" % [opt["sai"], style])
		wheel.queue_free()
		await wait(1)
	print("quadros rodas prontas")


func shot(name: String) -> void:
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_jpg("%s/%s.jpg" % [opt["sai"], name], 0.95)
	print("quadros foto ", name)


func wait(n: int) -> void:
	for _i in n:
		await process_frame
