# Headless test of Interlagos: the places of the grid and of the pits stand on the
# ground, cars wait on the grid without sliding, and the autopilot (Rust) drives a whole
# lap inside the white lines. Then it drives in from the street, through the two open
# gates. The map comes from `osm-import build --area interlagos`.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/interlagos.gd
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const PLACE := "res://tracks/interlagos.tscn"
const TICK := 1.0 / 120.0
const SETTLE_S := 3.0
const TIME_LIMIT_S := 420.0
const PLACES := 22
const LENGTH_M := Vector2(4280.0, 4325.0)
## How far the asphalt may be from where the file says that it is, m.
const GROUND_SLACK_M := 0.12
const SLIDE_M := 0.5
## From the square to the track: by the houses of the gate, round the outside of the
## track and in where it climbs to the pits.
const WAY_IN: Array[Vector2] = [
	Vector2(-4652, 15480),
	Vector2(-4634, 15480),
	Vector2(-4624, 15479),
	Vector2(-4610, 15473),
	Vector2(-4601, 15458),
	Vector2(-4595, 15425),
	Vector2(-4591, 15405),
	Vector2(-4589, 15385),
	Vector2(-4586, 15365),
	Vector2(-4577, 15345),
	Vector2(-4572, 15325),
	Vector2(-4566, 15305),
	Vector2(-4562, 15285),
	Vector2(-4557, 15265),
	Vector2(-4552, 15245),
	Vector2(-4547, 15225),
	Vector2(-4543, 15205),
	Vector2(-4538, 15185),
	Vector2(-4533, 15165),
	Vector2(-4530, 15145),
	Vector2(-4515, 15125),
	Vector2(-4499, 15109),
	Vector2(-4483, 15093),
	Vector2(-4467, 15077),
	Vector2(-4451, 15061),
	Vector2(-4435, 15047),
	Vector2(-4415, 15036),
	Vector2(-4395, 15024),
	Vector2(-4375, 15012),
	Vector2(-4355, 15005),
	Vector2(-4335, 15001.5),
	Vector2(-4318, 14999.5),
	Vector2(-4306, 14999),
	Vector2(-4297, 15000.5),
	Vector2(-4292.5, 15005),
	Vector2(-4296, 15009),
	Vector2(-4306, 15012),
	Vector2(-4317, 15021),
	Vector2(-4329, 15038),
	Vector2(-4349, 15048),
	Vector2(-4369, 15053),
	Vector2(-4389, 15060),
	Vector2(-4392, 15061),
]
const WAY_IN_KMH := 45.0
const WAY_IN_S := 150.0
## The half turn behind the gate of the inner road, a place of `WAY_IN`, and how far
## around it the car crawls.
const TIGHT := Vector2(-4292.5, 15005)
const TIGHT_M := 16.0
const TIGHT_KMH := 10.0

var _scene: Node3D
var _car: RigidBody3D
var _track: Node3D
var _time := 0.0
var _wrong: Array[String] = []
var _spot := Vector3.ZERO
var _outside := 0.0
var _outside_at := 0.0
var _top_kmh := 0.0
var _flight_s := 0.0
var _gap := 0.0
var _seen := {}
var _entering := false


func _initialize() -> void:
	PlayerGarage.file = ""
	_scene = (load(PLACE) as PackedScene).instantiate() as Node3D
	_car = _scene.get_node("Car") as RigidBody3D
	_car.set("player_controlled", false)
	_track = _scene.get_node("Track") as Node3D
	root.add_child(_scene)


func _physics_process(_delta: float) -> bool:
	if _time == 0.0:
		if not bool(_scene.get_node("World").call("is_open")):
			print("SKIP: no map of Interlagos; make it with osm-import build --area interlagos")
			quit(0)
			return true
		_check_places()
		_spot = _car.global_position
	_time += TICK
	if _entering:
		return _come_in()
	if _time < SETTLE_S:
		_car.call("set_controls", 0.0, 0.0, 0.0, 1.0)
		return false
	if not _car.call("has_autopilot"):
		var slid := Vector2(_car.global_position.x - _spot.x, _car.global_position.z - _spot.z)
		if slid.length() > SLIDE_M:
			_wrong.append("slid %.2f m on the grid" % slid.length())
		_car.call("follow_route", _track.call("route_points"), true)
	_watch()
	var progress: float = _car.call("route_progress")
	if progress < float(_car.call("route_length")):
		if _time > TIME_LIMIT_S:
			_wrong.append("no full lap in %.0f s: %.0f m" % [TIME_LIMIT_S, progress])
			_report_lap()
			_finish()
			return true
		return false
	_report_lap()
	_go_to_the_street()
	return false


