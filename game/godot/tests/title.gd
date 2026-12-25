# Headless test of the title screen: it opens on a live stage with the car
# still, its pages come and go, BORA hands the car to the player, and the way
# to the garage and back returns to the same spot. Without a map (as in CI)
# the stage is the circuit.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/title.gd
extends SceneTree

const SaveFile := preload("res://shared/save_file.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Trip := preload("res://shared/trip.gd")
const SETTINGS := "user://title_test_settings.cfg"
const CAREER := "user://title_test_career.toml"

var _failures: Array[String] = []


func _initialize() -> void:
	if not ClassDB.class_exists("DcCar"):
		_failures.append("class DcCar is not registered; was the extension built and imported?")
		_finish()
		return
	GameSettings.use(GameSettings.new(SETTINGS))
	PlayerCareer.file = CAREER
	PlayerGarage.use(PlayerGarage.new(""))
	_run()


func _run() -> void:
	change_scene_to_file(Trip.TITLE)
	await _until("Title")
	var title := current_scene
	var car: RigidBody3D = title.get("_car")
	var hud: CanvasLayer = title.get("_hud")
	await _frames(60)
	_expect(bool(title.call("is_open")), "the menu should be up")
	_expect(not hud.visible, "the HUD should wait for the drive")
	_expect(car.linear_velocity.length() < 0.3, "the car should stand still")
	_expect(root.get_camera_3d() == title.get_node("Camera"), "the title camera should be on")
	title.call("_show", "settings")
	await _frames(2)
	_expect(title.get("_lists")["settings"].visible, "the settings should open")
	title.call("_show", "main")
	await _check_cars(title, car)

	title.call("play")
	await _frames(300)
	_expect(not bool(title.call("is_open")) and hud.visible, "BORA should start the drive")
	_expect(bool(car.get("player_controlled")), "the player should have the car")
	_expect(root.get_camera_3d() == title.get("_chase"), "the driving camera should be on")

	var stage: String = (title.get("_stage") as Node).scene_file_path
	var ahead := car.global_transform.translated(-car.global_basis.z * 3.0)
	car.global_transform = ahead
	await _frames(30)
	var left := car.global_position
	Trip.to_garage(self, car)
	await _until("Garage")
	await _frames(20)
	current_scene.call("leave")
	await _until("City" if stage == Trip.CITY else "Circuit")
	_expect(current_scene.scene_file_path == stage, "the garage should lead back to the street")
	await _frames(90)
	var back := current_scene.get_node("Car") as Node3D
	var off := Vector2(back.global_position.x - left.x, back.global_position.z - left.z).length()
	_expect(off < 1.0, "the car came back %.1f m away" % off)
	_finish()


# A career starts with the choice of a car, and only of the ones to start with.
func _check_cars(title: Node, car: Node) -> void:
	var garage: RefCounted = PlayerGarage.shared().get("garage")
	var first := str(garage.call("driving"))
	var seen := {}
	for _i in 4:
		title.call("_step_car", 1)
		await _frames(2)
		seen[garage.call("driving")] = true
		var look: Dictionary = car.get_node("Body").get("look")
		_expect(look["car"] == garage.call("driving"), "the car on the street is another one")
	if PlayerCareer.active() == null:
		_expect(seen.size() == (garage.call("cars") as Array).size(), "not every car is free")
	else:
		_expect(seen.has("seta") and seen.has("hatch"), "the first cars are %s" % [seen.keys()])
		_expect(not seen.has("gole"), "the dear car came for free")
	while str(garage.call("driving")) != first:
		title.call("_step_car", 1)
	await _frames(2)


func _until(scene: String) -> void:
	for _i in 1200:
		await physics_frame
		if current_scene != null and str(current_scene.name) == scene:
			return
	_expect(false, "%s did not open" % scene)


func _frames(count: int) -> void:
	for _i in count:
		await physics_frame


func _expect(ok: bool, what: String) -> void:
	if not ok:
		_failures.append(what)


func _finish() -> void:
	PlayerCareer.close()
	SaveFile.flush()
	for path: String in [SETTINGS, CAREER]:
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(path))
	if _failures.is_empty():
		print("OK: the title screen starts the drive and finds the way back")
		quit(0)
		return
	for failure in _failures:
		printerr("FAIL: ", failure)
	quit(1)
