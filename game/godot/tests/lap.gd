# Headless lap test: the car's own autopilot (dc-vehicle `Autopilot`, in Rust)
# drives one full lap of the circuit through the real physics, over the hill,
# the banked turns, the hairpin, the chicane, the cobbles, the wet patch and
# the speed bumps. The script only sets the route and checks the result.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/lap.gd
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const CIRCUIT := "res://tracks/circuit.tscn"
const TICK := 1.0 / 120.0
const SETTLE_S := 2.0
const TIME_LIMIT_S := 300.0
const BUMP_SPEED_KMH := 35.0
# The limit starts this far before each bump and ends this far after it, m.
const BUMP_BEFORE_M := 8.0
const BUMP_AFTER_M := 6.0
const MAX_OFF_CENTRE_M := 6.5

var _scene: Node3D
var _car: RigidBody3D
var _track: Node3D
var _track_ready := false
var _time := 0.0
var _max_off := 0.0
var _max_kmh := 0.0
var _max_height := -INF
var _min_up := 1.0
var _airborne_s := 0.0


func _initialize() -> void:
	PlayerGarage.use(PlayerGarage.new(""))
	if not ClassDB.class_exists("DcCar"):
		_finish("class DcCar is not registered; was the extension built and imported?")
		return
	_scene = (load(CIRCUIT) as PackedScene).instantiate() as Node3D
	_car = _scene.get_node("Car") as RigidBody3D
	if not _car.has_method("follow_route"):
		_car = null
		_finish("DcCar has no follow_route; rebuild the extension (cargo build -p dc-bridge)")
		return
	_car.set("player_controlled", false)
	_track = _scene.get_node("Track") as Node3D
	root.add_child(_scene)


func _physics_process(_delta: float) -> bool:
	if _car == null:
		return false
	if not _track_ready and not _prepare_track():
		return true
	_time += TICK
	if not _car.global_position.is_finite():
		_finish("car position is not finite after %.1f s" % _time)
		return true
	if _time < SETTLE_S:
		_car.call("set_controls", 0.0, 0.0, 0.0, 1.0)
		return false
	if not _car.call("has_autopilot") and not _start_autopilot():
		return true
	return _step_lap()


func _start_autopilot() -> bool:
	if not _car.call("follow_route", _track.call("route_points"), true):
		_finish("DcCar refused the circuit route")
		return false
	for bump_name in ["SpeedBump1", "SpeedBump2"]:
		var bump := _scene.get_node("Surfaces/" + bump_name) as Node3D
		var at: float = _car.call("route_distance_of", bump.global_position)
		_car.call("limit_route_speed", at - BUMP_BEFORE_M, at + BUMP_AFTER_M, BUMP_SPEED_KMH)
	return true


func _step_lap() -> bool:
	_track_stats()
	var length: float = _car.call("route_length")
	var progress: float = _car.call("route_progress")
	if progress >= length:
		_finish_lap(length)
		return true
	if _time > TIME_LIMIT_S:
		_finish("no full lap in %.0f s: %.0f of %.0f m" % [TIME_LIMIT_S, progress, length])
		return true
	return false


func _prepare_track() -> bool:
	_track_ready = true
	var length: float = _track.call("length")
	if length < 1000.0:
		_finish("circuit curve is too short: %.1f m" % length)
		return false
	var ground := _scene.get_node("Ground")
	var cobble := _scene.get_node("Surfaces/Cobblestone")
	var wet := _scene.get_node("Surfaces/WetPatch")
	var ramp := _scene.get_node_or_null("Paddock/Ramp")
	var cone := _scene.get_node_or_null("Paddock/Cone8")
	if float(ground.get_meta("dc_grip")) >= float(cobble.get_meta("dc_grip")):
		_finish("grass grip should be lower than cobblestone grip")
		return false
	if float(wet.get_meta("dc_grip")) >= float(cobble.get_meta("dc_grip")):
		_finish("wet grip should be lower than cobblestone grip")
		return false
	if ramp == null or cone == null:
		_finish("paddock ramp or slalom cones missing")
		return false
	_report_track()
	return true


func _radius_at(offset: float) -> float:
	var a: Vector3 = _track.call("point_at", offset - 6.0)
	var b: Vector3 = _track.call("point_at", offset)
	var c: Vector3 = _track.call("point_at", offset + 6.0)
	a.y = 0.0
	b.y = 0.0
	c.y = 0.0
	# Circumradius of three points on the ground plane.
	var cross := (b - a).cross(c - a).length()
	if cross < 1e-4:
		return 1e4
	return a.distance_to(b) * b.distance_to(c) * c.distance_to(a) / (2.0 * cross)


func _track_stats() -> void:
	_max_off = maxf(_max_off, float(_car.call("route_offset")))
	_max_kmh = maxf(_max_kmh, float(_car.call("speed_kmh")))
	_max_height = maxf(_max_height, _car.global_position.y)
	_min_up = minf(_min_up, _car.global_transform.basis.y.dot(Vector3.UP))
	if int(_car.call("wheels_in_contact")) == 0:
		_airborne_s += TICK


func _report_track() -> void:
	var length: float = _track.call("length")
	var min_radius := INF
	var max_grade := 0.0
	var distance := 0.0
	while distance < length:
		min_radius = minf(min_radius, _radius_at(distance))
		var a: Vector3 = _track.call("point_at", distance)
		var b: Vector3 = _track.call("point_at", distance + 5.0)
		var flat := Vector2(b.x - a.x, b.z - a.z).length()
		max_grade = maxf(max_grade, absf(b.y - a.y) / flat)
		distance += 2.0
	print(
		(
			"  circuito: %.0f m, menor raio %.0f m, rampa máxima %.0f%%"
			% [length, min_radius, max_grade * 100.0]
		)
	)


func _finish_lap(length: float) -> void:
	var failures: Array[String] = []
	if _max_off > MAX_OFF_CENTRE_M:
		failures.append("left the road: %.1f m from the centre line" % _max_off)
	if _max_height < 14.0:
		failures.append("did not climb the hill: max height %.1f m" % _max_height)
	if _min_up < 0.7:
		failures.append("rolled too far: up vector %.2f" % _min_up)
	if _airborne_s > 0.5:
		failures.append("airborne for %.2f s" % _airborne_s)
	var lap_s := _time - SETTLE_S
	var avg_kmh := length / lap_s * 3.6
	print(
		(
			"  volta: %.1f s, %.0f m, média de %.0f km/h, máxima de %.0f km/h"
			% [lap_s, length, avg_kmh, _max_kmh]
		)
	)
	print(
		(
			"  maior afastamento %.1f m, topo %.1f m, inclinação mín. %.2f, %.2f s no ar"
			% [_max_off, _max_height, _min_up, _airborne_s]
		)
	)
	if failures.is_empty():
		_finish("")
	else:
		_finish("; ".join(failures))


func _finish(failure: String) -> void:
	if failure.is_empty():
		print("OK: the Rust autopilot drives a full lap of the circuit")
		quit(0)
	else:
		printerr("FAIL: " + failure)
		quit(1)
