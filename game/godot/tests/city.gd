# Headless city test: opens a map, then lets the autopilot drive whole streets
# while blocks load and go. It fails on lost ground, a stuck or crashed car, a car
# stopped by nothing, headlights inside the bodywork, walls without their relief, or
# a block that costs too much of one frame.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/city.gd -- map=<folder>
# The folder comes from tools/osm-import, or from the made-up map of
# `cargo run -p dc-world --example toy_map -- <folder>`.
# `streets=Avenida Paulista;Rua Augusta` picks the streets; by default the one
# at the first start. `kmh=110` drives them faster than the usual 70.
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const Graphics := preload("res://shared/graphics/graphics.gd")
const MotionBlur := preload("res://shared/graphics/motion_blur.gd")
const FrameKeeper := preload("res://shared/graphics/frame_keeper.gd")
const SETTINGS := "user://city_test_settings.cfg"
const CITY := "res://world/paulista.tscn"
const TICK := 1.0 / 120.0
const SETTLE_S := 1.0
const STUCK_S := 12.0
const MAX_OFFSET_M := 6.0
## Nothing on an empty street takes this much speed in one step, m/s.
const JERK_MPS := 3.0
## A street may end at the hoarding round the map, which does stop a car, m.
const LAST_M := 12.0
## Where the bumper ends, ahead of the middle of the car, m.
const BUMPER_Z := -2.047
## Under the streets there is nothing to stand on: from here the car falls, and by
## this time the game has brought it back.
const UNDER_M := 5.0
const FALL_S := 3.2
## Surfaces in world/grain.gdshaderinc.
const RELIEF_LAYERS := 12

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _streets: PackedStringArray
var _street := ""
var _phase := "settle"
var _top_kmh := 70.0
var _time := 0.0
var _still := 0.0
var _progress := 0.0
var _offset := 0.0
var _air := 0.0
var _velocity := Vector3.ZERO
## Where the car stood before it was thrown under the map.
var _stood := Vector3.ZERO
var _most_full := 0
var _worst_ms := 0.0
var _report: Array[String] = []
var _failures: Array[String] = []


func _initialize() -> void:
	PlayerGarage.file = ""
	GameSettings.use(GameSettings.new(SETTINGS))
	var folder := ""
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			folder = argument.substr(4)
		if argument.begins_with("streets="):
			_streets = argument.substr(8).split(";")
		if argument.begins_with("kmh="):
			_top_kmh = float(argument.substr(4))
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_car = _city.get_node("Car")
	_car.set("player_controlled", false)
	if not folder.is_empty():
		_world.set("folder", folder)
	# The autopilot keeps to its line whatever is ahead; tests/traffic.gd has the
	# cars and tests/racers.gd the racers.
	_city.get_node("Traffic").set("most", 0)
	_city.get_node("StreetRacers").set("enabled", false)
	root.add_child(_city)
	# _ready runs before the first frame.
	_check.call_deferred()


func _check() -> void:
	if not bool(_world.call("is_open")):
		_finish("no map; pass map=<folder>")
		return
	if (_world.call("attribution") as PackedStringArray).is_empty():
		_failures.append("the map credits nobody")
	if _streets.is_empty():
		_streets = [_name_here()]
	_check_relief()


# Walls, roads, roofs and trims read the surfaces that the game draws as it opens.
func _check_relief() -> void:
	var layers := 0
	for kind: ShaderMaterial in _city.get("materials").get("all"):
		var code := kind.shader.code
		if not (code.contains("/grain.gdshaderinc") or code.contains("/masonry.gdshaderinc")):
			continue
		var relief := kind.get_shader_parameter(&"grain_map") as Texture2DArray
		layers = relief.get_layers() if relief != null else 0
		if layers != RELIEF_LAYERS:
			_failures.append("%s has %d layers of relief" % [kind.shader.resource_path, layers])
	if layers == 0:
		_failures.append("no surface of the city has relief")


func _name_here() -> String:
	var at := _car.global_position
	return _world.call("street_at", Vector2(at.x, at.z))


