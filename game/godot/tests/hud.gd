# Headless HUD test on the circuit: Copo is the default, every speedometer and
# map pair follows the car, the pause menu changes and saves the choice, and a
# damaged settings file falls back to the default.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/hud.gd
extends SceneTree

const TRACK := "res://tracks/circuit.tscn"
const FILE := "user://hud_test_settings.cfg"
const FrameLog := preload("res://shared/frame_log.gd")
const FrameCounter := preload("res://shared/frame_counter.gd")
const LOG := "user://hud_test_log.txt"
const GameSettings := preload("res://shared/settings/game_settings.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")

var _car: RigidBody3D
var _hud: CanvasLayer
var _menu: CanvasLayer
var _settings: RefCounted
var _failures: Array[String] = []


func _initialize() -> void:
	if not ClassDB.class_exists("DcCar"):
		_failures.append("class DcCar is not registered; was the extension built and imported?")
		_finish()
		return
	DirAccess.remove_absolute(ProjectSettings.globalize_path(FILE))
	_settings = GameSettings.new(FILE)
	GameSettings.use(_settings)
	PlayerGarage.file = ""
	var track := (load(TRACK) as PackedScene).instantiate()
	_car = track.get_node("Car") as RigidBody3D
	_car.set("player_controlled", false)
	_hud = track.get_node("Hud") as CanvasLayer
	_menu = _hud.get_node("PauseMenu") as CanvasLayer
	root.add_child(track)
	_run()


func _run() -> void:
	await process_frame
	_expect(_gauge_is("cup") and _map_style() == "cup", "Copo should be the default")
	_car.call("set_controls", 1.0, 0.0, 0.0, 0.0)
	for _i in 360:
		await physics_frame
	await _check_pairs()
	_check_dial()
	await _check_menu()
	_check_windows()
	_check_file()
	await _check_log()
	await _check_counter()
	_finish()


# The report of F9 (frame_log.gd): a frame held on purpose shows up in it.
func _check_log() -> void:
	var watch := FrameLog.new()
	root.add_child(watch)
	for _i in 5:
		await process_frame
	OS.delay_msec(60)
	await process_frame
	await process_frame
	_expect(watch.save(LOG), "the frame log should be written")
	var text := FileAccess.get_file_as_string(LOG)
	_expect(text.contains("video/graphics: "), "the frame log should name the settings")
	_expect(text.contains("desenhos novos"), "the frame log should have the long frame")
	watch.queue_free()


# The frames per second in the corner: nothing until the player asks, and it goes away again.
func _check_counter() -> void:
	var counter := FrameCounter.new()
	root.add_child(counter)
	_expect(not counter.visible, "the frames per second should start hidden")
	for style: String in ["on", "full"]:
		_settings.call("choose", GameSettings.FRAMES, style)
		_expect(counter.visible, "'%s' should show the frames per second" % style)
		var until := Time.get_ticks_msec() + 5000
		while counter.words.is_empty() and Time.get_ticks_msec() < until:
			await process_frame
		_expect(counter.words.to_int() > 0, "'%s' says '%s'" % [style, counter.words])
		var is_long := counter.words.contains("PLACA") and counter.words.contains("PIOR")
		_expect(is_long == (style == "full"), "'%s' says '%s'" % [style, counter.words])
	_settings.call("choose", GameSettings.FRAMES, "off")
	_expect(not counter.visible, "the frames per second should go away")
	counter.queue_free()


func _check_pairs() -> void:
	for speedometer: String in GameSettings.OPTIONS[GameSettings.SPEEDOMETER]:
		for map: String in GameSettings.OPTIONS[GameSettings.MAP]:
			_settings.call("choose", GameSettings.SPEEDOMETER, speedometer)
			_settings.call("choose", GameSettings.MAP, map)
			await process_frame
			await process_frame
			var pair := "%s + %s" % [speedometer, map]
			_expect(_gauge_is(speedometer) and _map_style() == map, "%s was not shown" % pair)
			var shown := int((_hud.get("_state") as RefCounted).get("kmh"))
			var real := absf(float(_car.call("speed_kmh")))
			_expect(shown > 20 and absf(shown - real) < 2.0, "%s shows %d km/h" % [pair, shown])


