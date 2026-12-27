# Headless test of a day in the career: the pager answers to keys, controller and
# mouse; a job is taken from it, driven by the autopilot from pickup to drop and
# paid; a part is bought; the night brings a race against a rival; everything comes
# back from the file.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/career.gd -- map=<folder>
# The folder is as in tests/city.gd.
extends SceneTree

const SaveFile := preload("res://shared/save_file.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const CITY := "res://world/paulista.tscn"
const FILE := "user://career_test.toml"
const SETTINGS := "user://career_test_settings.cfg"
const DRIVE_S := 420.0
const RACE_S := 240.0
const PART := "exhaust/mall-tip"
const SLOT := "exhaust"

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _career: Node3D
var _life: RefCounted
var _garage: RefCounted
var _failures: Array[String] = []


func _initialize() -> void:
	if not ClassDB.class_exists("DcCareer"):
		_failures.append("class DcCareer is not registered; was the extension built and imported?")
		_finish()
		return
	_forget()
	PlayerCareer.file = FILE
	GameSettings.use(GameSettings.new(SETTINGS))
	PlayerCareer.follow_settings()
	var career := PlayerCareer.active()
	_life = career.get("life")
	_garage = (career.get("store") as RefCounted).get("garage")
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_car = _city.get_node("Car")
	_career = _city.get_node("Career")
	_car.set("player_controlled", false)
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			_world.set("folder", argument.substr(4))
	# The autopilot keeps to its line whatever is ahead; tests/traffic.gd has the
	# cars.
	_city.get_node("Traffic").set("most", 0)
	root.add_child(_city)
	_run.call_deferred()


func _run() -> void:
	if not bool(_world.call("is_open")):
		_failures.append("no map; pass map=<folder>")
		_finish()
		return
	_career.call("open_pager")
	_expect(not paused, "the pager should wait for the curtain")
	await _uncovered()
	await _check_pager()
	await _check_delivery()
	_check_shop()
	_check_file()
	await _earn(20000)
	await _check_race()
	_finish()


func _status(key: String) -> Variant:
	return (_life.call("status") as Dictionary)[key]


func _check_pager() -> void:
	_expect(_city.get("night") == _status("night"), "the sky should follow the career's clock")
	_career.call("open_pager")
	var pager: CanvasLayer = _career.get("_pager")
	var strip: Control = pager.get("_menu").get("strip")
	_expect(pager.visible and paused, "the pager should stop the game")
	var cards := strip.get_child_count()
	_expect(cards >= 3, "only %d cards on the pager" % cards)
	_expect(_career.get("_cues").playing, "the pager should beep")
	_expect(not (_city.get_node("Hud") as CanvasLayer).visible, "the HUD should step aside")
	_expect(strip.call("at_row") == 0, "the first card should be in turn")
	await _press_key(KEY_RIGHT)
	_expect(strip.call("at_row") == 1, "the right arrow should walk along the strip")
	await _press_pad(JOY_BUTTON_DPAD_LEFT)
	_expect(strip.call("at_row") == 0, "the controller should walk along the strip")
	# The maps on the cards are drawn a few frames apart.
	for _i in 60:
		await process_frame
	_expect(int(pager.get("_ways").call("waiting")) == 0, "a map was never drawn")
	for card: Button in strip.get_children():
		_expect(card.get("picture") != null, "%s has no picture" % card.get("title"))
	await _press_key(KEY_TAB)
	_expect(not pager.visible and not paused, "Tab should close the pager")
	_expect((_city.get_node("Hud") as CanvasLayer).visible, "the HUD should come back")
	_career.call("open_pager")
	await _press_pad(JOY_BUTTON_B)
	_expect(not pager.visible and not paused, "B should close the pager")


# By mouse: the first click brings a card into turn and picks it.
func _pick_first_job() -> void:
	_career.call("open_pager")
	var strip: Control = _career.get("_pager").get("_menu").get("strip")
	await process_frame
	var card := strip.get_child(0) as Control
	await _click(card.get_global_transform() * (card.size * 0.5))
	_expect(not paused, "picking a job should go on with the game")


# With a job under way, whoever only confirms goes on with it.
func _check_running() -> void:
	_career.call("open_pager")
	var strip: Control = _career.get("_pager").get("_menu").get("strip")
	_expect(strip.get_child_count() == 2, "a job under way should offer two answers")
	await _press_key(KEY_ENTER)
	_expect(not paused, "the first answer should close the pager")
	_expect(not (_life.call("delivery") as Dictionary).is_empty(), "confirming dropped the job")


func _check_delivery() -> void:
	var before: int = _status("balance_cents")
	await _pick_first_job()
	var job: Dictionary = _life.call("delivery")
	if job.is_empty():
		_expect(false, "no delivery was taken")
		return
	_expect(_career.get("_marker").visible, "the pickup should be marked")
	await _check_running()
	var mass := _car.mass
	await _drive_way("the pickup", func() -> bool: return _life.call("delivery")["loaded"])
	job = _life.call("delivery")
	if job.is_empty() or not job["loaded"]:
		return
	_expect(absf(_car.mass - mass - float(job["kg"])) < 0.1, "the cargo should weigh")
	await _drive_way("the drop", func() -> bool: return _life.call("delivery").is_empty())
	var earned: int = int(_status("balance_cents")) - before
	_expect(earned > int(job["pay_cents"]) / 2, "the delivery paid %d cents" % earned)
	_expect(int(_status("deliveries")) == 1, "the delivery should count")
	_expect(_career.get("_card").is_up(), "the result should be shown")
	var photo: Button = _career.get("_card").get("_card")
	_expect(photo.get("picture") is Texture2D, "the result should have a photo of the car")
	_expect(absf(_car.mass - mass) < 0.1, "the cargo should be out of the car")
	print("  %s: %d cents, condition %.2f" % [job["cargo"], earned, job["condition"]])


func _drive_way(place: String, done: Callable) -> void:
	var way: PackedVector3Array = _life.call(
		"way", _world, _car.global_position, -_car.global_basis.z
	)
	if way.size() < 2 or not bool(_car.call("follow_route", way, false)):
		_expect(false, "no way to %s" % place)
		return
	_car.call("limit_route_speed", 0.0, _car.call("route_length"), 60.0)
	var off := 0.0
	for _i in int(DRIVE_S * 120.0):
		await physics_frame
		off = maxf(off, _car.call("route_offset"))
		if bool(done.call()):
			_expect(off < 7.0, "%.1f m off the way to %s" % [off, place])
			_car.call("stop_autopilot")
			_car.call("set_controls", 0.0, 0.0, 0.0, 1.0)
			return
	var stuck := "at %.0f of %.0f m" % [_car.call("route_progress"), _car.call("route_length")]
	_expect(false, "never got to %s: %s" % [place, stuck])


func _check_shop() -> void:
	var price := 0
	for part: Dictionary in _garage.call("shelf", SLOT):
		if part["id"] == PART:
			price = int(part["price"]) * 100
	var dear := "exhaust/sport-muffler"
	var before: int = _status("balance_cents")
	_expect(int(_life.call("buy_part", _garage, dear)) > 0, "the shop gives credit")
	_expect(int(_status("balance_cents")) == before, "a part out of reach costs nothing")
	_expect(int(_life.call("buy_part", _garage, PART)) == 0, "the part should be sold")
	_garage.call("install", SLOT, PART)
	_expect(int(_status("balance_cents")) == before - price, "the part should cost its price")
	_expect(int(_life.call("buy_part", _garage, PART)) == 0, "a part is paid for once")
	_expect(int(_status("balance_cents")) == before - price, "a part is paid for once")


# Works, without the drives in between, until there is this much.
func _earn(wanted: int) -> void:
	for _job in 12:
		if int(_status("balance_cents")) >= wanted:
			return
		await _uncovered()
		_life.call("deliveries", _world, _car.global_position, -_car.global_basis.z)
		_career.call("_take_delivery", 0)
		for _stop in 2:
			var job: Dictionary = _life.call("delivery")
			if job.is_empty():
				break
			var place: Transform3D = job["target"]
			_world.call("load_around", place.origin)
			_city.call("place_car", place)
			for _i in 360:
				await physics_frame
				var now: Dictionary = _life.call("delivery")
				if now.is_empty() or now["loaded"] != job["loaded"]:
					break
		_expect((_life.call("delivery") as Dictionary).is_empty(), "a stop did not count")
	_expect(false, "twelve jobs did not pay %d cents" % wanted)


func _check_file() -> void:
	var again := PlayerCareer.new(FILE)
	var there: Dictionary = again.get("life").call("status")
	_expect(there == _life.call("status"), "the file should bring the career back")
	var garage: RefCounted = (again.get("store") as RefCounted).get("garage")
	_expect(
		garage.call("installed", SLOT) == _garage.call("installed", SLOT),
		"the file should bring the car back"
	)


func _check_race() -> void:
	while not bool(_status("night")):
		_life.call("wait")
	_career.call("_follow_clock")
	await _uncovered()
	_expect(bool(_city.get("night")), "it should be night in the streets")
	var ahead := -_car.global_basis.z
	var races: Array = _life.call("races", _world, _car.global_position, ahead)
	if races.is_empty():
		_expect(false, "nobody races tonight")
		return
	_check_rival_card()
	var stake: int = races[0]["stake_cents"]
	var before: int = _status("balance_cents")
	_career.call("_take_race", 0)
	var race: Dictionary = _life.call("race")
	if race.is_empty():
		_expect(false, "the race was refused with %d cents" % before)
		return
	_world.call("load_around", (race["start"] as Transform3D).origin)
	_city.call("place_car", race["start"])
	for _i in 2400:
		await physics_frame
		if int(_career.get("_stage")) == 4:
			break
	var rival: Node = _career.get("_rival")
	if rival == null:
		_expect(false, "the race did not start")
		return
	var opponent: RigidBody3D = rival.get("car")
	_expect(_car.global_position.distance_to(opponent.global_position) < 6.0, "no grid")
	var way: PackedVector3Array = race["way"]
	_car.call("race_route", way, 0.45, 1.0)
	# Slow enough to lose to the first rival, who drives the weakest car.
	_car.call("limit_route_speed", 0.0, _car.call("route_length"), 55.0)
	var off := 0.0
	var clock := 0.0
	for _i in int(RACE_S * 120.0):
		await physics_frame
		race = _life.call("race")
		if race.is_empty():
			break
		clock = race["clock_s"]
		if not bool(race["rival_home"]):
			off = maxf(off, opponent.call("route_offset"))
	_expect(race.is_empty(), "the race never ended")
	_expect(off < 7.0, "the rival went %.1f m off the way" % off)
	_expect(int(_status("balance_cents")) == before - stake, "a lost race costs the bet")
	print(
		"  %s took %.0f m; the race lasted %.0f s" % [races[0]["name"], races[0]["length_m"], clock]
	)


# The car of who is calling, from a studio that is not the garage's.
func _check_rival_card() -> void:
	_career.call("open_pager")
	var pager: CanvasLayer = _career.get("_pager")
	var here := func(card: Button) -> bool: return (card.get("over") as Callable).is_valid()
	_expect(
		(pager.get("_menu").get("strip") as Control).get_children().any(here),
		"no rival shows the car"
	)
	pager.call("close")


func _press_key(code: Key) -> void:
	for down: bool in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.pressed = down
		await _send(event)


func _press_pad(button: JoyButton) -> void:
	for down: bool in [true, false]:
		var event := InputEventJoypadButton.new()
		event.button_index = button
		event.pressed = down
		await _send(event)


func _send(event: InputEvent) -> void:
	Input.parse_input_event(event)
	await process_frame
	await process_frame


# In the pixels the game draws in, not in those of the window.
func _click(at: Vector2) -> void:
	for down: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.position = at
		event.pressed = down
		root.push_input(event, true)
		await process_frame
		await process_frame


func _uncovered() -> void:
	for _i in 2400:
		await physics_frame
		if not bool(_city.call("is_covered")):
			return
	_expect(false, "the curtain never opened")


func _expect(ok: bool, what: String) -> void:
	if not ok:
		_failures.append(what)


func _forget() -> void:
	SaveFile.flush()
	for path: String in [FILE, SETTINGS]:
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(path))


func _finish() -> void:
	PlayerCareer.close()
	_forget()
	for failure in _failures:
		printerr("FAIL: ", failure)
	if _failures.is_empty():
		print("OK: a job pays, the shop charges, the race is run and the file remembers")
	quit(0 if _failures.is_empty() else 1)