func _check_places() -> void:
	var length: float = _track.call("length")
	if length < LENGTH_M.x or length > LENGTH_M.y:
		_wrong.append("the lap has %.0f m" % length)
	var grid: Array = _track.call("grid")
	if grid.size() != PLACES:
		_wrong.append("%d places on the grid" % grid.size())
	# The pole is behind the line, and everybody looks ahead.
	var line: float = _track.call("offset_of", (_track.get_node("StartLine") as Node3D).position)
	for i in grid.size():
		var place: Transform3D = grid[i]
		var at: float = _track.call("offset_of", place.origin)
		var behind := fposmod(line - at, length)
		if absf(behind - 5.6 - 8.0 * i) > 4.0:
			_wrong.append("place %d is %.1f m behind the line" % [i + 1, behind])
		var way: Vector3 = _track.call("point_at", at + 3.0) - _track.call("point_at", at)
		if way.normalized().dot(-place.basis.z) < 0.98:
			_wrong.append("place %d looks away" % (i + 1))


func _watch() -> void:
	var at: float = _track.call("offset_of", _car.global_position)
	var middle: Vector3 = _track.call("point_at", at)
	var gap := _car.global_position - middle
	var over := Vector2(gap.x, gap.z).length() - float(_track.call("half_width", at))
	if over > _outside:
		_outside = over
		_outside_at = at
	_top_kmh = maxf(_top_kmh, float(_car.call("speed_kmh")))
	if int(_car.call("wheels_in_contact")) == 0:
		_flight_s += TICK
	var here: int = int(at / 10.0)
	if not _seen.has(here):
		_seen[here] = true
		_check_ground(middle)


func _check_ground(middle: Vector3) -> void:
	var ray := PhysicsRayQueryParameters3D.create(
		middle + Vector3.UP * 3, middle + Vector3.DOWN * 3
	)
	ray.exclude = [_car.get_rid()]
	var hit := _scene.get_world_3d().direct_space_state.intersect_ray(ray)
	if hit.is_empty():
		_wrong.append("no ground at %.0f m" % float(_track.call("offset_of", middle)))
		return
	_gap = maxf(_gap, absf((hit["position"] as Vector3).y - middle.y))


func _report_lap() -> void:
	var lap_s := _time - SETTLE_S
	var length: float = _track.call("length")
	print("  volta de %.0f m em %.1f s, máxima de %.0f km/h" % [length, lap_s, _top_kmh])
	print(
		(
			"  fora da linha branca %.1f m (aos %.0f m), %.2f s no ar, chão a %.2f m do medido"
			% [_outside, _outside_at, _flight_s, _gap]
		)
	)
	if _outside > 0.0:
		_wrong.append("left the track by %.1f m at %.0f m" % [_outside, _outside_at])
	if _flight_s > 0.3:
		_wrong.append("%.2f s in the air" % _flight_s)
	if _gap > GROUND_SLACK_M:
		_wrong.append("the ground is %.2f m away from the file" % _gap)


func _go_to_the_street() -> void:
	_entering = true
	_time = 0.0
	_scene.get_node("World").call("load_around", Vector3(WAY_IN[0].x, 0.0, WAY_IN[0].y))
	var route := PackedVector3Array()
	for point in WAY_IN:
		route.append(Vector3(point.x, 0.0, point.y))
	var ground := _floor(route[0])
	var way := route[1] - route[0]
	var turn := Basis(Vector3.UP, atan2(-way.x, -way.z))
	_car.call("stop_autopilot")
	_car.global_transform = Transform3D(turn, ground + Vector3.UP * 0.3)
	_car.linear_velocity = Vector3.ZERO
	_car.angular_velocity = Vector3.ZERO
	_car.call("reset_car")
	_car.call("follow_route", route, false)
	_car.call("limit_route_speed", 0.0, _car.call("route_length"), WAY_IN_KMH)
	var tight := 0.0
	for i in WAY_IN.find(TIGHT):
		tight += WAY_IN[i].distance_to(WAY_IN[i + 1])
	_car.call("limit_route_speed", tight - TIGHT_M, tight + TIGHT_M, TIGHT_KMH)


func _floor(point: Vector3) -> Vector3:
	var ray := PhysicsRayQueryParameters3D.create(
		Vector3(point.x, 20.0, point.z), Vector3(point.x, -120.0, point.z)
	)
	ray.exclude = [_car.get_rid()]
	var hit := _scene.get_world_3d().direct_space_state.intersect_ray(ray)
	return hit.get("position", Vector3(point.x, -36.0, point.z))


func _come_in() -> bool:
	var left := float(_car.call("route_length")) - float(_car.call("route_progress"))
	if left > 6.0 and _time < WAY_IN_S:
		return false
	if left > 6.0:
		_wrong.append("stopped %.0f m before the track at %s" % [left, _car.global_position])
	else:
		print("  da rua até a pista em %.0f s" % _time)
	_finish()
	return true


func _finish() -> void:
	if _wrong.is_empty():
		print("OK: Interlagos is ready for a race")
		quit(0)
	else:
		printerr("FAIL: " + "; ".join(_wrong))
		quit(1)
