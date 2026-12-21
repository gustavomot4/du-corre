# Headless lap test: an autopilot drives one full lap of the circuit through
# the real physics, over the hill, the banked turns, the hairpin, the chicane,
# the cobbles, the wet patch and the speed bumps.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/lap.gd
extends SceneTree

const CIRCUIT := "res://tracks/circuit.tscn"
const TICK := 1.0 / 120.0
const SETTLE_S := 2.0
const TIME_LIMIT_S := 300.0
const WHEELBASE_M := 2.47
const GRIP_G := 0.8
const BRAKE_MPS2 := 5.0
const BUMP_SPEED_KMH := 35.0
const MAX_OFF_CENTRE_M := 6.5

var _scene: Node3D
var _car: RigidBody3D
var _track: Node3D
var _bump_offsets: Array[float] = []
var _track_ready := false
var _time := 0.0
var _progress := 0.0
var _last_offset := 0.0
var _max_off := 0.0
var _max_kmh := 0.0
var _max_height := -INF
var _min_up := 1.0
var _airborne_s := 0.0


func _initialize() -> void:
	if not ClassDB.class_exists("DcCar"):
		_finish("class DcCar is not registered; was the extension built and imported?")
		return
	_scene = (load(CIRCUIT) as PackedScene).instantiate() as Node3D
	_car = _scene.get_node("Car") as RigidBody3D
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
		_car.call("set_controls", 0.0, 1.0, 0.0, 0.0)
		_last_offset = _track.call("offset_of", _car.global_position)
		return false
	return _step_lap()


func _step_lap() -> bool:
	var length: float = _track.call("length")
	var offset: float = _track.call("offset_of", _car.global_position)
	var step := fposmod(offset - _last_offset, length)
	if step > length * 0.5:
		step -= length
	_progress += step
	_last_offset = offset
	_track_stats(offset)
	_drive(offset)

	if _progress >= length:
		_finish_lap(length)
		return true
	if _time > TIME_LIMIT_S:
		_finish("no full lap in %.0f s: %.0f of %.0f m" % [TIME_LIMIT_S, _progress, length])
		return true
	return false


func _prepare_track() -> bool:
	_track_ready = true
	var length: float = _track.call("length")
	if length < 1000.0:
		_finish("circuit curve is too short: %.1f m" % length)
		return false
	for bump_name in ["SpeedBump1", "SpeedBump2"]:
		var bump := _scene.get_node("Surfaces/" + bump_name) as Node3D
		_bump_offsets.append(_track.call("offset_of", bump.global_position))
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


func _drive(offset: float) -> void:
	var speed: float = _car.linear_velocity.length()
	# Pure pursuit: steer for the arc through a point ahead on the centre line.
	var look := clampf(5.0 + 0.45 * speed, 7.0, 28.0)
	var target: Vector3 = _track.call("point_at", offset + look)
	var local := _car.global_transform.affine_inverse() * target
	var distance_sq := maxf(local.x * local.x + local.z * local.z, 1.0)
	var wheel_angle := -atan(WHEELBASE_M * 2.0 * local.x / distance_sq)
	var kmh := speed * 3.6
	var max_angle := deg_to_rad(lerpf(33.0, 6.0, clampf(kmh / 150.0, 0.0, 1.0)))
	var steer := clampf(wheel_angle / max_angle, -1.0, 1.0)

	var wanted := _target_speed(offset)
	var throttle := clampf((wanted - speed) * 0.4, 0.0, 1.0)
	var brake := clampf((speed - wanted) * 0.25, 0.0, 1.0)
	_car.call("set_controls", throttle, brake, steer, 0.0)


# The slowest of: what each upcoming bend allows, reduced by the distance left
# to brake for it, and the speed limit over the bumps.
func _target_speed(offset: float) -> float:
	var wanted := 160.0 / 3.6
	var distance := 0.0
	while distance <= 120.0:
		var radius := _radius_at(offset + distance)
		var corner := sqrt(GRIP_G * 9.81 * radius)
		wanted = minf(wanted, sqrt(corner * corner + 2.0 * BRAKE_MPS2 * distance))
		distance += 4.0
	var length: float = _track.call("length")
	for bump in _bump_offsets:
		var ahead := fposmod(bump - offset, length)
		var limit := BUMP_SPEED_KMH / 3.6
		if ahead < 60.0 or ahead > length - 6.0:
			var braking_room := maxf(ahead - 8.0, 0.0)
			wanted = minf(wanted, sqrt(limit * limit + 2.0 * BRAKE_MPS2 * braking_room))
	return wanted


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


func _track_stats(offset: float) -> void:
	var centre: Vector3 = _track.call("point_at", offset)
	var dx := _car.global_position.x - centre.x
	var dz := _car.global_position.z - centre.z
	_max_off = maxf(_max_off, Vector2(dx, dz).length())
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
		print("OK: an autopilot drives a full lap of the circuit")
		quit(0)
	else:
		printerr("FAIL: " + failure)
		quit(1)