func _physics_process(_delta: float) -> bool:
	_time += TICK
	match _phase:
		"settle":
			if _time > SETTLE_S:
				_settled()
		"fall":
			if _time > FALL_S:
				_check_return()
		"drive":
			_watch()
	return false


func _settled() -> void:
	if int(_car.call("wheels_in_contact")) != 4:
		_finish("the car does not stand on the road at the start")
		return
	_check_weather()
	_check_hours()
	_check_headlights()
	_check_graphics()
	_check_keeper()
	_check_mirror()
	_stood = _car.global_position
	_car.global_position += Vector3.DOWN * UNDER_M
	_phase = "fall"
	_time = 0.0


func _check_return() -> void:
	var gap := _car.global_position - _stood
	if absf(gap.y) > 1.0 or gap.length() > 15.0:
		_failures.append("a car under the map stays there, %s from the road" % gap)
	_next_street()


func _check_weather() -> void:
	var road := _road_grip()
	for weather: String in ["dry", "wet"]:
		_city.set("weather", weather)
		_city.call("apply_look")
	var wet := _road_grip()
	_check_rain()
	_city.set("weather", "dry")
	_city.call("apply_look")
	if not (wet < _road_grip()):
		_failures.append("rain does not make the road slippery (%.2f, %.2f)" % [road, wet])


# In the rain drops break on the road under the car, and the picture has its colours.
func _check_rain() -> void:
	if not (_city.get_node("Splashes") as GPUParticles3D).emitting:
		_failures.append("no drop breaks on the ground in the rain")
	var air: Environment = (_city.get_node("WorldEnvironment") as WorldEnvironment).environment
	if air.adjustment_color_correction == null:
		_failures.append("the picture has no table of colours")
	var road: Plane = (_city.get("_road") as RefCounted).get("plane")
	if road.normal.y < 0.9 or absf(road.distance_to(_car.global_position)) > 0.8:
		_failures.append("the plane of the road is off the car: %s" % road)


# The sun crosses the sky, the lamps know when to come on, and a new hour is
# reached little by little.
func _check_hours() -> void:
	var sun := _city.get_node("Sun") as DirectionalLight3D
	var lamps := _city.get_node("StreetLights")
	_city.call("set_sky", 7.5, "dry")
	var morning := sun.global_basis.z
	_city.call("set_sky", 17.0, "dry")
	var afternoon := sun.global_basis.z
	if not (morning.x > 0.5 and afternoon.x < -0.5 and morning.y > 0.0 and afternoon.y > 0.0):
		_failures.append("the sun goes from %s to %s" % [morning, afternoon])
	if float(lamps.get("strength")) > 0.0:
		_failures.append("the street lamps are on in the afternoon")
	_city.call("drift_sky", 21.0, "wet")
	if float(lamps.get("strength")) > 0.0:
		_failures.append("the night came at once")
	for _i in 200:
		_city.call("_process", 0.25)
	if float(lamps.get("strength")) < 1.0 or not bool(_city.get("night")):
		_failures.append("the night did not come")
	_city.call("set_sky", 12.0, "dry")


# They follow the car as it is drawn. Smoothed by the engine as well, they would
# trail behind, into the bodywork, and the nose would shade them now and then.
func _check_headlights() -> void:
	var lamps: Node3D = _city.get_node("CarBeams").get("_head")
	if lamps.is_physics_interpolated() or lamps.position.z > BUMPER_Z:
		_failures.append("the headlights flicker inside the bodywork")


# Every level of the menu reaches the air, the lamps, the shop windows and the car.
func _check_graphics() -> void:
	var settings := GameSettings.shared()
	var graphics := _city.get_node("Graphics")
	var air: Environment = (_city.get_node("WorldEnvironment") as WorldEnvironment).environment
	var lights := _city.get_node("StreetLights")
	for level: String in ["light", "high", "top", "normal"]:
		settings.call("choose", GameSettings.GRAPHICS, level)
		graphics.call("apply")
		var look: Dictionary = Graphics.LEVELS[level]
		var there := {
			"ssao": air.ssao_enabled,
			"ssil": air.ssil_enabled,
			"ssr": air.ssr_enabled,
			"mist": air.volumetric_fog_enabled,
			"lamp_shadows_m": lights.get("shadows_m"),
			"shop_lights": lights.get("shops"),
			"mirror": _car.get_node("Mirror").get("pace"),
			"blur": MotionBlur.samples,
			"sun_blur": (_city.get_node("Sun") as DirectionalLight3D).shadow_blur,
		}
		for part: String in there:
			if there[part] != look[part]:
				_failures.append("graphics %s: %s is %s" % [level, part, there[part]])


