# Full city required. Run with --fixed-fps 120 --script res://tests/urban_party.gd.
extends SceneTree

const UrbanTrack := preload("res://party/urban_track.gd")
const Trip := preload("res://shared/trip.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const LENGTHS := [3093, 5064, 4289, 2704, 2262, 3118]
var failed := false


func _initialize() -> void:
	GameSettings.use(GameSettings.new("user://urban_test_settings.cfg"))
	PlayerGarage.file = ""
	PlayerCareer.file = "user://urban_test_career.toml"
	_run.call_deferred()


func _check(ok: bool, why: String) -> void:
	if not ok:
		failed = true
		printerr("FAIL: ", why)


func _run() -> void:
	var courses := UrbanTrack.catalog()
	_check(courses.size() == 6, "expected the complete city")
	for i in courses.size():
		var course := courses[i]
		var id: String = course.id
		var track := UrbanTrack.new()
		track.build(course)
		_check(absf(track.length() - LENGTHS[i]) < 1.0, id + " length")
		_check(track.gates.size() == course.exits.size(), id + " unguarded exit")
		_check(course.points[0] == course.points[-1], id + " open line")
		for gate in track.gates:
			_check(
				track.curve.get_closest_point(gate.center).distance_to(gate.center) > 3.0,
				id + " wall on line"
			)
		print(id, " ", track.length(), " m, ", track.gates.size(), " barriers")
		track.free()
		set_meta(&"quick_track", id)
		set_meta(&"quick_solo", i % 2 == 0)
		change_scene_to_file(Trip.PARTY)
		await scene_changed
		var party := current_scene
		if not party or not party.get("_track") is UrbanTrack:
			_check(false, id + " no urban track")
			break
		var stage: Node3D = party.get("_stage")
		var world := stage.get_node("World")
		_check(not stage.has_node("Traffic"), "traffic on course")
		_check(party.racers.size() == 1 - i % 2, id + " automatic entry")
		if "drive" in OS.get_cmdline_user_args():
			await _drive(party, id)
			unload_current_scene()
			await process_frame
			continue
		if i % 2 == 1:
			party.join("keys")
		for pad in i % 4:
			party.join("pad" + str(pad))
		party.rivals_wanted = 3 if i == 0 else 0
		party.start()
		for frame in 12:
			await physics_frame
		_check(party.get("_splits").screens[0].get_camera_3d() != null, "no camera")
		for j in party.racers.size():
			_check(world.call("has_ground", party.racers[j].car.global_position), id + " grid")
			_check(party.get("_splits").screens[j].get_camera_3d() != null, id + " split")
		if i == 0:
			_check(party.rivals.size() == 3, "no rivals")
			var here: Vector3 = party.rivals[0].car.global_position
			for frame in 960:
				await physics_frame
			print(
				"Grid ",
				here,
				" now ",
				party.rivals[0].car.global_position,
				" clock ",
				party.race.clock()
			)
			_check(
				party.rivals[0].car.global_position.distance_to(here) > 8, "rivals did not drive"
			)
		if i == 1:
			var far: Vector3 = party.get("_track").point_at(2000)
			stage.ensure_ground(far)
			_check(
				(
					world.call("has_ground", far)
					and world.call("has_ground", party.racers[0].car.global_position)
				),
				"lost first player's road"
			)
		party.start()
		party.call("_go_to_join")
		await process_frame
		unload_current_scene()
		await process_frame
	if not failed:
		print("OK: six city circuits and exit barriers")
	quit(1 if failed else 0)


# A production driver must negotiate every corner and trigger the finish,
# not merely visit the map points in order.
func _drive(party: Node, id: String) -> void:
	if party.racers.is_empty():
		party.join("keys")
	party.rivals_wanted = 0
	party.laps = 1
	party.start()
	var car: RigidBody3D = party.racers[0].car
	car.set("player_controlled", false)
	car.call("race_laps", party.get("_track").route_points(), 0.83, 1.0)
	for frame in 42000:
		await physics_frame
		if party.race.is_over():
			break
	var home: float = party.race.standing(0).home_s
	_check(home > 0, id + " did not finish")
	print(id, " lap ", home)
