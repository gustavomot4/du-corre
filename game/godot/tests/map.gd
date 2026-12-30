# Headless test of the big map: it opens over the stopped game with what is
# marked on it, goes around with keys, mouse and controller, traces a way, keeps
# the player's points in a file and lets go of the way on arrival. Names and points
# stay in one place of the city and none blinks while the map moves.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/map.gd -- map=<folder>
# The folder is as in tests/city.gd.
extends SceneTree

const SaveFile := preload("res://shared/save_file.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const PlayerPoints := preload("res://city_map/player_points.gd")
const Kinds := preload("res://hud/map/map_kinds.gd")
const StreetMap := preload("res://hud/map/street_map.gd")
const CITY := "res://world/paulista.tscn"
const SETTINGS := "user://map_test_settings.cfg"
const CAREER := "user://map_test_career.toml"
const POINTS := "user://map_test_points.json"
const OPEN_MS := 400.0
## Only what is this far inside the map counts as gone or come: at the edge it is
## the edge that takes it, window pixels.
const INSIDE := 170.0

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _hud: CanvasLayer
var _map: Node3D
var _screen: CanvasLayer
var _view: Control
var _failures: Array[String] = []


func _initialize() -> void:
	_forget()
	# Without a screen the window is a postage stamp.
	root.content_scale_mode = Window.CONTENT_SCALE_MODE_CANVAS_ITEMS
	root.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_IGNORE
	root.content_scale_size = Vector2i(1600, 900)
	PlayerGarage.file = ""
	GameSettings.use(GameSettings.new(SETTINGS))
	PlayerCareer.file = CAREER
	PlayerCareer.follow_settings()
	PlayerPoints.use(PlayerPoints.new(POINTS))
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_car = _city.get_node("Car")
	_hud = _city.get_node("Hud")
	_map = _city.get_node("CityMap")
	_car.set("player_controlled", false)
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			_world.set("folder", argument.substr(4))
	_city.get_node("Traffic").set("most", 0)
	root.add_child(_city)
	_run.call_deferred()


func _run() -> void:
	if not bool(_world.call("is_open")):
		_finish("no map; pass map=<folder>")
		return
	await _press(KEY_M)
	_expect(not _map.call("is_open"), "the map opened under the curtain")
	# The streets are read by another thread, on its own time, and so is what the
	# curtain waits for.
	var is_ready := func() -> bool:
		return (
			bool(_city.get_node("Traffic").call("is_open")) and not bool(_city.call("is_covered"))
		)
	for _i in 600:
		if is_ready.call():
			break
		await _wait(0.1)
		OS.delay_msec(20)
	await _wait(4.0)
	await _check_small_map()
	await _check_open()
	await _check_way()
	await _check_points()
	await _check_mouse()
	await _check_steady()
	await _check_controller()
	await _check_arrival()
	await _check_pause()
	_check_file()
	_finish()


func _check_open() -> void:
	var automatic: bool = _car.call("is_automatic")
	var before := Time.get_ticks_usec()
	await _press(KEY_M)
	var took := (Time.get_ticks_usec() - before) / 1000.0
	_screen = _map.get("_screen")
	_view = _screen.get("_view")
	_expect(_map.call("is_open") and paused, "M should open the map and stop the game")
	_expect(took < OPEN_MS, "the map took %.0f ms to open" % took)
	_expect(not _hud.visible, "the HUD should leave the screen")
	_expect(_car.call("is_automatic") == automatic, "M still changes the gearbox")
	var kinds := {}
	for point: Dictionary in _view.get("points"):
		kinds[point["kind"]] = true
		_expect((point["at"] as Vector2).is_finite(), "%s is nowhere" % point)
		_expect(Kinds.KINDS.has(point["kind"]), "nobody knows how to draw %s" % point["kind"])
	for kind: String in ["landmark", "park", "metro", "meet", "offer"]:
		_expect(kinds.has(kind), "no %s on the map" % kind)
	# A small map has few names to show, and most of them fit at once.
	var named := {}
	for thing: Dictionary in _view.get("_things").filter(_is_street):
		named[thing["name"]] = true
	var streets: Array = _view.call("written").filter(_is_street)
	var wanted := clampi(roundi(named.size() / 3.0), 1, 5)
	_expect(
		streets.size() >= wanted,
		"%d streets have a name on the window, out of %d" % [streets.size(), named.size()]
	)
	print("  %d points, open in %.0f ms" % [(_view.get("points") as Array).size(), took])


func _is_street(thing: Dictionary) -> bool:
	return thing["kind"] == "street"


func _check_way() -> void:
	await _press(KEY_E)
	await _wait(1.0)
	var point: Dictionary = _screen.call("under_cursor")
	_expect(not point.is_empty(), "E should bring a point under the cursor")
	if point.is_empty():
		return
	await _press(KEY_ENTER)
	var at: Vector2 = _map.call("target")
	_expect(at.is_equal_approx(point["at"]), "Enter should trace a way to %s" % point["name"])
	_expect((_map.get("_way") as PackedVector3Array).size() > 1, "the way is empty")
	await _press(KEY_ENTER)
	var left: Vector2 = _map.call("target")
	_expect(not left.is_finite(), "Enter again went from %s to %s" % [at, left])
	var before: Vector2 = _view.get("middle")
	await _hold(KEY_D, 0.3)
	_expect((_view.get("middle") as Vector2).x > before.x + 20.0, "D should go east")
	await _press(KEY_SPACE)
	await _wait(1.0)
	var car := Vector2(_car.global_position.x, _car.global_position.z)
	var away := car.distance_to(_view.get("middle"))
	_expect(away < 2.0, "space left the car %.1f m from the middle" % away)


func _check_points() -> void:
	var points := PlayerPoints.shared()
	await _press(KEY_P)
	await _press(KEY_RIGHT)
	await _press(KEY_RIGHT)
	_expect((points.get("list") as Array).is_empty(), "nothing was confirmed yet")
	await _press(KEY_ENTER)
	var list: Array = points.get("list")
	_expect(list.size() == 1 and list[0]["kind"] == "drift", "P should keep a drift point")
	var again: Array = PlayerPoints.new(POINTS).get("list")
	_expect(again.size() == 1 and again[0] == list[0], "the point should survive a restart")
	_expect(_screen.call("under_cursor").get("kind", "") == "drift", "the point is not on the map")
	await _press(KEY_P)
	_expect((points.get("list") as Array).is_empty(), "P again should take the point away")
	await _press(KEY_P)
	await _press(KEY_ESCAPE)
	_expect(_map.call("is_open"), "Esc should only give up the new point")
	_expect((points.get("list") as Array).is_empty(), "a point was kept after giving up")


func _check_mouse() -> void:
	var far: float = _view.get("zoom")
	var spot: Vector2 = _view.get("center") + Vector2(40, -30)
	await _click(MOUSE_BUTTON_WHEEL_UP, spot)
	await _wait(0.6)
	_expect(float(_view.get("zoom")) > far * 1.1, "the wheel should bring the city closer")
	for i in 30:
		await _click(MOUSE_BUTTON_WHEEL_DOWN, spot)
	await _wait(1.5)
	for corner: Vector2 in _corners():
		var place: Vector2 = _view.call("to_window", corner)
		_expect(
			_view.get_rect().grow(1.0).has_point(place), "from afar %s is off the window" % corner
		)
	# On the first row of the legend, which switches its points off and on.
	var row: Dictionary = (_screen.get("_legend") as Array)[0]
	var on_row: Vector2 = _screen.call("_to_window", Vector2(300, 535))
	await _click(MOUSE_BUTTON_LEFT, on_row)
	_expect(_view.get("muted").has(row["row"]), "a click should hide %s" % row["row"])
	await _click(MOUSE_BUTTON_LEFT, on_row)
	_expect(_view.get("muted").is_empty(), "another click should bring it back")
	# Nothing is there, so the way goes to the street beside it.
	await _click(MOUSE_BUTTON_LEFT, _view.call("to_window", Vector2(112, -330)))
	var at: Vector2 = _map.call("target")
	_expect(at.is_finite(), "a click on the map should trace a way")
	_expect(_world.call("street_at", at) != "", "the way should end on a street")


# From the farthest look to the closest, back and around, frame by frame: what
# came in while getting closer stays, and what is there while dragging is there
# until it leaves by the edge.
func _check_steady() -> void:
	var spot: Vector2 = _view.get("center")
	var motion := InputEventMouseMotion.new()
	motion.position = spot
	await _point(motion)
	await _wait(1.0)
	var lost := await _go_through(150, func() -> void: _screen.call("_zoom_by", 1.02, spot), true)
	_expect(lost[0] == 0, "%d things went away while getting closer: %s" % lost)
	await _wait(0.6)
	var came := await _go_through(
		150, func() -> void: _screen.call("_zoom_by", 1.0 / 1.02, spot), false, true
	)
	_expect(came[0] == 0, "%d things came in while going away: %s" % came)
	_screen.call("_zoom_by", 2.6, spot)
	await _wait(1.0)
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.position = spot
	press.pressed = true
	await _point(press)
	var hand := [spot]
	var drag := func() -> void:
		var move := InputEventMouseMotion.new()
		move.relative = Vector2(-5.0, 3.0)
		hand[0] += move.relative
		move.position = hand[0]
		root.push_input(move, true)
	var blinks := await _go_through(120, drag, true, true)
	_expect(blinks[0] == 0, "%d things blinked during a drag: %s" % blinks)
	var free := press.duplicate() as InputEventMouseButton
	free.pressed = false
	free.position = hand[0]
	var before: Vector2 = _view.get("middle")
	await _point(free)
	await _wait(1.5)
	var after: Vector2 = _view.get("middle")
	_expect(after.distance_to(before) > 1.0, "the map stopped dead when let go")
	await _wait(0.2)
	_expect(after.is_equal_approx(_view.get("middle")), "the map never came to rest")
	for i in 30:
		await _click(MOUSE_BUTTON_WHEEL_DOWN, spot)
	await _wait(1.0)


# Counts what goes and what comes well inside the map, one frame after another.
func _go_through(frames: int, step: Callable, goes: bool, comes := false) -> Array:
	var count := 0
	var some := {}
	var before := {}
	var place_before := {}
	for frame in frames:
		step.call()
		await process_frame
		await process_frame
		var now := {}
		var places := {}
		for thing: Dictionary in _view.call("written"):
			# The same name somewhere else is another thing.
			var id := "%s %s %s" % [thing["kind"], thing["name"], (thing["at"] as Vector2).round()]
			now[id] = thing["at"]
			places[id] = _view.call("to_window", thing["at"])
		var gone := before.keys().filter(func(id: String) -> bool: return not now.has(id))
		var new := now.keys().filter(func(id: String) -> bool: return not before.has(id))
		for id: String in gone if goes and frame > 0 else []:
			if _well_inside(place_before[id]) and _well_inside(_view.call("to_window", before[id])):
				count += 1
				some[id] = true
		for id: String in new if comes and frame > 0 else []:
			if _well_inside(places[id]):
				count += 1
				some[id] = true
		before = now
		place_before = places
	return [count, some.keys().slice(0, 4)]


func _well_inside(place: Vector2) -> bool:
	var from: Vector2 = _screen.call("_to_window", Vector2(690, 0))
	var to: Vector2 = _screen.call("_to_window", Vector2(1920, 1010))
	return Rect2(from, to - from).grow(-INSIDE * float(_view.get("ui"))).has_point(place)


# The small map keeps the name of the street over a crossing.
func _check_small_map() -> void:
	var small := StreetMap.new()
	var along := PackedVector2Array([Vector2(0, -200), Vector2(0, 200)])
	var across := PackedVector2Array([Vector2(-200, 0), Vector2(200, 0)])
	var streets := [
		{"points": along, "width": 8.0, "main": true, "name": "Rua A"},
		{"points": across, "width": 8.0, "main": false, "name": "Rua B"}
	]
	root.add_child(small)
	small.setup("cup", streets, [], 0.0)
	var car := Node3D.new()
	root.add_child(car)
	var names := {}
	# At 60 km/h.
	for frame in 240:
		car.position = Vector3(2.0, 0.0, 20.0 - frame * 0.14)
		car.reset_physics_interpolation()
		await process_frame
		small.follow(car)
		names[small.get("_name")] = true
	names.erase("")
	_expect(names.keys() == ["Rua A"], "a crossing changed the name of the street: %s" % names)
	car.position = Vector3(60.0, 0.0, 1.0)
	car.reset_physics_interpolation()
	for frame in 120:
		await process_frame
		small.follow(car)
	_expect(small.get("_name") == "Rua B", "the small map says %s on Rua B" % small.get("_name"))
	small.queue_free()
	car.queue_free()


func _check_controller() -> void:
	await _press_pad(JOY_BUTTON_DPAD_DOWN)
	await _press_pad(JOY_BUTTON_DPAD_LEFT)
	_expect(_view.get("muted").size() == 1, "the controller should hide a kind too")
	await _press_pad(JOY_BUTTON_DPAD_LEFT)
	await _press_pad(JOY_BUTTON_B)
	_expect(not _map.call("is_open") and not paused, "B should close the map")
	_expect(_hud.visible, "the HUD should be back")
	await _wait(0.8)
	var small: Control = _hud.get("map")
	_expect((small.get("_own") as Node2D).visible, "the small map should show the way")
	var shown: Array = small.get("_points")
	var called := shown.any(func(p: Dictionary) -> bool: return p["kind"] == "target")
	_expect(called, "the small map should mark where the way ends")


func _check_arrival() -> void:
	var way: PackedVector3Array = _map.get("_way")
	if way.size() < 2:
		_expect(false, "there is no way to arrive by")
		return
	var marker := _map.get("_marker") as Node3D
	_expect(marker.visible, "the end of the way should stand in the street")
	_stand_at(way[-1] + Vector3.UP * 0.4)
	await _wait(1.0)
	_expect(not (_map.call("target") as Vector2).is_finite(), "arriving should end the way")
	_expect(not marker.visible, "the mark should leave the street")
	_expect(not (_hud.get("map").get("_own") as Node2D).visible, "the way stayed on the small map")


func _check_pause() -> void:
	var menu := _hud.get_node("PauseMenu")
	await _press(KEY_ESCAPE)
	await _press(KEY_M)
	_expect(menu.visible and not _map.call("is_open"), "M should do nothing over the pause")
	var strip: Control = menu.get("_menu").get("strip")
	strip.call("focus_title", "MAPA")
	_expect(int(strip.call("at_row")) == 1, "the pause should offer the map")
	await _press(KEY_ENTER)
	await process_frame
	_expect(_map.call("is_open") and paused and not menu.visible, "the pause should open the map")
	await _press(KEY_M)
	_expect(not _map.call("is_open") and not paused, "M should close the map")


# Written by hand, or by a game that crashed: what is good stays.
func _check_file() -> void:
	# The last point is saved by another thread, and would land on top of this one.
	SaveFile.flush()
	var file := FileAccess.open(POINTS, FileAccess.WRITE)
	var good := '{"kind": "star", "x": 10.0, "z": -5.0, "name": "Aqui"}'
	var bad := '{"kind": "nope", "x": 1.0, "z": 1.0}, {"kind": "star", "x": "a"}, 7'
	file.store_string('{"version": 1, "points": [%s, %s]}' % [good, bad])
	file.close()
	var points := PlayerPoints.new(POINTS)
	_expect(points.list.size() == 1, "%d points out of a file with one" % points.list.size())
	for i in PlayerPoints.MOST + 5:
		points.add("food", Vector2(i * 10.0, 500.0), "")
	_expect(points.list.size() == PlayerPoints.MOST, "there is no end to the points")
	_expect(not PlayerPoints.new("").add("landmark", Vector2.ZERO, ""), "that kind is the game's")


func _corners() -> Array[Vector2]:
	var box: Rect2 = _screen.get("_bounds")
	return [
		box.position,
		box.end,
		Vector2(box.position.x, box.end.y),
		Vector2(box.end.x, box.position.y)
	]


func _stand_at(at: Vector3) -> void:
	_world.call("load_around", at)
	_city.call("place_car", Transform3D(Basis.IDENTITY, at))


func _press(code: Key) -> void:
	for down: bool in [true, false]:
		await _send(_key(code, down))


func _hold(code: Key, seconds: float) -> void:
	await _send(_key(code, true))
	await _wait(seconds)
	await _send(_key(code, false))


func _key(code: Key, down: bool) -> InputEventKey:
	var event := InputEventKey.new()
	event.keycode = code
	event.physical_keycode = code
	event.pressed = down
	return event


func _press_pad(button: JoyButton) -> void:
	for down: bool in [true, false]:
		var event := InputEventJoypadButton.new()
		event.button_index = button
		event.pressed = down
		await _send(event)


func _click(button: MouseButton, at: Vector2) -> void:
	var motion := InputEventMouseMotion.new()
	motion.position = at
	await _point(motion)
	for down: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = button
		event.position = at
		event.pressed = down
		await _point(event)


# In the pixels the game draws in, not in those of the window.
func _point(event: InputEventMouse) -> void:
	root.push_input(event, true)
	await process_frame
	await process_frame


func _send(event: InputEvent) -> void:
	Input.parse_input_event(event)
	await process_frame
	await process_frame


func _wait(seconds: float) -> void:
	for _i in int(seconds * 120.0):
		await process_frame


func _expect(ok: bool, what: String) -> void:
	if not ok:
		_failures.append(what)


func _forget() -> void:
	SaveFile.flush()
	for path: String in [SETTINGS, CAREER, POINTS]:
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(path))


func _finish(problem := "") -> void:
	if not problem.is_empty():
		_failures.append(problem)
	_forget()
	for failure in _failures:
		push_error("map: " + failure)
	if _failures.is_empty():
		print("OK: the big map opens, holds still, traces ways and keeps the player's points")
	quit(0 if _failures.is_empty() else 1)
