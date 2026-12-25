# Contact sheets of the workshop parts on the cars, one row per combination and one
# column per point of view, to look at how each part sits on the sheet metal. Opens a
# window and uses the graphics card; never touches the player's files.
#
#   godot --path game/godot --script <this file> -- out=<folder> sheets=<sheet>;<sheet>
#   sheet = <file name>|<car>|<views>|<row>+<row>, row = <label>=<slot/part>,<slot/part>
# A row without parts is the car as it left the factory. `cell=640x400` sizes each photo.
extends SceneTree

const CAR := preload("res://cars/test_hatch.tscn")
## Eye and target of each view. `F`, `R` and `W` stand for the front end, the rear end
## and the widest point of the body; z is counted from there.
const VIEWS := {
	"rear34": [["W", 1.2, 0.75, "R", 2.0], ["", 0.25, 0.42, "R", -0.35]],
	"rearlow": [["", 0.9, 0.22, "R", 2.2], ["", 0.1, 0.36, "R", 0.0]],
	"pipe": [["", -1.25, 0.34, "R", 0.95], ["", -0.45, 0.28, "R", -0.08]],
	"pipeside": [["W", -3.0, 0.30, "R", 0.1], ["", -0.4, 0.33, "R", -0.15]],
	"rearunder": [["", 0.75, -0.9, "R", 1.0], ["", 0.0, 0.3, "R", -0.35]],
	"rearedge": [["W", 1.9, 0.5, "R", -0.15], ["W", -0.1, 0.42, "R", -0.4]],
	"front34": [["W", 1.2, 0.75, "F", -2.0], ["", 0.25, 0.42, "F", 0.35]],
	"frontlow": [["", 0.9, 0.22, "F", -2.2], ["", 0.1, 0.36, "F", 0.0]],
	"frontside": [["W", 2.6, 0.35, "F", 0.2], ["", 0.5, 0.40, "F", 0.4]],
	"frontunder": [["", 0.75, -0.9, "F", -1.0], ["", 0.0, 0.3, "F", 0.4]],
	"frontedge": [["W", 1.2, 0.62, "F", 1.0], ["W", -0.12, 0.45, "F", 0.4]],
	"side": [["W", 4.6, 0.45, "", 0.0], ["", 0.0, 0.45, "", 0.0]],
	"flank": [["W", 0.75, 0.55, "R", 0.9], ["W", -0.05, 0.28, "", 0.3]],
	"sill": [["W", 0.9, 0.16, "", 0.75], ["W", -0.12, 0.27, "", -0.25]],
	"sillunder": [["W", 0.6, -0.75, "", 0.9], ["W", -0.2, 0.2, "", 0.0]],
	"wheelf": [["W", 1.5, 0.62, "", -2.35], ["W", -0.15, 0.38, "", -1.2]],
	"wheelr": [["W", 1.5, 0.62, "", 2.25], ["W", -0.15, 0.38, "", 1.2]],
	"wheeltop": [["W", 0.42, 1.15, "", -2.0], ["W", -0.05, 0.42, "", -1.2]],
	"hood34": [["W", 0.5, 1.65, "F", -1.3], ["", 0.0, 0.85, "F", 0.8]],
	"hoodside": [["W", 1.6, 1.0, "F", 0.3], ["", 0.2, 0.86, "F", 0.8]],
	"hoodrear": [["W", 0.6, 1.5, "", -0.2], ["", 0.1, 0.85, "F", 0.8]],
	"wing34": [["W", 1.0, 1.9, "R", 1.7], ["", 0.0, 1.15, "R", -0.4]],
	"wingside": [["W", 2.4, 1.35, "R", 0.0], ["", 0.4, 1.2, "R", -0.3]],
	"wingrear": [["", 0.15, 1.25, "R", 2.6], ["", 0.0, 1.15, "R", 0.0]],
	"wingfront": [["W", 0.8, 1.75, "", -0.2], ["", 0.1, 1.25, "R", -0.5]],
	"roof34": [["W", 1.5, 2.1, "", -1.9], ["", 0.0, 1.4, "", 0.4]],
	"roofside": [["W", 2.6, 1.55, "", 0.4], ["", 0.0, 1.45, "", 0.4]],
	"rooflow": [["W", 0.8, 1.55, "", 1.9], ["", 0.1, 1.42, "", 0.3]],
	"left34": [["W", -4.6, 0.7, "R", 1.2], ["", -0.3, 0.45, "", 0.5]],
	"exit": [["W", -2.9, 0.35, "", 1.35], ["W", -1.72, 0.2, "", 0.65]],
	"right34": [["W", 3.0, 0.7, "R", 1.2], ["", 0.3, 0.45, "", 0.5]],
	"exitright": [["W", 1.3, 0.35, "", 1.35], ["W", 0.0, 0.2, "", 0.65]],
	"exitrightunder": [["W", 0.9, -0.6, "", 1.3], ["W", 0.0, 0.2, "", 0.6]],
	"exitunder": [["W", -2.5, -0.6, "", 1.3], ["W", -1.75, 0.2, "", 0.6]],
}

