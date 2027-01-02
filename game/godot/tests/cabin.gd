# Headless test of the inside of the car: the driver's view comes last in the
# cycle, hides the painted body, and the wheel, needles, levers, mirrors and
# wipers follow the car. Without the mesh (outside git) the view is not offered.
# Every car in the game goes through it. Generate them first, in the repository root:
# node art/cars/coachwork/build.cjs.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/cabin.gd
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const DashPrints := preload("res://cars/cabin/dash_prints.gd")
const TRACK := "res://tracks/test_track.tscn"
const EYE_ROOM_M := 0.09
const WORLD := &"World"

var _failures: Array[String] = []
var _car: Node3D
var _cabin: Node3D
var _camera: Camera3D
var _model: Node3D


func _initialize() -> void:
	PlayerGarage.file = ""
	if not ClassDB.class_exists("DcCar"):
		_failures.append("class DcCar is not registered; was the extension built and imported?")
		_finish()
		return
	_run()


func _run() -> void:
	await _check_without_mesh()
	for car: Dictionary in (PlayerGarage.shared().get("garage") as RefCounted).call("cars"):
		await _check_car(car["id"])
	_finish()


func _check_car(id: String) -> void:
	(PlayerGarage.shared().get("garage") as RefCounted).call("drive", id)
	print("  ", id)
	var track := _open_track([])
	await _drive(0.3, 0.0, 0.0, 0.0)
	if _cabin.get("eye") == null:
		print("  sem malha gerada: o jogo ficou sem a vista de dentro")
	else:
		_model = _cabin.get("_model")
		await _check_view()
		await _check_controls()
		await _check_wipers()
		await _check_way_out()
	track.queue_free()
	await process_frame
	_expect(
		AudioServer.get_bus_effect_count(AudioServer.get_bus_index(WORLD)) == 0,
		"the sound stayed dull after the scene"
	)


func _check_without_mesh() -> void:
	var track := _open_track(["res://no_such_cabin.glb"])
	await process_frame
	_expect(int(_camera.call("view_count")) == 4, "offers the inside view without a mesh")
	_camera.call("set_view", 3)
	_expect(bool(_camera.call("is_hood_view")), "the hood should be last without a mesh")
	track.queue_free()
	await process_frame


func _check_view() -> void:
	var count := int(_camera.call("view_count"))
	_expect(count == 5, "%d views instead of 5" % count)
	_expect(not _cabin.visible, "the cabin is drawn while nobody is inside")
	_camera.call("set_view", count - 1)
	await _drive(0.1, 0.0, 0.0, 0.0)
	_expect(bool(_camera.call("is_cockpit_view")), "the last view should be the driver's seat")
	_expect(_cabin.visible and bool(_cabin.call("is_occupied")), "the cabin did not show up")
	_expect(not (_car.get_node("Body") as Node3D).visible, "the closed body is over the eyes")
	_expect(
		AudioServer.get_bus_effect_count(AudioServer.get_bus_index(WORLD)) == 1,
		"the cabin does not dull the sound"
	)
	var pictures := _model.find_children("*_mirror", "MeshInstance3D", true, false)
	_expect(pictures.size() == 3, "%d mirrors instead of 3" % pictures.size())


func _check_controls() -> void:
	var eye: Camera3D = _cabin.get("eye")
	var seat := (_model.get_node("DriverEye") as Node3D).position
	var wheel := _model.get_node("SteeringWheel") as Node3D
	var lever := _model.get_node("Handbrake") as Node3D
	var wheel_rest := wheel.basis
	var lever_rest := lever.basis
	var needle: Node3D = _cabin.get("_speed_needle")
	var resting := needle.rotation.z
	# A van takes its time.
	var share := 0.0
	for _i in 5:
		if share < 0.22:
			await _drive(4.0, 1.0, 0.0, 0.0)
			share = float(_car.call("speed_kmh")) / DashPrints.TOP_KMH
	_expect(share > 0.2, "the car did not get going")
	var error := absf(needle.rotation.z - DashPrints.needle_turn(share))
	_expect(error < deg_to_rad(4.0), "the speed needle is %.1f degrees off" % rad_to_deg(error))
	_expect(needle.rotation.z < resting - 0.5, "the speed needle turns the wrong way")
	_expect(eye.position.distance_to(seat) < EYE_ROOM_M, "the head left its place")
	var gear: Label3D = _cabin.get("_gear_text")
	_expect(gear.text == String(_car.call("gear_label")), "the dashboard shows another gear")

	# Positive steer turns left: the top of the wheel goes to the left.
	await _drive(0.8, 0.2, 0.0, 0.5)
	var top := wheel_rest.inverse() * (wheel.basis * Vector3.UP)
	var turned := rad_to_deg(atan2(-top.x, top.y))
	print("  volante: %.0f graus para a esquerda a %.0f km/h" % [turned, _speed()])
	_expect(top.x < -0.02, "the steering wheel does not follow a left turn")

	await _drive(1.0, 0.0, 0.0, 0.0, 1.0)
	var raised := lever_rest.get_rotation_quaternion().angle_to(
		lever.basis.get_rotation_quaternion()
	)
	_expect(raised > deg_to_rad(15.0), "the handbrake lever stayed down")
	var warning: Label3D = _cabin.get("_brake_text")
	_expect(warning.visible, "the handbrake lamp is off")
	_expect(eye.position.distance_to(seat) < EYE_ROOM_M, "the head left its place braking")


