# Headless test of the night in the street: the rivals' cars wait at the meeting
# point, give when hit and are gone by day; tonight's race leaves from there; and
# the music of the bars, of the open boot and of the guitar is heard near them.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/meet.gd -- map=<folder>
# The folder is as in tests/city.gd.
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const StreetSound := preload("res://world/street_sound.gd")
const CarModel := preload("res://cars/car_model.gd")
const CITY := "res://world/paulista.tscn"
const SETTINGS := "user://meet_test_settings.cfg"
const RIVALS := 5
## As dc_career::dispatch, with room for the lane the cars line up in.
const NEAR_MEETING_M := 270.0
## Samba, rock and electronic, in the order of dc_world::Tune.
const MUSIC := [0, 1, 2]
const GUITAR := 5

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _meet: Node3D
var _street: Node3D
var _reached := 0
var _failures: Array[String] = []


func _initialize() -> void:
	PlayerGarage.file = ""
	GameSettings.use(GameSettings.new(SETTINGS))
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_car = _city.get_node("Car")
	_meet = _city.get_node("Meet")
	_street = _city.get_node("StreetSound")
	_car.set("player_controlled", false)
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			_world.set("folder", argument.substr(4))
	_city.get_node("Traffic").set("most", 0)
	_meet.connect("reached", func() -> void: _reached += 1)
	root.add_child(_city)
	_run.call_deferred()


func _run() -> void:
	if not bool(_world.call("is_open")):
		_finish("no map; pass map=<folder>")
		return
	_city.call("set_sky", 21.5, "dry")
	await _wait(6.0)
	# The streets are read by another thread, which a busy computer holds back.
	var patience := Time.get_ticks_msec() + 60000
	while not bool(_meet.call("exists")) and Time.get_ticks_msec() < patience:
		await _wait(0.5)
	if not bool(_meet.call("exists")):
		_finish("the map has no meeting point")
		return
	# The cars come one after the other, each when nobody has to wait for it.
	while not bool(_meet.call("is_ready")) and Time.get_ticks_msec() < patience:
		await _wait(0.2)
	await _wait(1.0)
	await _check_cars()
	_check_race()
	await _check_sound()
	await _check_hit()
	await _check_day()
	_finish()


func _present() -> Dictionary:
	return _meet.call("present")


func _check_cars() -> void:
	var cars := _present()
	_expect(cars.size() == RIVALS, "%d cars at the meeting point" % cars.size())
	var paints := {}
	for id: String in cars:
		paints[(cars[id].get_node("Body") as CarModel).color] = true
	_expect(paints.size() == cars.size(), "%d paints on %d cars" % [paints.size(), cars.size()])
	_expect(_reached == 0, "nobody arrived anywhere yet")
	# Beside the cars, on the far side of the row from where they look.
	var first := cars.values()[0] as RigidBody3D
	_stand_at(first.global_transform.translated_local(Vector3(0.0, 0.2, 9.0)))
	await _wait(1.5)
	_expect(_reached == 1, "arriving should be told once, not %d times" % _reached)
	for id: String in cars:
		var car := cars[id] as RigidBody3D
		_expect(not car.freeze, "%s should give when hit" % id)
		_expect(car.linear_velocity.length() < 0.05, "%s does not stand still" % id)
	_meet.call("lend", cars.keys()[0])
	_expect(_present().size() == RIVALS - 1, "whoever races should not stand there too")
	_meet.call("lend", "")
	_expect(_present().size() == RIVALS, "the car did not come back")


func _check_race() -> void:
	var life := ClassDB.instantiate(&"DcCareer") as RefCounted
	while not bool((life.call("status") as Dictionary)["night"]):
		life.call("wait")
	var middle: Vector3 = _meet.call("place")
	life.call("meet_at", middle)
	var races: Array = life.call("races", _world, _city.get("_start").origin, Vector3.FORWARD)
	if races.is_empty():
		_expect(false, "nobody races tonight")
		return
	var from: Vector3 = _city.get("_start").origin
	var ways: Dictionary = life.call("preview", _world, from, Vector3.FORWARD, true, 0)
	var way: PackedVector3Array = ways.get("way", PackedVector3Array())
	if way.is_empty():
		_expect(false, "the race has no way")
		return
	var away := way[0].distance_to(middle)
	_expect(away < NEAR_MEETING_M, "the race leaves %.0f m from the meeting point" % away)
	print("  %s races from %.0f m away, %s" % [races[0]["name"], away, races[0]["street"]])


