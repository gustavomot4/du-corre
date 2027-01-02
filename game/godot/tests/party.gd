# Headless test of the race with friends on one computer: made-up controllers and the
# keyboard come in, pick cars and get ready; each one moves only its own car; a lost
# controller stops the race; a lap driven by the cars themselves ends in a result, and
# leaving gives the window back.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/party.gd
extends SceneTree

const Trip := preload("res://shared/trip.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const RACE_S := 170.0
## The device of each person: 0 and 2 are controllers, -1 is the keyboard.
const FIRST := 0
const SECOND := 2
const KEYS := -1

var _failures: Array[String] = []
var _party: Node3D


func _initialize() -> void:
	if not ClassDB.class_exists("DcCircuitRace"):
		_failures.append("DcCircuitRace is not registered; was the extension built and imported?")
		_finish()
		return
	GameSettings.use(GameSettings.new("user://party_test_settings.cfg"))
	PlayerGarage.file = ""
	PlayerCareer.file = "user://party_test_career.toml"
	_run()


func _run() -> void:
	change_scene_to_file(Trip.PARTY)
	while current_scene == null or current_scene.name != "CircuitParty":
		await process_frame
	_party = current_scene
	await _frames(5)
	await _check_joining()
	await _check_wheels()
	await _check_view()
	await _check_lost_controller()
	await _check_race()
	await _check_rivals()
	await _check_leaving()
	_finish()


func _racers() -> Array:
	return _party.get("racers")


func _check_joining() -> void:
	await _tap(SECOND, "left")
	_expect(_racers().is_empty(), "only A should bring somebody in")
	for device: int in [FIRST, SECOND, KEYS]:
		await _tap(device, "ok")
	await _tap(SECOND, "ok")
	var seats := _racers().map(func(r: Dictionary) -> String: return r["seat"])
	_expect(seats == ["pad0", "pad2", "keys"], "wrong people came in: %s" % [seats])
	_expect(bool(_racers()[1]["ready"]), "a second A should say ready")
	await _tap(SECOND, "back")
	_expect(not bool(_racers()[1]["ready"]), "B should take the ready back")

	var before: int = _racers()[1]["model"]
	var others := [_racers()[0]["model"], _racers()[2]["model"]]
	await _tap(SECOND, "right")
	_expect(int(_racers()[1]["model"]) == before + 1, "right should bring the next car")
	_expect(others == [_racers()[0]["model"], _racers()[2]["model"]], "somebody else's car changed")
	await _tap(SECOND, "up")
	_expect(int(_racers()[1]["paint"]) == 0, "up should change the paint")

	await _tap(FIRST, "ok")
	await _tap(FIRST, "ok")
	_expect(_party.get("race") == null, "it should not start before everybody is ready")
	var laps: int = _party.get("laps")
	await _tap(FIRST, "left")
	_expect(int(_party.get("laps")) == 1 and laps > 1, "the first person picks the laps")
	_expect(int(_party.get("rivals_wanted")) == 3, "there should be three rivals to begin with")
	await _tap(FIRST, "down")
	_expect(int(_party.get("rivals_wanted")) == 0, "the first person can send the rivals away")
	await _tap(SECOND, "ok")
	await _tap(KEYS, "ok")
	await _tap(SECOND, "ok")
	_expect(_party.get("race") == null, "only the first person starts the race")

	# Leaving moves the others up, and coming back takes the last place.
	await _tap(SECOND, "back")
	await _tap(SECOND, "back")
	_expect(_racers().size() == 2 and _racers()[1]["seat"] == "keys", "B twice should leave")
	await _tap(SECOND, "ok")
	await _tap(SECOND, "ok")
	await _frames(30)
	await _tap(FIRST, "ok")
	_expect(_party.get("race") != null, "with everybody ready it should start")
	_expect(root.disable_3d, "with the window split the whole of it should not draw a street")


func _check_wheels() -> void:
	var from := _places()
	_hold(SECOND, 1.0)
	await _seconds(2.0)
	_expect(_moved(from).max() < 0.5, "nobody moves before the start: %s" % [_moved(from)])
	while float(_race("clock")) < 0.0:
		await physics_frame
	# Out of the way of the one who starts right behind.
	var front: RigidBody3D = _racers()[0]["car"]
	front.global_position += Vector3(0, 0, -40)
	from = _places()
	await _seconds(2.0)
	var moved := _moved(from)
	_expect(moved[2] > 5.0, "the controller should move its car: %s" % [moved])
	_expect(moved[0] < 0.5 and moved[1] < 0.5, "it moved somebody else's car: %s" % [moved])
	_hold(SECOND, 0.0)
	_hold(KEYS, 1.0)
	from = _places()
	await _seconds(2.0)
	moved = _moved(from)
	_expect(moved[1] > 5.0 and moved[0] < 0.5, "the keyboard has its own car: %s" % [moved])
	_hold(KEYS, 0.0)


# A car right behind another is left out of that one's screen, and of no other.
func _check_view() -> void:
	var front: RigidBody3D = _racers()[0]["car"]
	var back: RigidBody3D = _racers()[1]["car"]
	var cameras: Array = _party.get("_cameras")
	var layer := 1 << 9
	_expect((cameras[0] as Camera3D).cull_mask & layer != 0, "nobody is in the way yet")
	var was := back.global_transform
	back.global_transform = front.global_transform.translated_local(Vector3(0, 0, 4.4))
	await _frames(8)
	_expect((cameras[0] as Camera3D).cull_mask & layer == 0, "the car behind blocks the view")
	_expect((cameras[2] as Camera3D).cull_mask & layer != 0, "it is in nobody else's way")
	var body: Array = back.get_node("Body").find_children("*", "MeshInstance3D", true, false)
	_expect(not body.is_empty() and body[0].layers == layer, "the car is not on its own layer")
	back.global_transform = was
	await _frames(8)
	_expect((cameras[0] as Camera3D).cull_mask & layer != 0, "it should come back into view")


func _check_lost_controller() -> void:
	Input.joy_connection_changed.emit(SECOND, false)
	await _frames(3)
	_expect(paused, "the race should wait for a lost controller")
	var clock := float(_race("clock"))
	await _frames(60)
	_expect(is_equal_approx(clock, _race("clock")), "the clock runs while paused")
	await _tap(FIRST, "ok")
	_expect(not paused, "anybody should be able to go on")
	await _tap(KEYS, "back")
	_expect(paused, "Esc should pause")
	await _tap(KEYS, "back")
	await _tap(KEYS, "down")
	_expect(_party.get("_menu").call("current") == "RECOMEÇAR", "the pause does not walk")
	await _tap(KEYS, "ok")
	_expect(not paused and float(_race("clock")) < 0.0, "it should count again")


func _check_race() -> void:
	var track: Node = _party.get("_track")
	for racer: Dictionary in _racers():
		racer["car"].set("player_controlled", false)
		racer["car"].call("follow_route", track.call("route_points"), true)
	var time := 0.0
	var told := {}
	while not bool(_race("is_over")) and time < RACE_S:
		await _seconds(0.1)
		time += 0.1
		for i in 3:
			told[_party.get("_huds")[i].call("saying")] = i
	_expect(bool(_race("is_over")), "nobody finished in %.0f s" % time)
	await _frames(3)
	var order: Array = _race("order")
	_expect(order.size() == 3, "wrong order: %s" % [order])
	var last := 0.0
	for who: int in order:
		var home: float = _party.get("race").call("standing", who)["home_s"]
		_expect(home >= last, "the order does not follow the times")
		last = home
	_expect(told.get("VOCÊ LEVOU", -1) == order[0], "the winner should be told: %s" % [told])
	_expect(_party.get("_menu").call("current") == "REVANCHE", "the result should be up")
	print("lap of the three: %.1f s for the last" % last)


func _check_rivals() -> void:
	await _tap(KEYS, "down")
	await _tap(KEYS, "ok")
	_expect(_party.get("race") == null, "it should go back to picking cars")
	_expect(_racers().size() == 3, "everybody should still be there")
	for device: int in [FIRST, SECOND, KEYS]:
		await _tap(device, "ok")
	await _tap(FIRST, "up")
	await _tap(FIRST, "ok")
	var rivals: Array = _party.get("rivals")
	_expect(rivals.size() == 3, "three rivals should have come")
	var level := 0.0
	for racer: Dictionary in _racers():
		level += float(racer["garage"].call("figures")["rating"]) / 3.0
	for rival: Dictionary in rivals:
		var share := float(rival["rating"]) / level
		print("rival %s: %s, %.0f %% of the level" % [rival["step"], rival["id"], share * 100.0])
		_expect(share > 0.7 and share < 1.35, "a rival is far from the level of the people")
		_expect((rival["step"] == "above") == (share > 1.05), "it is not %s" % rival["step"])
	var cars := rivals.map(func(r: Dictionary) -> Node: return r["car"])
	var from := cars.map(func(car: Node3D) -> Vector3: return car.global_position)
	await _seconds(8.0)
	for i in cars.size():
		var far: float = from[i].distance_to(cars[i].global_position)
		_expect(far > 40.0, "a rival went only %.0f m in five seconds" % far)
	_expect(_moved(_places()).max() < 0.1, "nobody touched the controllers")
	_expect(_party.get("race").call("standing", 0)["place"] > 3, "the rivals should be ahead")
	# One of them ends up in the grass on its roof: it has to come back by itself.
	var car: RigidBody3D = cars[0]
	car.global_transform = Transform3D(Basis(Vector3.BACK, PI), car.global_position + Vector3.UP)
	await _seconds(5.0)
	_expect(car.global_basis.y.y > 0.7, "a rival on its roof should be put back")
	await _tap(KEYS, "back")
	await _tap(KEYS, "up")
	await _tap(KEYS, "up")
	_expect(_party.get("_menu").call("current") == "TROCAR DE CARRO", "wrong way in the pause")
	await _tap(KEYS, "ok")
	_expect(_party.get("rivals").is_empty(), "the rivals should go when people pick again")


func _check_leaving() -> void:
	for device: int in [FIRST, SECOND, KEYS]:
		await _tap(device, "back")
	_expect(_racers().is_empty(), "everybody should have left")
	await _tap(KEYS, "back")
	while current_scene == null or current_scene.name != "Title":
		await process_frame
	# Let the title finish building its viewports before the test shuts down.
	var end := Time.get_ticks_msec() + 60000
	while not current_scene.get("_seen") and Time.get_ticks_msec() < end:
		await process_frame
	_expect(current_scene.call("is_open"), "title did not resume after the race")
	await _frames(60)
	_expect(not root.disable_3d, "the window should draw the street again")
	unload_current_scene()
	await _frames(10)


# --- Hands


func _tap(device: int, intent: String) -> void:
	for pressed: bool in [true, false]:
		if device == KEYS:
			var key := InputEventKey.new()
			key.physical_keycode = {
				"ok": KEY_ENTER,
				"back": KEY_ESCAPE,
				"up": KEY_UP,
				"down": KEY_DOWN,
				"left": KEY_LEFT,
				"right": KEY_RIGHT,
			}[intent]
			key.pressed = pressed
			Input.parse_input_event(key)
		else:
			var button := InputEventJoypadButton.new()
			button.device = device
			button.button_index = {
				"ok": JOY_BUTTON_A,
				"back": JOY_BUTTON_B,
				"up": JOY_BUTTON_DPAD_UP,
				"down": JOY_BUTTON_DPAD_DOWN,
				"left": JOY_BUTTON_DPAD_LEFT,
				"right": JOY_BUTTON_DPAD_RIGHT,
			}[intent]
			button.pressed = pressed
			Input.parse_input_event(button)
		await _frames(2)


func _hold(device: int, throttle: float) -> void:
	if device == KEYS:
		var key := InputEventKey.new()
		key.physical_keycode = KEY_W
		key.pressed = throttle > 0.0
		Input.parse_input_event(key)
		return
	var trigger := InputEventJoypadMotion.new()
	trigger.device = device
	trigger.axis = JOY_AXIS_TRIGGER_RIGHT
	trigger.axis_value = throttle
	Input.parse_input_event(trigger)


# --- Small things


func _race(what: String) -> Variant:
	return (_party.get("race") as RefCounted).call(what)


func _places() -> Array:
	return _racers().map(func(r: Dictionary) -> Vector3: return r["car"].global_position)


func _moved(from: Array) -> Array:
	var now := _places()
	return range(from.size()).map(func(i: int) -> float: return from[i].distance_to(now[i]))


func _frames(count: int) -> void:
	for i in count:
		await process_frame


func _seconds(time: float) -> void:
	for i in int(time * 120.0):
		await physics_frame


func _expect(right: bool, message: String) -> void:
	if not right:
		_failures.append(message)


func _finish() -> void:
	for failure in _failures:
		printerr("FAIL: ", failure)
	if _failures.is_empty():
		print("OK: people race each other, each on their own screen and controller")
	quit(0 if _failures.is_empty() else 1)
