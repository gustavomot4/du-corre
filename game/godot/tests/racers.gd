# Headless test of those who race around the city: they come with a dressed car, drive
# among the others, stop when called, race from side by side with the traffic still there
# and go back into it; the bet only moves in a career.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/racers.gd -- map=<folder>
# The folder is as in tests/city.gd.
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const Texts := preload("res://career/career_texts.gd")
const StreetRace := preload("res://career/street_race.gd")
const CITY := "res://world/paulista.tscn"
const SETTINGS := "user://racers_test_settings.cfg"
const CAREER := "user://racers_test_career.toml"
const LEVELS := 5
## The invented town of the CI has short streets.
const LENGTHS: Array[float] = [600.0, 300.0, 150.0]
## Out of everybody's way until it is time to stand beside a racer, m above the street.
const ABOVE_M := 8.0
## Whoever comes up to the mark waits for a gap between the cars, so long at most, s.
const GAP_S := 40.0
## A street with both ends far away, in the town and on the Paulista.
const SOMEWHERE := Vector3(100.0, 0.0, 300.0)
## Others like it: a race may end in a crash that closes the street for good.
const ELSEWHERE: Array[Vector3] = [Vector3(-500.0, 0.0, 60.0), Vector3(100.0, 0.0, -500.0)]
## A racer with nowhere to race from gets so long to come to a better place, s.
const STUCK_S := 30.0
const COMES_S := 240.0
const RACE_S := 120.0

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _traffic: Node3D
var _racers: Node3D
var _street: Node3D
var _failures: Array[String] = []


func _initialize() -> void:
	PlayerGarage.file = ""
	PlayerCareer.file = CAREER
	GameSettings.use(GameSettings.new(SETTINGS))
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_car = _city.get_node("Car")
	_traffic = _city.get_node("Traffic")
	_racers = _city.get_node("StreetRacers")
	_street = _city.get_node("StreetRace")
	_car.set("player_controlled", false)
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			_world.set("folder", argument.substr(4))
	root.add_child(_city)
	_run.call_deferred()


func _run() -> void:
	if not bool(_world.call("is_open")):
		_finish("no map; pass map=<folder>")
		return
	_city.call("set_sky", 21.5, "dry")
	_street.set("lengths", LENGTHS)
	await _until(func() -> bool: return not bool(_city.call("is_covered")), 20.0)
	_hover_over(_world.call("nearest_road", SOMEWHERE))
	# The police has a test of its own.
	_city.get_node("Patrol").set("off_duty", true)
	_check_cast()
	await _check_race(false)
	await _check_race(true)
	_finish()


func _check_cast() -> void:
	var levels := {}
	for one: Dictionary in _racers.call("cast"):
		levels[one["level"]] = true
		_expect(int(one["stake_cents"]) > 0, "%s bets nothing" % one["name"])
	_expect(levels.size() == LEVELS, "racers of only %d levels" % levels.size())


func _check_race(in_career: bool) -> void:
	var life: RefCounted = null
	if in_career:
		GameSettings.shared().call("choose", GameSettings.MODE, "career")
		PlayerCareer.follow_settings()
		_city.get_node("Career").call("enter")
		life = PlayerCareer.active().get("life")
		_city.call("set_sky", 21.5, "dry")
	var racer := await _find_one()
	if racer.is_empty():
		return
	var who: int = racer["who"]
	var one: Dictionary = (_racers.call("cast") as Array)[who]
	var car: RigidBody3D = _racers.call("car_of", who)
	_expect(car.freeze, "the traffic drives it, and it still has physics")
	for now: Dictionary in _traffic.call("racers"):
		if now["who"] == who:
			var gap := car.global_position.distance_to((now["at"] as Transform3D).origin)
			_expect(gap < 1.5, "%s is %.1f m from where the traffic says" % [one["name"], gap])
	var harm: Dictionary = car.call("damage_report")
	_expect(harm["bodywork"] == 0.0, "%s came in a bent car" % one["name"])
	_expect(float(car.call("rpm")) > 500.0, "the engine of %s is off" % one["name"])
	_street.call("_call_out")
	if not await _until(func() -> bool: return _marker().visible, StreetRace.SETTLES_S):
		_fail_by(racer["id"], "%s did not stop when called" % one["name"])
		return
	if not await _until(_is_free_beside, GAP_S):
		_fail_by(racer["id"], "no gap to stand beside %s" % one["name"])
		return
	var before := int((life.call("status") as Dictionary)["balance_cents"]) if in_career else 0
	_stand_at(_marker().global_transform.translated_local(Vector3(0.0, 0.0, 0.5)))
	if not await _until(func() -> bool: return bool(_street.call("is_racing")), 6.0):
		_expect(false, "the race did not start beside %s" % one["name"])
		return
	_expect(not car.freeze, "whoever races drives a real car")
	var start := car.global_position
	await _wait(6.0)
	var gone_m := car.global_position.distance_to(start)
	_expect(gone_m > 5.0, "%s only got %.1f m away in 3 s" % [one["name"], gone_m])
	_drive_along()
	var over := await _until(func() -> bool: return not bool(_street.call("is_racing")), RACE_S)
	_expect(over, "the race against %s never ended" % one["name"])
	_car.call("stop_autopilot")
	_hover_over(_car.global_transform)
	_expect(_card_is_up(), "nothing said how it ended")
	if in_career:
		var after := int((life.call("status") as Dictionary)["balance_cents"])
		var bet: int = one["stake_cents"]
		var moved := absi(after - before)
		_expect(moved == bet or before < bet and moved == 0, "the bet moved %d cents" % moved)
	print("  raced %s, level %d" % [one["name"], one["level"]])
	var gone := func() -> bool: return (_racers.get("_returning") as Array).is_empty()
	_expect(await _until(gone, 40.0), "%s never got back into the traffic" % one["name"])