var _args := {}
var _cell := Vector2i(640, 400)
var _camera := Camera3D.new()


func _initialize() -> void:
	for text in OS.get_cmdline_user_args():
		_args[text.get_slice("=", 0)] = text.substr(text.find("=") + 1)
	if _args.has("cell"):
		var size: String = _args["cell"]
		_cell = Vector2i(int(size.get_slice("x", 0)), int(size.get_slice("x", 1)))
	_run.call_deferred()


func _run() -> void:
	root.content_scale_mode = Window.CONTENT_SCALE_MODE_DISABLED
	var room := _room()
	var sheets: String = _args["sheets"]
	if sheets.begins_with("@"):
		sheets = FileAccess.get_file_as_string(sheets.substr(1)).strip_edges().replace("\n", ";")
	for text in sheets.split(";", false):
		await _sheet(room, text.split("|"))
	quit()


func _sheet(room: Node3D, order: PackedStringArray) -> void:
	var car := CAR.instantiate() as RigidBody3D
	car.set("player_controlled", false)
	car.get_node("Body").set("car_id", order[1])
	room.add_child(car)
	var views := order[2].split(",")
	var rows := order[3].split("+")
	var sheet := Image.create_empty(
		_cell.x * views.size(), _cell.y * rows.size(), false, Image.FORMAT_RGB8
	)
	for row in rows.size():
		var garage := ClassDB.instantiate("DcGarage") as RefCounted
		garage.call("drive", order[1])
		for part in rows[row].get_slice("=", 1).split(",", false):
			garage.call("install", part.get_slice("/", 0), part)
		car.call("wear", garage)
		car.get_node("Body").call("dress", garage.call("look"))
		car.call("park")
		(car.get_node("Body/ContactShadow") as Node3D).visible = false
		for i in 90:
			await physics_frame
		for column in views.size():
			_look(car, VIEWS[views[column]])
			for i in 3:
				await process_frame
			await RenderingServer.frame_post_draw
			var photo := root.get_texture().get_image()
			photo.convert(Image.FORMAT_RGB8)
			photo.resize(_cell.x, _cell.y, Image.INTERPOLATE_LANCZOS)
			sheet.blit_rect(
				photo, Rect2i(Vector2i.ZERO, _cell), Vector2i(column * _cell.x, row * _cell.y)
			)
	sheet.save_jpg("%s/%s.jpg" % [_args["out"], order[0]], 0.9)
	print("prancha ", order[0], ": ", " / ".join(rows))
	car.queue_free()
	await process_frame


func _look(car: Node3D, view: Array) -> void:
	var box := AABB(Vector3(0, 0.5, 0), Vector3.ZERO)
	for part in car.get_node("Body").get_children():
		if part.name.begins_with("pintura") and not part.name.contains("_"):
			box = (part as MeshInstance3D).get_aabb()
	var spots: Array[Vector3] = []
	for spot: Array in view:
		var across: float = box.end.x if spot[0] == "W" else 0.0
		var along: float = {"F": box.position.z, "R": box.end.z, "": 0.0}[spot[3]]
		spots.append(car.to_global(Vector3(across + spot[1], spot[2], along + spot[4])))
	_camera.look_at_from_position(spots[0], spots[1])


# An overcast yard, with light from below too: what is under the car has to show.
func _room() -> Node3D:
	var room := Node3D.new()
	root.add_child(room)
	var sky := ProceduralSkyMaterial.new()
	sky.sky_top_color = Color(0.45, 0.52, 0.62)
	sky.sky_horizon_color = Color(0.72, 0.75, 0.78)
	sky.ground_horizon_color = Color(0.72, 0.75, 0.78)
	sky.ground_bottom_color = Color(0.62, 0.62, 0.62)
	var scene := WorldEnvironment.new()
	scene.environment = Environment.new()
	scene.environment.background_mode = Environment.BG_SKY
	scene.environment.sky = Sky.new()
	scene.environment.sky.sky_material = sky
	scene.environment.tonemap_mode = Environment.TONE_MAPPER_ACES
	scene.environment.ssao_enabled = true
	room.add_child(scene)
	for turn: Vector3 in [Vector3(-48, 150, 0), Vector3(-35, -40, 0), Vector3(50, 20, 0)]:
		var light := DirectionalLight3D.new()
		light.rotation_degrees = turn
		light.light_energy = 0.9 if turn.y > 100.0 else 0.45
		light.shadow_enabled = turn.y > 100.0
		room.add_child(light)
	var mesh := PlaneMesh.new()
	mesh.size = Vector2(60, 60)
	var paint := StandardMaterial3D.new()
	paint.albedo_color = Color(0.5, 0.5, 0.48)
	mesh.material = paint
	var ground := MeshInstance3D.new()
	ground.mesh = mesh
	room.add_child(ground)
	var body := StaticBody3D.new()
	var shape := CollisionShape3D.new()
	shape.shape = WorldBoundaryShape3D.new()
	body.add_child(shape)
	room.add_child(body)
	_camera.fov = 32.0
	_camera.near = 0.03
	room.add_child(_camera)
	_camera.current = true
	root.msaa_3d = Viewport.MSAA_4X
	return room