# A card that takes `flat` ms and `points` more for each point drawn in place of one: the
# picture gives way until it keeps up, stays there, and comes back where there is room.
func _check_keeper() -> void:
	const FULL := 1.4
	var keeper := FrameKeeper.new()
	var drive := func(seconds: float, flat: float, points: float) -> int:
		var changes := 0
		var left := seconds * 1000.0
		while left > 0.0:
			var wide := keeper.pixels(FULL)
			var card := flat + points * wide * wide
			var frame := maxf(1000.0 / 60.0, card + (4.0 if keeper.is_mirror_live() else 0.0))
			changes += int(keeper.follow(frame, card, FULL))
			left -= frame
		return changes
	if drive.call(30.0, 2.0, 4.0) > 0:
		_failures.append("the picture gave way with the card at ease")
	drive.call(30.0, 6.0, 6.5)
	if keeper.pixels(FULL) >= FULL or keeper.pixels(FULL) < 1.0:
		_failures.append("a slow card draws %.2f points" % keeper.pixels(FULL))
	if drive.call(120.0, 6.0, 6.5) > 4:
		_failures.append("the picture goes back and forth on a street that only just fits")
	drive.call(600.0, 2.0, 4.0)
	if not is_equal_approx(keeper.pixels(FULL), FULL):
		_failures.append("the picture never came back to its best")
	keeper.reset()
	for _i in 2000:
		keeper.follow(30.0, 8.0, FULL)
	if keeper.step > 0:
		_failures.append("the picture gave way to a game that is slow on its own")


# The street only becomes a mirror in the rain and for whoever asks for it, and then the
# screen stops mirroring it too. It lies flat on the road.
func _check_mirror() -> void:
	var settings := GameSettings.shared()
	var mirror := _city.get_node("StreetMirror")
	var air: Environment = (_city.get_node("WorldEnvironment") as WorldEnvironment).environment
	settings.call("choose", GameSettings.GRAPHICS, "high")
	_city.get_node("Graphics").call("apply")
	for wet: bool in [false, true]:
		_city.set("weather", "wet" if wet else "dry")
		_city.call("apply_look")
		if float(mirror.get("share")) > 0.0:
			_failures.append("the street mirrors the city before anyone asked")
		settings.call("choose", GameSettings.REFLECTION, "on")
		if not bool(_city.call("is_covered")) or float(mirror.get("share")) == 0.0:
			_failures.append("the mirror of the street should get ready behind the curtain")
		mirror.set("rehearsing", false)
		if (float(mirror.get("share")) > 0.0) != wet or air.ssr_enabled == wet:
			_failures.append("the mirror of the street is wrong with wet %s" % wet)
		settings.call("choose", GameSettings.REFLECTION, "off")
		if not air.ssr_enabled:
			_failures.append("without the mirror, the screen should mirror the street")
	settings.call("choose", GameSettings.GRAPHICS, "normal")
	_city.get_node("Graphics").call("apply")


func _road_grip() -> float:
	var at := _car.global_position
	var ray := PhysicsRayQueryParameters3D.create(at + Vector3.UP, at + Vector3.DOWN * 3.0)
	ray.exclude = [_car.get_rid()]
	var hit := _car.get_world_3d().direct_space_state.intersect_ray(ray)
	return float((hit["collider"] as Node).get_meta("dc_grip")) if hit.has("collider") else 0.0


