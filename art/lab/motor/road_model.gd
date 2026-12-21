extends RefCounted

const COLOR := Color("df4225")
const CORNERS := ["FL", "FR", "RL", "RR"]
var finish := preload("res://auto_finish.gd").new()
var wheels: Array[Node3D] = []
var calipers: Array[Node3D] = []


func load_car(road: bool) -> Node3D:
	var doc := GLTFDocument.new()
	var state := GLTFState.new()
	var file := "hatch-road.glb" if road else "hatch.glb"
	var path := ProjectSettings.globalize_path("res://../../lab/" + file)
	if doc.append_from_file(path, state) != OK:
		push_error(file)
		return null
	var root := doc.generate_scene(state) as Node3D
	finish.bind(root)
	if not finish.validate():
		push_error("Materiais incompletos em " + file)
	finish.paint(COLOR, 0., 0.)
	if road:
		for corner in CORNERS:
			wheels.append(root.get_node("Wheel" + corner))
			calipers.append(root.get_node("Body/Caliper" + corner))
		_plates(root.get_node("Body"))
		return root
	var aligned := Node3D.new()
	aligned.add_child(root)
	root.rotation.y = PI / 2.
	root.position.z = -.095
	_plates(aligned)
	return aligned


func _plates(body: Node3D) -> void:
	for front in [true, false]:
		var plate := Label3D.new()
		plate.text = "DU CORRE"
		plate.font_size = 96
		plate.outline_size = 0
		plate.pixel_size = .00065
		plate.modulate = Color("ebf2fb")
		plate.shaded = true
		plate.double_sided = false
		plate.position = Vector3(0., .35, -2.069) if front else Vector3(0., .368, 1.877)
		plate.rotation.y = PI if front else 0.
		body.add_child(plate)


func mount(car: RigidBody3D) -> void:
	var root := load_car(true)
	# Substituir apenas os filhos visuais da instância de bancada antes de DcCar.ready.
	for part in ["Body", "WheelFL", "WheelFR", "WheelRL", "WheelRR"]:
		var node := root.get_node(part)
		car.get_node(part).free()
		node.owner = null
		for child in node.find_children("*", "", true, false):
			child.owner = null
		root.remove_child(node)
		car.add_child(node)
	root.free()
	var hood := car.get_node("HoodCamera") as Camera3D
	hood.position = Vector3(-.29, 1.26, -.78)
	hood.rotation.x = deg_to_rad(-6.)
	hood.fov = 68.


func sync_calipers() -> void:
	for i in wheels.size():
		var axle := wheels[i].basis.x
		calipers[i].position = wheels[i].position
		calipers[i].rotation.y = atan2(-axle.z, axle.x)


static func full_hd(window: Window) -> void:
	window.content_scale_mode = Window.CONTENT_SCALE_MODE_VIEWPORT
	window.content_scale_size = Vector2i(1920, 1080)


static func save_frame(view: Viewport, name: String) -> void:
	var path := ProjectSettings.globalize_path("res://../../lab/rounds/V08/" + name)
	var image := view.get_texture().get_image()
	var result := image.save_png(path) if name.ends_with(".png") else image.save_jpg(path, .975)
	if result != OK:
		push_error("Falha ao salvar " + name)
