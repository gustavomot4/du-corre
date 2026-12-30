# Headless test of the police: nobody comes with the setting off; whoever is called
# comes from out of sight, pulls the player over and hands over a ticket that never
# takes more than half the money; whoever gets away earns respect; a street is
# closed ahead of whoever is wanted enough, out of their sight; and a patrol in the
# traffic minds being met on the wrong side of the road.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/police.gd -- map=<folder>
# The folder is as in tests/city.gd.
extends SceneTree

const SaveFile := preload("res://shared/save_file.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const CITY := "res://world/paulista.tscn"
const FILE := "user://police_test.toml"
const SETTINGS := "user://police_test_settings.cfg"
const CARS := 10
const CAUGHT_IN_S := 70.0
const ESCAPED_IN_S := 90.0
const GONE_IN_S := 70.0
## No car comes from nearer than this, m.
const NEAREST_M := 45.0
const PATROL_IN_S := 60.0
const TOO_NEAR_M := 135.0
## Each try is a draw: a patrol may be behind somebody, or turn before the player gets
## there. About half of them work.
const TRIES := 14
const HEAD_ON_M := 55.0
## Already on its way when they meet, m/s.
const HEAD_ON_MPS := 13.0
## Room for a car at either end of that stretch, m.
const ROOM_M := 6.0
## A street has to be closed within this time, s, by cars that stand across it, as
## a cosine, no nearer than this, m.
const CLOSED_IN_S := 40.0
const ACROSS := 0.45
const CLOSED_FROM_M := 70.0
## Jobs on the pager to look for a far place in.
const JOBS := 4

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _police: Node3D
var _patrol: Node3D
var _life: RefCounted
var _news: Array[String] = []
var _came_from: Array[float] = []
var _failures: Array[String] = []


func _initialize() -> void:
	if not ClassDB.class_exists("DcPolice"):
		_failures.append("class DcPolice is not registered; was the extension built and imported?")
		_finish()
		return
	_forget()
	PlayerCareer.file = FILE
	GameSettings.use(GameSettings.new(SETTINGS))
	PlayerCareer.follow_settings()
	_life = PlayerCareer.active().get("life")
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_car = _city.get_node("Car")
	_police = _city.get_node("Police")
	_patrol = _city.get_node("Patrol")
	_car.set("player_controlled", false)
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			_world.set("folder", argument.substr(4))
	_police.connect("news", func(what: String, _level: int) -> void: _news.append(what))
	_police.connect("joined", _on_joined)
	root.add_child(_city)
	_run.call_deferred()


func _run() -> void:
	if not bool(_world.call("is_open")):
		_failures.append("no map; pass map=<folder>")
		_finish()
		return
	await _until(20.0, func() -> bool: return not bool(_city.call("is_covered")))
	_check_cars()
	await _check_setting()
	await _check_ticket()
	await _check_jail()
	await _check_escape()
	await _check_closed()
	await _check_patrol()
	await _check_radio()
	_finish()


func _on_joined(car: RigidBody3D) -> void:
	_came_from.append(car.global_position.distance_to(_car.global_position))


func _check_cars() -> void:
	# The jobs of the day tell where else there is to be.
	_city.get_node("Career").call("open_pager")
	_city.get_node("Career").get("_pager").call("close")
	var cars := _cars()
	_expect(cars.size() == CARS, "%d police cars are ready, not %d" % [cars.size(), CARS])
	for car in cars:
		_expect(not car.visible, "a police car should wait out of the picture")
		_expect(car.get_node_or_null("Cabin") == null, "nobody sees the inside of a police car")


func _check_setting() -> void:
	GameSettings.shared().call("choose", GameSettings.POLICE, "off")
	_police.call("call_out", "racing")
	await _steps(240)
	_expect(_status("phase") == "calm" and _news.is_empty(), "off duty, yet somebody came")
	GameSettings.shared().call("choose", GameSettings.POLICE, "on")


func _check_ticket() -> void:
	var before := _money()
	_police.call("call_out", "racing")
	_expect(_news == ["started"], "the call was not answered: %s" % [_news])
	_expect(bool(_patrol.call("is_after_player")), "the player should be wanted")
	_city.get_node("Career").call("open_pager")
	_expect(not paused, "the pager should stay shut during a chase")
	var caught := await _until(CAUGHT_IN_S, func() -> bool: return "caught" in _news)
	_expect(caught, "nobody was pulled over: %s, %s" % [_news, _police.call("status")])
	if not caught:
		return
	_expect(_came_from.min() > NEAREST_M, "a car popped up %.0f m away" % _came_from.min())
	var ticket: Array = _police.call("ticket")
	var total := 0
	for line: Dictionary in ticket:
		total += int(line["cents"])
	var paid := before - _money()
	_expect(int((_life.call("status") as Dictionary)["licence"]) > 0, "no points on the licence")
	_expect(ticket.size() > 0 and ticket[0]["offence"] == "racing", "wrong ticket: %s" % [ticket])
	_expect(paid > 0 and paid <= total, "the fine of %d took %d cents" % [total, paid])
	_expect(paid * 2 <= before, "the fine took %d of %d cents" % [paid, before])
	_expect(_patrol.get("_card").is_up(), "the ticket should be shown")
	var nobody := func() -> bool:
		return _cars().all(func(car: Node3D) -> bool: return not car.visible)
	# They leave once nobody is looking.
	_go_far()
	_expect(await _until(GONE_IN_S, nobody), "the police never left")
	print("  pulled over: %d of %d cents, from %.0f m" % [paid, before, _came_from[0]])


# The highest levels take the job, the night and a bail.
func _check_jail() -> void:
	var career := _city.get_node("Career")
	career.call("open_pager")
	career.get("_pager").call("close")
	career.call("_take_delivery", 0)
	_expect(not (_life.call("delivery") as Dictionary).is_empty(), "no job to lose")
	var before: Dictionary = _life.call("status")
	_patrol.call("_hand_ticket", 4)
	_expect((_life.call("delivery") as Dictionary).is_empty(), "the job survived the arrest")
	var out := await _until(20.0, func() -> bool: return bool(_city.call("is_covered")))
	_expect(out, "nobody let the player out")
	await _until(20.0, func() -> bool: return not bool(_city.call("is_covered")))
	var after: Dictionary = _life.call("status")
	_expect(int(after["day"]) > int(before["day"]), "the night did not go by")
	_expect(is_equal_approx(_city.get("hour"), 7.0), "out at %.1f h" % _city.get("hour"))
	_expect(int(after["balance_cents"]) < int(before["balance_cents"]), "the bail was free")


func _check_escape() -> void:
	_news.clear()
	var before: int = (_life.call("status") as Dictionary)["respect"]
	_police.call("call_out", "fleeing")
	await _steps(360)
	_go_far()
	# Every time one comes near, the player is somewhere else.
	for _i in int(ESCAPED_IN_S * 2.0):
		await _steps(60)
		if "escaped" in _news:
			break
		if _nearest() < TOO_NEAR_M:
			_go_far()
	_expect("escaped" in _news, "nobody can get away: %s, %s" % [_news, _police.call("status")])
	var won: int = int((_life.call("status") as Dictionary)["respect"]) - before
	_expect(won > 0, "getting away should earn respect, not %d" % won)
	_expect(not bool(_patrol.call("is_after_player")), "free again, but still wanted")


# Driving on along a street, wanted at a high level.
func _check_closed() -> void:
	_news.clear()
	_city.call("restart")
	await _steps(60)
	var at := _car.global_position
	var ahead := -_car.global_basis.z
	var street: String = _world.call("street_at", Vector2(at.x, at.z))
	var way: PackedVector3Array = _world.call("route_along", street, at, ahead)
	_expect(bool(_car.call("race_route", way, 0.8, 1.0)), "no way along %s" % street)
	_police.call("call_out", "racing")
	_police.call("raise_to", 4)
	var far := INF
	var closed := false
	for _i in int(CLOSED_IN_S * 120.0):
		await physics_frame
		if "closed" in _news:
			closed = true
			break
		if "caught" in _news:
			break
	_expect(closed, "no street was closed: %s" % [_news])
	if closed:
		var ends: PackedVector2Array = _status("closed")
		_expect(ends.size() == 2, "the map shows %d ends of a closed street" % ends.size())
		var line := (ends[1] - ends[0]).normalized()
		var across := 0
		for unit: Dictionary in _police.call("roster"):
			if unit["duty"] != "Blocking":
				continue
			across += 1
			var car: Node3D = unit["car"]
			var nose := Vector2(-car.global_basis.z.x, -car.global_basis.z.z)
			_expect(absf(nose.dot(line)) > ACROSS, "a car is not across the street")
			far = minf(far, car.global_position.distance_to(_car.global_position))
		_expect(across > 0 and far > CLOSED_FROM_M, "%d cars, %.0f m away" % [across, far])
		print("  a street closed by %d, %.0f m ahead" % [across, far])
	_car.call("stop_autopilot")
	_patrol.call("reset")
	_expect((_police.call("roster") as Array).is_empty(), "somebody is still across the street")


func _check_patrol() -> void:
	_news.clear()
	_city.call("restart")
	for _try in TRIES:
		var met := {}
		for _i in int(PATROL_IN_S * 12.0):
			await _steps(10)
			for patrol: Dictionary in _police.call("patrols"):
				if float(patrol["speed"]) > 4.0 and _is_clear_ahead(patrol["at"]):
					met = patrol
			if not met.is_empty():
				break
		if met.is_empty():
			# The car from the last try may be what holds them.
			_city.call("restart")
			continue
		# In its lane, coming the other way.
		var at: Transform3D = met["at"]
		var ahead := at.origin - at.basis.z * HEAD_ON_M
		_city.call("place_car", Transform3D(at.basis.rotated(Vector3.UP, PI), ahead))
		_car.linear_velocity = at.basis.z * HEAD_ON_MPS
		_car.call("set_controls", 0.7, 0.0, 0.0, 0.0)
		var started := await _until(8.0, func() -> bool: return "started" in _news)
		_car.call("set_controls", 0.0, 1.0, 0.0, 0.0)
		if started:
			var reasons := []
			for line: Dictionary in _police.call("ticket"):
				reasons.append(line["offence"])
			print("  a patrol minded: %s" % [reasons])
			return
	_expect(false, "no patrol met, or none that minded")


# Nobody between a patrol and the place to meet it, nor on that place.
func _is_clear_ahead(at: Transform3D) -> bool:
	var from := at.origin + Vector3.UP - at.basis.z * ROOM_M
	var to := at.origin + Vector3.UP - at.basis.z * (HEAD_ON_M + ROOM_M)
	var ray := PhysicsRayQueryParameters3D.create(from, to)
	return _city.get_world_3d().direct_space_state.intersect_ray(ray).is_empty()


# A chase that goes past a car at its post: it has to come along.
func _check_radio() -> void:
	var posts := []
	for patrol: Dictionary in _police.call("patrols"):
		if bool(patrol["post"]):
			posts.append(patrol)
	# An invented map has none.
	if posts.is_empty():
		return
	_city.call("restart")
	var post: Dictionary = posts[0]
	var at: Vector3 = (post["at"] as Transform3D).origin
	_world.call("load_around", at)
	await _steps(120)
	_city.call("place_car", _world.call("nearest_road", at))
	await _steps(60)
	_news.clear()
	_police.call("call_out", "racing")
	var came := func() -> bool:
		return not (_police.call("patrols") as Array).any(
			func(patrol: Dictionary) -> bool: return patrol["id"] == post["id"]
		)
	_expect(await _until(5.0, came), "the police at its post ignored a chase: %s" % [_news])
	print("  heard on the radio: %s" % [_news])


func _cars() -> Array:
	return (_patrol.get("_units") as Dictionary).keys()


# How far the nearest police car in the streets is, m.
func _nearest() -> float:
	var near := INF
	for car: Node3D in _cars():
		if car.visible:
			near = minf(near, car.global_position.distance_to(_car.global_position))
	return near


func _status(key: String) -> Variant:
	return (_police.call("status") as Dictionary)[key]


func _money() -> int:
	return (_life.call("status") as Dictionary)["balance_cents"]


# To where the furthest of today's jobs starts or ends.
func _go_far() -> void:
	var from := _car.global_position
	var best := _car.global_transform
	for job in JOBS:
		var plan: Dictionary = _life.call("preview", _world, from, -_car.global_basis.z, false, job)
		for leg: String in ["approach", "way"]:
			var way: PackedVector3Array = plan.get(leg, PackedVector3Array())
			if way.size() > 1 and way[-1].distance_to(from) > best.origin.distance_to(from):
				var ahead := (way[-1] - way[-2]).slide(Vector3.UP)
				best = Transform3D(Basis.looking_at(ahead), way[-1])
	_world.call("load_around", best.origin)
	_city.call("place_car", best)


func _until(seconds: float, done: Callable) -> bool:
	for _i in int(seconds * 120.0):
		await physics_frame
		if bool(done.call()):
			return true
	return false


func _steps(count: int) -> void:
	for _i in count:
		await physics_frame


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
		print("OK: they come when called, close streets, write tickets and lose who hides")
	quit(0 if _failures.is_empty() else 1)