func _check_dial() -> void:
	var state: RefCounted = _hud.get("_state")
	_expect(is_equal_approx(state.get("redline"), 6400.0), "redline should come from the spec")
	_expect(is_equal_approx(state.get("dial_max"), 7000.0), "dial should end at 7000 rpm")
	_expect(not state.get("high_beam"), "the car should start on low beam")
	_car.call("raise_beam", true)
	state.call("read", _car, 0.0)
	_expect(state.get("high_beam"), "the HUD missed the high beam")
	_car.call("raise_beam", false)
	var map: Control = _hud.get("map")
	map.call("setup", "cup", [_street("RUA A", 0.0), _street("RUA B", 40.0)], [], 0.0)
	_expect(map.call("street_at", Vector2(3, 0)) == "RUA A", "street name under the car")
	_expect(map.call("street_at", Vector2(39, 5)) == "RUA B", "nearest street name")
	_expect(map.call("street_at", Vector2(20, 0)) == "", "no name away from the streets")


func _street(title: String, x: float) -> Dictionary:
	var line := PackedVector2Array([Vector2(x, -50), Vector2(x, 50)])
	return {"points": line, "width": 10.0, "name": title}


func _check_menu() -> void:
	_settings.call("choose", GameSettings.SPEEDOMETER, "cup")
	_settings.call("choose", GameSettings.MAP, "cup")
	await _press_joypad(JOY_BUTTON_START)
	_expect(_menu.visible and paused, "Start should open the menu and stop the game")
	await _press_joypad(JOY_BUTTON_START)
	_expect(not _menu.visible and not paused, "Start should also close it")
	await _press_key(KEY_ESCAPE)
	_expect(_menu.visible and paused, "Esc should open the menu and stop the game")
	_expect(not _hud.visible, "the instruments should step aside for the menu")
	_expect(_menu.call("page") == "main", "the pause should open on its first page")
	await _press_key(KEY_E)
	_expect(_menu.call("page") == "image", "E should open the page beside")
	await _press("ui_up")
	_expect(_settings.call("value", GameSettings.GRAPHICS) == "high", "up should pick high")
	await _press("ui_down")
	await _press("ui_right")
	_expect(_settings.call("value", GameSettings.WINDOW) == "full", "the game opens in a window")
	await _press_key(KEY_F11)
	_expect(_settings.call("value", GameSettings.WINDOW) == "framed", "F11 should leave it")
	await _press("ui_up")
	_expect(_settings.call("value", GameSettings.WINDOW) == "full", "up should fill the screen")
	await _press("ui_right")
	await _press("ui_right")
	await _press("ui_up")
	_expect(_settings.call("value", GameSettings.FRAMES) == "on", "up should show the FPS")
	await _press("ui_down")
	_expect(_settings.call("value", GameSettings.FRAMES) == "off", "down should hide the FPS")
	await _press_joypad(JOY_BUTTON_RIGHT_SHOULDER)
	_expect(_menu.call("page") == "sound", "RB should open the page beside")
	await _press("ui_down")
	_expect(_settings.call("value", GameSettings.VOLUME) == "60", "down should lower the volume")
	for _i in 6:
		await _press("ui_down")
	_expect(_settings.call("value", GameSettings.VOLUME) == "0", "the volume should stop at zero")
	_expect(AudioServer.is_bus_mute(0), "volume zero should mute the game")
	await _press("ui_up")
	_expect(not AudioServer.is_bus_mute(0), "raising the volume should bring the sound back")
	await _press_key(KEY_E)
	await _press("ui_up")
	_expect(_gauge_is("blade"), "up should pick the next speedometer")
	await _press("ui_down")
	await _press("ui_down")
	_expect(_gauge_is("closing"), "down should wrap around")
	await _press("ui_right")
	await _press("ui_accept")
	_expect(_map_style() == "blade", "confirm on the map card should pick the next map")
	await _press("ui_right")
	await _press("ui_right")
	await _press("ui_up")
	_expect(_settings.call("value", GameSettings.WANTED) == "stars", "up should pick the stars")
	await _press("ui_right")
	_expect(int(_strip().call("at_row")) == 3, "the strip should stop at its last card")
	await _press_key(KEY_ESCAPE)
	_expect(_menu.visible and _menu.call("page") == "main", "Esc should leave only the page")
	await _press_key(KEY_Q)
	_expect(_menu.call("page") == "commands", "Q should go around to the last page")
	await _press_key(KEY_ESCAPE)
	await _press_joypad(JOY_BUTTON_B)
	_expect(not _menu.visible and not paused, "B should go back to driving")
	_expect(_hud.visible, "the instruments should come back")


