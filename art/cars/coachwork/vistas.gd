# Photographs one car from fixed places, to compare it with pictures of the real one while
# it is being drawn. It needs the meshes and the sheet of the car, and nothing else: not
# the showroom, not a new build of the bridge. Opens a small window off the screen and uses
# the graphics card; never touches the player's files.
#
#   godot --path game/godot --script <this file> -- car=<id> out=<folder>
#       [views=side,front,...] [paint=c8102e] [lit] [parts=diet/bones,seats/shell]
# `side`, `left`, `front`, `rear` and `top` have no perspective: SCALE pixels are one metre, the
# middle of the axles is in the middle of the picture, and the ground at GROUND_PX from the
# bottom. Every other view is a photograph. Without `views` it takes them all. `parts` puts
# parts of the workshop on, and then the car has to be in the showroom already.
extends SceneTree

const CAR := preload("res://cars/test_hatch.tscn")
const SIZE := Vector2i(1200, 760)
const SCALE := 220.0
const GROUND_PX := 120.0
## Where the camera looks from, in the directions of the car.
const FLAT := {
	"side": Vector3.RIGHT,
	"left": Vector3.LEFT,
	"front": Vector3.FORWARD,
	"rear": Vector3.BACK,
	"top": Vector3.UP,
}
## Eye, target and angle of view. `F` and `R` stand for the front and the rear end, `W` for the
## widest point and `H` for the roof: what follows is counted from there.
const PHOTOS := {
	"front34": [["W", 2.1, 1.25, "F", -3.1], ["", 0.0, 0.62, "", -0.35], 34.0],
	"rear34": [["W", 2.1, 1.35, "R", 3.1], ["", 0.0, 0.64, "", 0.35], 34.0],
	"left34": [["W", -5.4, 0.95, "F", -2.6], ["", 0.0, 0.60, "", -0.15], 34.0],
	"chase": [["", 0.0, 2.0, "R", 4.6], ["", 0.0, 0.9, "", 0.0], 42.0],
	"face": [["", 0.0, 0.75, "F", -3.0], ["", 0.0, 0.62, "F", 0.0], 34.0],
	"back": [["", 0.0, 0.95, "R", 3.0], ["", 0.0, 0.75, "R", 0.0], 34.0],
	"lamp": [["W", -0.05, 0.85, "F", -1.35], ["W", -0.30, 0.62, "F", 0.15], 30.0],
	"tail": [["W", 0.10, 1.00, "R", 1.35], ["W", -0.25, 0.78, "R", -0.1], 32.0],
	"wheel": [["W", 1.6, 0.62, "", -1.9], ["W", -0.1, 0.42, "", -1.1], 32.0],
	"roof": [["W", 1.9, 2.9, "", -2.3], ["", 0.0, 1.0, "", 0.1], 36.0],
}
## Seen from the driver's head: where the eyes turn to, and the angle of view.
const INSIDE := {
	"cabin": [Vector3(0.0, -0.10, -1.0), 72.0],
	"dash": [Vector3(0.0, -0.42, -1.0), 50.0],
	"console": [Vector3(0.55, -0.62, -1.0), 54.0],
	"passenger": [Vector3(1.0, -0.20, -0.45), 74.0],
	"behind": [Vector3(0.45, -0.18, 1.0), 76.0],
}

var _args := {}
var _camera := Camera3D.new()
var _car: RigidBody3D


func _initialize() -> void:
	for text in OS.get_cmdline_user_args():
		_args[text.get_slice("=", 0)] = text.get_slice("=", 1)
	root.size = SIZE
	root.position = Vector2i(-4000, -4000)
	_run.call_deferred()


