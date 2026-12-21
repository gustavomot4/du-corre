extends Node3D

const Model := preload("res://road_model.gd")
const ANGLES := {
	"frente": Vector3(0., 1.06, -5.1),
	"perfil": Vector3(-6.15, 1.03, -.095),
	"traseira": Vector3(0., 1.06, 4.91),
	"tres-quartos": Vector3(-3.92, 1.51, -4.66),
}


func _ready() -> void:
	Model.full_hd(get_window())
	var camera := Camera3D.new()
	add_child(camera)
	camera.fov = 28.
	camera.make_current()
	var room := WorldEnvironment.new()
	var env := Environment.new()
	room.environment = env
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(.043, .052, .067).linear_to_srgb()
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	env.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	env.sky = Sky.new()
	var panels := ShaderMaterial.new()
	panels.shader = preload("res://panels.gdshader")
	env.sky.sky_material = panels
	env.tonemap_mode = Environment.TONE_MAPPER_ACES
	env.tonemap_exposure = .81
	env.ssao_enabled = true
	env.ssao_radius = .44
	env.ssao_intensity = 2.
	add_child(room)
	var sweep := MeshInstance3D.new()
	var plane := PlaneMesh.new()
	plane.size = Vector2(300., 300.)
	sweep.mesh = plane
	var floor_material := ShaderMaterial.new()
	floor_material.shader = preload("res://sweep.gdshader")
	sweep.material_override = floor_material
	add_child(sweep)
	var key := DirectionalLight3D.new()
	key.rotation_degrees = Vector3(-57., 32., 0.)
	key.light_energy = .63
	key.light_specular = .32
	key.shadow_enabled = true
	key.directional_shadow_max_distance = 15.
	key.light_angular_distance = 5.
	add_child(key)
	for road in [false, true]:
		var model := Model.new()
		var car := model.load_car(road)
		add_child(car)
		var folder := "after/" if road else "before/"
		for angle in ANGLES:
			camera.position = ANGLES[angle]
			camera.look_at(Vector3(0., .766, -.095))
			for i in 18:
				await RenderingServer.frame_post_draw
			Model.save_frame(get_viewport(), folder + angle + ".png")
		car.queue_free()
		await get_tree().process_frame
	if "studio_only" in OS.get_cmdline_user_args():
		print("OK: V08 review")
		get_tree().quit()
	else:
		get_tree().change_scene_to_file("res://avenue_drive.tscn")