func _check_wipers() -> void:
	var wiper := _model.get_node("WiperL") as Node3D
	var rest := wiper.basis
	await _drive(0.5, 0.0, 0.0, 0.0)
	_expect(wiper.basis.is_equal_approx(rest), "the wipers run on dry glass")
	(_car.get_node("Body") as Node3D).call("set_weather", 1.0, 0.0)
	var widest := 0.0
	var strokes := [0]
	_cabin.connect("wiped", func() -> void: strokes[0] += 1)
	for i in 480:
		await physics_frame
		var swept := rest.get_rotation_quaternion().angle_to(wiper.basis.get_rotation_quaternion())
		widest = maxf(widest, swept)
	print("  limpadores: %d passadas em 4 s, até %.0f graus" % [strokes[0], rad_to_deg(widest)])
	_expect(widest > deg_to_rad(85.0), "the wipers do not sweep the glass")
	_expect(strokes[0] >= 4, "the wipers do not say when they move")
	(_car.get_node("Body") as Node3D).call("set_weather", 0.0, 0.0)
	await _drive(2.0, 0.0, 0.0, 0.0)
	_expect(wiper.basis.is_equal_approx(rest), "the wipers did not go back to rest")


func _check_way_out() -> void:
	var body := _car.get_node("Body") as Node3D
	Input.action_press("dc_look_back")
	await _drive(0.1, 0.0, 0.0, 0.0)
	_expect(body.visible and not _cabin.visible, "looking back should show the car from outside")
	Input.action_release("dc_look_back")
	await _drive(0.1, 0.0, 0.0, 0.0)
	_expect(_cabin.visible and not body.visible, "looking forward should return to the seat")
	_camera.call("set_view", 1)
	await _drive(0.1, 0.0, 0.0, 0.0)
	_expect(body.visible and not _cabin.visible, "the cabin stayed after leaving it")
	_expect(
		AudioServer.get_bus_effect_count(AudioServer.get_bus_index(WORLD)) == 0,
		"the sound stayed dull outside"
	)


func _open_track(cabin_paths: Array) -> Node:
	var track := (load(TRACK) as PackedScene).instantiate()
	_car = track.get_node("Car") as Node3D
	_car.set("player_controlled", false)
	_cabin = _car.get_node("Cabin") as Node3D
	if not cabin_paths.is_empty():
		_cabin.set("model_paths", PackedStringArray(cabin_paths))
	_camera = track.get_node("ChaseCamera") as Camera3D
	var garage: RefCounted = PlayerGarage.shared().get("garage")
	_car.get_node("Body").set("car_id", garage.call("driving"))
	root.add_child(track)
	_car.call("wear", garage)
	return track


func _drive(
	seconds: float, throttle: float, brake: float, steer: float, handbrake: float = 0.0
) -> void:
	for i in int(seconds * 120.0):
		_car.call("set_controls", throttle, brake, steer, handbrake)
		await physics_frame


func _speed() -> float:
	return float(_car.call("speed_kmh"))


func _expect(condition: bool, message: String) -> void:
	if not condition:
		_failures.append(message)


func _finish() -> void:
	if _failures.is_empty():
		print("OK: the driver's seat has working dials, wheel, levers, mirrors and wipers")
		quit(0)
		return
	for failure in _failures:
		printerr("FAIL: " + failure)
	quit(1)