func _check_sound() -> void:
	var here: Vector3 = _meet.call("place")
	await _wait(2.0)
	var boot := _heard(func(place: Dictionary) -> bool: return not place["indoors"])
	_expect(float(boot.get("level", 0.0)) > 0.8, "the open boot is not heard")
	var sources: Array = _city.get_node("Traffic").call("sources")
	var bars := sources.filter(
		func(s: Dictionary) -> bool: return s["indoors"] and s["tune"] in MUSIC
	)
	var guitars := sources.filter(func(s: Dictionary) -> bool: return s["tune"] == GUITAR)
	if bars.is_empty() or guitars.is_empty():
		_expect(false, "the map has %d bars and %d guitars" % [bars.size(), guitars.size()])
		return
	var filter := AudioServer.get_bus_effect(AudioServer.get_bus_index(&"Bar"), 0)
	var far := await _hear_from(bars[0], 32.0, filter)
	var near := await _hear_from(bars[0], 4.0, filter)
	_expect(near > far * 1.8, "the door does not open the sound: %.0f, %.0f Hz" % [far, near])
	var busker: Dictionary = guitars[0]
	_stand_at(_beside(busker, 5.0))
	# What was heard before fades first.
	await _wait(3.5)
	var guitar := _heard(func(p: Dictionary) -> bool: return p["position"] == busker["position"])
	_expect(float(guitar.get("level", 0.0)) > 0.5, "the guitar is not heard")
	_check_strings(guitar.get("song", ""))
	_expect(here.is_finite(), "the meeting point has no place")


# Without a screen the street loads nothing, so the song is asked for here.
func _check_strings(id: String) -> void:
	var player: RefCounted = ClassDB.instantiate(&"DcGuitar")
	_expect(not player.call("make", "nobody"), "the guitar plays what does not exist")
	_expect(player.call("make", id), "the guitar does not know %s" % id)
	var pieces: Array[PackedByteArray] = []
	for _i in 1200:
		var piece: PackedByteArray = player.call("piece")
		if not piece.is_empty():
			pieces.append(piece)
		elif not player.call("is_playing"):
			break
		else:
			OS.delay_msec(10)
	var song := StreetSound.guitar_song(pieces)
	_expect(song != null and song.stereo and song.get_length() > 40.0, "the guitar has no song")
	_expect(song != null and song.loop_mode == AudioStreamWAV.LOOP_FORWARD, "the guitar stops")


# What the wall lets through from so many metres in front of a bar, Hz.
func _hear_from(bar: Dictionary, away: float, filter: AudioEffectFilter) -> float:
	_stand_at(_beside(bar, away))
	await _wait(3.5)
	return filter.cutoff_hz


func _beside(source: Dictionary, away: float) -> Transform3D:
	var at: Vector3 = source["position"]
	var heading: Vector3 = source["heading"]
	return Transform3D(Basis.looking_at(-heading), at + heading * away + Vector3.UP * 0.4)


func _heard(wanted: Callable) -> Dictionary:
	for place: Dictionary in _street.call("heard"):
		if wanted.call(place):
			return place
	return {}


func _check_hit() -> void:
	var target := _present().values()[0] as RigidBody3D
	var before := target.global_position
	_stand_at(target.global_transform.translated_local(Vector3(0.0, 0.2, 9.0)))
	await _wait(1.0)
	_car.linear_velocity = -_car.global_basis.z * 9.0
	await _wait(2.0)
	var moved := target.global_position.distance_to(before)
	_expect(moved > 0.15, "a car hit at 9 m/s moved %.2f m" % moved)
	_expect(target.global_position.y > before.y - 0.5, "the car fell through the ground")


func _check_day() -> void:
	_city.call("cover", "")
	_city.call("set_sky", 12.0, "dry")
	await _wait(2.5)
	_expect(_present().is_empty(), "the cars should be gone by day")
	for place: Dictionary in _street.call("heard"):
		_expect(int(place["when"]) != 2, "a bar plays at noon")


func _stand_at(at: Transform3D) -> void:
	_world.call("load_around", at.origin)
	_city.call("place_car", at)


func _wait(seconds: float) -> void:
	for _i in int(seconds * 120.0):
		await physics_frame


func _expect(ok: bool, what: String) -> void:
	if not ok:
		_failures.append(what)


func _finish(problem := "") -> void:
	if not problem.is_empty():
		_failures.append(problem)
	for failure in _failures:
		push_error("meet: " + failure)
	if _failures.is_empty():
		print("OK: the cars meet at night, races leave from there and the bars are heard")
	quit(0 if _failures.is_empty() else 1)