func _strip() -> Control:
	return _menu.get("_menu").get("strip")


func _check_windows() -> void:
	var window := Vector2(root.get_visible_rect().size)
	for id: String in GameSettings.OPTIONS[GameSettings.SPEEDOMETER]:
		for large: String in GameSettings.OPTIONS[GameSettings.SIZE]:
			_settings.call("choose", GameSettings.SPEEDOMETER, id)
			_settings.call("choose", GameSettings.SIZE, large)
			var gauge: Control = _hud.get("gauge")
			_check_place(gauge, _hud.get("map"), window, "%s %s" % [id, large])
			_expect(_all_on_screen(gauge), "%s %s has parts Godot would skip" % [id, large])
			_expect(_all_on_screen(_hud.get("map")), "%s map has parts Godot would skip" % large)


# Copo draws its dial from x 1376 to 1824 and its map from 96 to 432, bottom at
# 1026. The owner found the first version, at full size, far too big.
func _check_place(gauge: Control, map: Control, window: Vector2, what: String) -> void:
	var unit := minf(window.x / 1920.0, window.y / 1080.0)
	var share := gauge.scale.y / unit
	var large := what.ends_with("large")
	_expect(share < (0.8 if large else 0.6), "%s takes %.2f of the frame" % [what, share])
	# 33 px is the smallest label; the brand asks for 18 px at 1080p.
	_expect(33.0 * share >= 18.0, "%s has labels of %.1f px" % [what, 33.0 * share])
	var bottom := window.y - (gauge.position.y + 1026.0 * gauge.scale.y)
	_expect(absf(bottom - 54.0 * unit) < 0.5, "%s sits %.1f px off the bottom" % [what, bottom])
	var left := map.position.x + 96.0 * map.scale.x
	_expect(absf(left - 96.0 * unit) < 0.5, "%s map sits %.1f px off the side" % [what, left])
	if not gauge.get("centered"):
		var right := window.x - (gauge.position.x + 1824.0 * gauge.scale.x)
		_expect(absf(right - 96.0 * unit) < 0.5, "%s sits %.1f px off the side" % [what, right])


# A control whose own rectangle is off screen is never drawn, whatever it paints.
func _all_on_screen(node: Node) -> bool:
	if node is Control and not node is ColorRect:
		var area := (node as Control).get_global_rect()
		if not area.has_area() or not root.get_visible_rect().intersects(area):
			return false
	for child in node.get_children():
		if not _all_on_screen(child):
			return false
	return true


func _check_file() -> void:
	_expect(not _settings.call("choose", GameSettings.MAP, "nope"), "unknown ids are refused")
	_settings.call("choose", GameSettings.MAP, "closing")
	var again := GameSettings.new(FILE)
	_expect(again.value(GameSettings.MAP) == "closing", "the choice should survive a restart")
	var file := ConfigFile.new()
	file.set_value("hud", "map", 42)
	file.save(FILE)
	_expect(GameSettings.new(FILE).value(GameSettings.MAP) == "cup", "bad values use the default")
	DirAccess.remove_absolute(ProjectSettings.globalize_path(FILE))


func _gauge_is(id: String) -> bool:
	var script: Script = (_hud.get("gauge") as Node).get_script()
	return script.resource_path.get_file() == id + "_gauge.gd"


func _map_style() -> String:
	var map: Variant = _hud.get("map")
	return "" if map == null else String((map as Node).get("style"))


func _press_key(code: Key) -> void:
	for down: bool in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.pressed = down
		await _send(event)


func _press_joypad(button: JoyButton) -> void:
	for down: bool in [true, false]:
		var event := InputEventJoypadButton.new()
		event.button_index = button
		event.pressed = down
		await _send(event)


# A real input event, so focus and handling work as with a keyboard.
func _press(action: String) -> void:
	for down: bool in [true, false]:
		var event := InputEventAction.new()
		event.action = action
		event.pressed = down
		await _send(event)


func _send(event: InputEvent) -> void:
	Input.parse_input_event(event)
	await process_frame
	await process_frame


func _expect(ok: bool, reason: String) -> void:
	if not ok:
		_failures.append(reason)


func _finish() -> void:
	if _failures.is_empty():
		print("OK: HUD defaults to Copo, 9 pairs follow the car, menu and settings file work")
	else:
		for reason in _failures:
			print("FAIL: " + reason)
	quit(0 if _failures.is_empty() else 1)