func _run() -> void:
	root.content_scale_mode = Window.CONTENT_SCALE_MODE_DISABLED
	var id: String = _args["car"]
	_room()
	_car = CAR.instantiate() as RigidBody3D
	_car.set("player_controlled", false)
	var sheet := ProjectSettings.globalize_path("res://../data/cars/%s.toml" % id)
	_car.set("spec_path", sheet)
	_car.get_node("Body").set("car_id", id)
	root.add_child(_car)
	var garage := ClassDB.instantiate("DcGarage") as RefCounted
	var parts := String(_args.get("parts", "")).split(",", false)
	garage.call("drive", "hatch" if parts.is_empty() else id)
	for part in parts:
		garage.call("install", part.get_slice("/", 0), part)
	var look: Dictionary = (garage.call("look") as Dictionary).duplicate(true)
	look["car"] = id
	(look["tints"] as Dictionary)["body"] = Color(_args.get("paint", "b9bcc0"))
	var body := _car.get_node("Body")
	body.call("dress", look)
	body.call("stand", _args.has("lit"))
	for i in 150:
		await physics_frame
	_car.freeze = true
	var all := FLAT.keys() + PHOTOS.keys() + INSIDE.keys()
	for view: String in String(_args.get("views", ",".join(all))).split(",", false):
		if FLAT.has(view):
			_measure(view)
		elif PHOTOS.has(view):
			_photograph(PHOTOS[view])
		elif not _sit(INSIDE[view]):
			continue
		for i in 6:
			await process_frame
		await RenderingServer.frame_post_draw
		var photo := root.get_texture().get_image()
		photo.convert(Image.FORMAT_RGB8)
		photo.save_jpg("%s/%s-%s.jpg" % [_args["out"], id, view], 0.92)
	print("OK: ", id)
	quit()


func _measure(view: String) -> void:
	_stand_outside()
	_camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	_camera.size = SIZE.y / SCALE
	var way: Vector3 = FLAT[view]
	var middle := Vector3(0.0, (SIZE.y * 0.5 - GROUND_PX) / SCALE, 0.0)
	if view == "top":
		middle = Vector3.ZERO
	_camera.look_at_from_position(
		_car.to_global(middle + way * 12.0),
		_car.to_global(middle),
		Vector3.LEFT if view == "top" else Vector3.UP
	)


func _photograph(view: Array) -> void:
	_stand_outside()
	_camera.projection = Camera3D.PROJECTION_PERSPECTIVE
	_camera.fov = view[2]
	var box := _box()
	var spots: Array[Vector3] = []
	for spot: Array in view.slice(0, 2):
		var across: float = box.end.x if spot[0] == "W" else 0.0
		var along: float = {"F": box.position.z, "R": box.end.z, "": 0.0}[spot[3]]
		# A van or a pickup needs somebody further away.
		var height := maxf(box.end.y / 1.43, 1.0)
		spots.append(_car.to_global(Vector3(across + spot[1], spot[2] * height, along + spot[4])))
	_camera.look_at_from_position(spots[0], spots[1])


func _sit(view: Array) -> bool:
	var cabin := _car.get_node("Cabin")
	if not cabin.call("prepare"):
		return false
	cabin.call("visit", true)
	(_car.get_node("Body") as Node3D).visible = false
	var eye := cabin.get("eye") as Camera3D
	_camera.projection = Camera3D.PROJECTION_PERSPECTIVE
	_camera.fov = view[1]
	_camera.cull_mask = eye.cull_mask
	var at := eye.global_position
	_camera.look_at_from_position(at, at + _car.global_basis * (view[0] as Vector3))
	return true


func _stand_outside() -> void:
	(_car.get_node("Body") as Node3D).visible = true
	(_car.get_node("Cabin") as Node3D).visible = false


func _box() -> AABB:
	var box := AABB()
	for part in _car.get_node("Body").get_children():
		if part.name.begins_with("pintura") and not part.name.contains("_"):
			box = (part as MeshInstance3D).get_aabb()
	return box


# An overcast yard, with light from below too: what is under the car has to show.
func _room() -> void:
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
	root.add_child(scene)
	for turn: Vector3 in [Vector3(-48, 150, 0), Vector3(-35, -40, 0), Vector3(50, 20, 0)]:
		var light := DirectionalLight3D.new()
		light.rotation_degrees = turn
		light.light_energy = 0.9 if turn.y > 100.0 else 0.45
		light.shadow_enabled = turn.y > 100.0
		root.add_child(light)
	var mesh := PlaneMesh.new()
	mesh.size = Vector2(60, 60)
	var paint := StandardMaterial3D.new()
	paint.albedo_color = Color(0.5, 0.5, 0.48)
	mesh.material = paint
	var ground := MeshInstance3D.new()
	ground.mesh = mesh
	root.add_child(ground)
	var floor_body := StaticBody3D.new()
	var shape := CollisionShape3D.new()
	shape.shape = WorldBoundaryShape3D.new()
	floor_body.add_child(shape)
	root.add_child(floor_body)
	_camera.near = 0.03
	root.add_child(_camera)
	_camera.current = true
	root.msaa_3d = Viewport.MSAA_4X