# Follows whoever comes until one of them is somewhere to race from.
func _find_one() -> Dictionary:
	var left := COMES_S
	var alone := 0.0
	var stuck := 0.0
	var places := ELSEWHERE.duplicate()
	var last := -1
	while left > 0.0:
		await _wait(0.5)
		left -= 0.5
		var ready_ones: Array = _racers.call("ready_ones")
		if ready_ones.is_empty():
			# The last one may have led to the edge of the town, where nobody comes by.
			alone += 0.5
			if alone > 8.0:
				alone = 0.0
				_hover_over(_world.call("nearest_road", SOMEWHERE))
			continue
		var racer: Dictionary = ready_ones[0]
		last = racer["id"]
		_hover_over((racer["at"] as Transform3D).translated_local(Vector3(0.0, 0.0, 14.0)))
		await _wait(0.3)
		if not (_street.get("_way") as Dictionary).is_empty():
			return _street.get("_racer")
		stuck += 0.8
		if stuck > STUCK_S and not places.is_empty():
			stuck = 0.0
			_hover_over(_world.call("nearest_road", places.pop_front()))
			await _wait(2.0)
	_fail_by(last, "nobody came to race")
	return {}


func _drive_along() -> void:
	var way: Dictionary = _street.get("_way")
	_car.call("race_among", _traffic, way["points"], way["room"], 0.9, 1.0)


func _marker() -> Node3D:
	return _street.get("_marker")


func _card_is_up() -> bool:
	return bool((_street.get("_card") as CanvasLayer).call("is_up"))


# Nobody at the mark, nor about to come by.
func _is_free_beside() -> bool:
	var mark := _marker().global_transform.affine_inverse()
	for car: Dictionary in _traffic.call("nearest", _marker().global_position, 12):
		var gap := mark * (car["position"] as Vector3)
		if absf(gap.x) < 1.9 and gap.z > -7.0 and gap.z < 7.0 + 3.0 * float(car["speed"]):
			return false
	return true


# In the middle of the street the car would only make a crash, or a queue.
func _hover_over(place: Transform3D) -> void:
	_world.call("load_around", place.origin)
	_car.freeze = true
	_car.global_transform = place.translated(Vector3.UP * ABOVE_M)


func _stand_at(place: Transform3D) -> void:
	_world.call("load_around", place.origin)
	_car.freeze = false
	_car.global_transform = place.translated(Vector3.UP * -0.35)
	_car.call("reset_car")


func _until(what: Callable, seconds: float) -> bool:
	var left := seconds
	while left > 0.0:
		if bool(what.call()):
			return true
		await _wait(0.1)
		left -= 0.1
	return bool(what.call())


func _wait(seconds: float) -> void:
	for i in int(seconds * Engine.physics_ticks_per_second):
		await physics_frame


func _expect(condition: bool, what: String) -> void:
	if not condition:
		_failures.append(what)


# It only fails now and then, and far from here: what the street looked like is all there is.
func _fail_by(id: int, what: String) -> void:
	_expect(false, what)
	print("%s. Around:\n%s" % [what, _traffic.call("tell", id)])


func _finish(problem := "") -> void:
	if not problem.is_empty():
		_failures.append(problem)
	for failure in _failures:
		push_error("racers: " + failure)
	if _failures.is_empty():
		print("OK: racers drive among the traffic, stop when called and race for a bet")
	for file: String in [SETTINGS, CAREER]:
		if FileAccess.file_exists(file):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(file))
	quit(0 if _failures.is_empty() else 1)