func _next_street() -> void:
	if _streets.is_empty():
		_finish()
		return
	_street = _streets[0]
	_streets.remove_at(0)
	var route := _longest_route(_street)
	if route.size() < 2:
		_finish("no way to drive along '%s'" % _street)
		return
	_world.call("load_around", route[0])
	# A street may start at that hoarding as well.
	if not bool(_world.call("has_ground", route[0])):
		route = _from(route, LAST_M)
		_world.call("load_around", route[0])
	var way := route[1] - route[0]
	var start := Transform3D(Basis(Vector3.UP, atan2(-way.x, -way.z)), route[0])
	_city.call("place_car", start)
	if not bool(_car.call("follow_route", route, false)):
		_finish("the autopilot refused '%s'" % _street)
		return
	_car.call("limit_route_speed", 0.0, _car.call("route_length"), _top_kmh)
	_world.call("take_stats")
	_phase = "drive"
	_time = 0.0
	_still = 0.0
	_progress = 0.0
	_offset = 0.0
	_worst_ms = 0.0
	_most_full = 0
	_velocity = Vector3.ZERO


# From end to end: try every way in and keep the longest.
func _longest_route(name: String) -> PackedVector3Array:
	var best := PackedVector3Array()
	var length := 0.0
	for street: Dictionary in _world.call("map_streets"):
		if street["name"] != name:
			continue
		var points: PackedVector2Array = street["points"]
		var way := points[1] - points[0]
		for turn: float in [1.0, -1.0]:
			var from := points[0] if turn > 0.0 else points[-1]
			var route: PackedVector3Array = _world.call(
				"route_along", name, Vector3(from.x, 0, from.y), Vector3(way.x, 0, way.y) * turn
			)
			var total := 0.0
			for i in route.size() - 1:
				total += route[i].distance_to(route[i + 1])
			if total > length:
				length = total
				best = route
	return best


func _from(route: PackedVector3Array, along: float) -> PackedVector3Array:
	while route.size() > 2 and route[0].distance_to(route[1]) <= along:
		along -= route[0].distance_to(route[1])
		route.remove_at(0)
	route[0] = route[0].move_toward(route[1], along)
	return route


func _watch() -> void:
	var at := _car.global_position
	var done := float(_car.call("route_progress"))
	_offset = maxf(_offset, absf(float(_car.call("route_offset"))))
	_still = 0.0 if done > _progress + 0.05 else _still + TICK
	_progress = maxf(_progress, done)
	_air = _air + TICK if int(_car.call("wheels_in_contact")) == 0 else 0.0
	if Engine.get_physics_frames() % 30 == 0:
		var stats: Dictionary = _world.call("take_stats")
		_worst_ms = maxf(_worst_ms, stats["worst_ms"])
		_most_full = maxi(_most_full, stats["full"])
	var where := "%s, %.0f m along, at %s" % [_street, _progress, at.round()]
	var velocity := _car.linear_velocity.slide(Vector3.UP)
	var lost := (_velocity - velocity).length()
	_velocity = velocity
	# Downhill the car may roll a little past the last point.
	var left := float(_car.call("route_length")) - done
	if lost > JERK_MPS and left > LAST_M:
		_finish("something stopped the car, %.1f m/s at once: %s" % [lost, where])
	elif bool(_car.call("route_arrived")) or left < 4.0 or (left < LAST_M and _still > 1.0):
		_report.append(
			(
				"%s: %.0f m in %.0f s, %.1f m off the line at most, %d full blocks, %.1f ms loading"
				% [_street, _car.call("route_length"), _time, _offset, _most_full, _worst_ms]
			)
		)
		_next_street()
	elif not bool(_world.call("has_ground", at)):
		_finish("drove past the loaded map: " + where)
	elif _air > 1.5:
		_finish("the car is falling: " + where)
	elif _car.global_basis.y.y < 0.5:
		_finish("the car rolled over: " + where)
	elif _offset > MAX_OFFSET_M:
		_finish("the car left the road: " + where)
	elif _still > STUCK_S:
		_finish("the car is stuck: " + where)


func _finish(problem := "") -> void:
	_phase = "done"
	DirAccess.remove_absolute(ProjectSettings.globalize_path(SETTINGS))
	if not problem.is_empty():
		_failures.append(problem)
	for line in _report:
		print("  " + line)
	for failure in _failures:
		push_error("city: " + failure)
	if _failures.is_empty():
		print("OK: the city loads around the car and its streets can be driven whole")
	quit(0 if _failures.is_empty() else 1)
