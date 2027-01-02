# Headless test of the title screen: it opens on a live stage with the car still, its
# pages come and go, each mode brings its own car, the first card hands the car to the
# player, and the way to the garage and back returns to the same spot. Without a map (as
# in CI) the stage is the circuit.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/title.gd
extends SceneTree

const SaveFile := preload("res://shared/save_file.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Trip := preload("res://shared/trip.gd")
const SETTINGS := "user://title_test_settings.cfg"
const CAREER := "user://title_test_career.toml"
const BUILD_MS := 60000

var _failures: Array[String] = []


func _initialize() -> void:
	if not ClassDB.class_exists("DcCar"):
		_failures.append("class DcCar is not registered; was the extension built and imported?")
		_finish()
		return
	GameSettings.use(GameSettings.new(SETTINGS))
	PlayerCareer.file = CAREER
	PlayerGarage.file = ""
	_run()


func _run() -> void:
	change_scene_to_file(Trip.TITLE)
	await _until("Title")
	var title := current_scene
	_expect(title.get("_car") == null, "the curtain should be up before the street is built")
	await _built(title)
	var car: RigidBody3D = title.get("_car")
	var hud: CanvasLayer = title.get("_hud")
	await _frames(60)
	_expect(bool(title.call("is_open")), "the menu should be up")
	_expect(not hud.visible, "the HUD should wait for the drive")
	_expect(car.linear_velocity.length() < 0.3, "the car should stand still")
	_expect(root.get_camera_3d() == title.get_node("Camera"), "the title camera should be on")
	await _check_pages(title)
	await _check_races(title)
	await _check_modes(title, car)

	title.call("play")
	await _frames(300)
	_expect(not bool(title.call("is_open")) and hud.visible, "the card should start the drive")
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


func _check_pages(title: Node) -> void:
	var strip: Control = title.get("_menu").get("strip")
	var first := strip.get_child_count()
	_expect(first >= 3 and int(strip.call("at_row")) >= 0, "no card is in turn at the start")
	strip.call("focus_title", "AJUSTES")
	await _press("ui_accept")
	_expect(title.call("page") == "image", "the settings should open")
	await _press("ui_cancel")
	_expect(title.call("page") == "main", "Esc should come back from the settings")
	_expect(strip.get_child_count() == first, "the first page came back with other cards")
	await _press("ui_cancel")
	_expect(title.call("page") == "leave", "Esc should ask before leaving the game")
	await _press("ui_accept")
	_expect(title.call("page") == "main", "the first answer should be to stay")


func _check_races(title: Node) -> void:
	var strip: Control = title.get("_menu").get("strip")
	var setting: String = GameSettings.shared().call("value", GameSettings.MODE)
	strip.call("focus_title", "CORRIDA RÁPIDA")
	await _press("ui_accept")
	_expect(title.call("page") == "quick", "quick race should lead to courses")
	var courses := strip.get_child_count()
	_expect(courses > 0, "the test circuit should work even without a city")
	strip.call("focus_title", "PISTA DE TESTE")
	_expect(strip.call("at_row") == courses - 1, "the test circuit should be last")
	var shoulder := InputEventJoypadButton.new()
	shoulder.button_index = JOY_BUTTON_RIGHT_SHOULDER
	for down: bool in [true, false]:
		shoulder.pressed = down
		Input.parse_input_event(shoulder)
		await process_frame
	_expect(title.call("page") == "split", "the shoulder should switch to split screen")
	_expect(strip.get_child_count() == courses, "both tabs should offer the same courses")
	_expect(strip.call("at_row") == courses - 1, "switching tabs should keep the course")
	await _press("ui_cancel")
	_expect(title.call("page") == "main", "Esc should leave the course picker")
	await _press("ui_accept")
	_expect(title.call("page") == "split", "the split-screen card should reopen its tab")
	await _press("ui_cancel")
	_expect(GameSettings.shared().call("value", GameSettings.MODE) == setting, "mode changed")
	_expect(not has_meta(&"quick_track"), "browsing the courses must not start a race")


# Whoever stops on a mode sees its car; whoever only passes by changes nothing.
func _check_modes(title: Node, car: Node) -> void:
	var stage: Node = title.get("_stage")
	if not stage.has_node("Career"):
		return
	var strip: Control = title.get("_menu").get("strip")
	var settings := GameSettings.shared()
	for step: Array in [["CARREIRA", "career"], ["LIVRE", "free"], ["CARREIRA", "career"]]:
		strip.call("focus_title", "AJUSTES")
		strip.call("focus_title", step[0])
		await _frames(60)
		_expect(settings.call("value", GameSettings.MODE) == step[1], "%s did not come" % step[0])
		_expect((PlayerCareer.active() != null) == (step[1] == "career"), "another career")
		var garage: RefCounted = PlayerGarage.shared().get("garage")
		var look: Dictionary = car.get_node("Body").get("look")
		_expect(look["car"] == garage.call("driving"), "the car on the street is another one")


func _press(action: String) -> void:
	for down: bool in [true, false]:
		var event := InputEventAction.new()
		event.action = action
		event.pressed = down
		Input.parse_input_event(event)
		await process_frame
		await process_frame


func _until(scene: String) -> void:
	var late := Time.get_ticks_msec() + BUILD_MS
	while Time.get_ticks_msec() < late:
		await physics_frame
		if current_scene != null and str(current_scene.name) == scene:
			return
	_expect(false, "%s did not open" % scene)


# The street comes behind the curtain, while other threads work.
func _built(title: Node) -> void:
	var late := Time.get_ticks_msec() + BUILD_MS
	while title.get("_car") == null and Time.get_ticks_msec() < late:
		await process_frame
	_expect(title.get("_car") != null, "the street never came")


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
