# Headless 120 Hz integration check for the drivable Paulista avenue:
# verifies the HUD map, 4-wheel contact, live wet/damp/dry grip updates (D-016), V07 lamp and
# patrol toggles, an autopilot slalom past parked avenue cars, and a 90-degree
# turn onto the 1.5 % sloped cross-street.
extends RefCounted

const SETTLE_S := 0.75
const LEG_TIMEOUT_S := 18.0

var _host: Node3D
var _car: RigidBody3D
var _phase := 0
var _phase_time := 0.0
var _max_kmh := 0.0
var _min_parked_dist := INF
var _saw_brake_light := false
var _start_y := 0.0


func attach(host: Node3D, car: RigidBody3D) -> void:
	_host = host
	_car = car
	_car.set("player_controlled", false)


func step(delta: float) -> void:
	_phase_time += delta
	if not _car.global_position.is_finite():
		_fail("car position became non-finite in phase %d" % _phase)
		return
	if _car.global_transform.basis.y.y < 0.85:
		_fail("car tipped excessively (up.y=%.2f)" % _car.global_transform.basis.y.y)
		return

	match _phase:
		0:
			_step_settle()
		1:
			_step_avenue_slalom()
		2:
			_step_cross_settle()
		3:
			_step_cross_turn()


func _step_settle() -> void:
	_car.call("set_controls", 0.0, 0.0, 0.0, 1.0)
	if _phase_time < SETTLE_S:
		return
	var contacts := int(_car.call("wheels_in_contact"))
	if contacts != 4:
		_fail("expected 4 grounded wheels at start, got %d" % contacts)
		return
	_start_y = _car.global_position.y
	if not _verify_environment_toggles():
		return
	if not _verify_map():
		return
	if not _start_slalom_route():
		return
	_phase = 1
	_phase_time = 0.0


func _verify_environment_toggles() -> bool:
	var lab: Node = _host.get("lab")
	var colliders: RefCounted = _host.get("colliders")
	var road: StaticBody3D = colliders.get("road_body")
	var initial := String(lab.get("condition"))
	_host.call("set_surface_state", "wet")
	var wet_grip := float(road.get_meta("dc_grip"))
	_host.call("set_surface_state", "damp")
	var damp_grip := float(road.get_meta("dc_grip"))
	_host.call("set_surface_state", "dry")
	var dry_grip := float(road.get_meta("dc_grip"))
	_host.call("set_surface_state", initial)
	if not (wet_grip < damp_grip and damp_grip < dry_grip):
		_fail(
			(
				"expected wet < damp < dry grip, got %.2f / %.2f / %.2f"
				% [wet_grip, damp_grip, dry_grip]
			)
		)
		return false

	if "setting" in lab:
		for _i in 3:
			_host.call("cycle_lamps")
			if not bool(lab.get("lamps").call("validate", lab)):
				_fail("V07 streetlamp validation failed after scheme switch")
				return false
		var patrol_shape: CollisionShape3D = colliders.get("patrol_shape")
		if patrol_shape != null:
			_host.call("toggle_patrol")
			var hidden_disabled := patrol_shape.disabled
			_host.call("toggle_patrol")
			if hidden_disabled == patrol_shape.disabled:
				_fail("patrol collider did not toggle with patrol visibility")
				return false
	return true


# The HUD's map must know the avenue by name and, from V05 on, its buildings.
func _verify_map() -> bool:
	var hud: Node = _host.get_node("Hud")
	var map: Node = hud.get("map")
	if map == null:
		_fail("the HUD shows no map on the avenue")
		return false
	var title := String(map.call("street_at", Vector2(1.75, 2.0)))
	if title != "AV. PAULISTA":
		_fail("the map calls the avenue '%s'" % title)
		return false
	var lots: Variant = _host.get("lab").get("lots")
	var expected: int = (lots as Array).size() if lots is Array else 0
	if (hud.get("_blocks") as Array).size() != expected:
		_fail("the map shows a different number of buildings than the scene")
		return false
	return true


func _start_slalom_route() -> bool:
	# Drives north (-Z) down the wet avenue, shifting slightly left past the
	# patrol car at (5.2, -30) and weaving right into lane x = 4.85 around the
	# parked hatch at (1.75, -54) before returning to lane x = 1.75.
	var route := PackedVector3Array(
		[
			Vector3(1.75, 0.0, 2.0),
			Vector3(1.75, 0.0, -14.0),
			Vector3(1.25, 0.0, -28.0),
			Vector3(1.90, 0.0, -38.0),
			Vector3(4.85, 0.0, -48.0),
			Vector3(4.85, 0.0, -60.0),
			Vector3(1.75, 0.0, -72.0),
			Vector3(1.75, 0.0, -92.0),
		]
	)
	if not bool(_car.call("follow_route", route, false)):
		_fail("DcCar refused avenue slalom route")
		return false
	var length := float(_car.call("route_length"))
	_car.call("limit_route_speed", 0.0, length, 54.0)
	return true


func _step_avenue_slalom() -> void:
	var kmh := float(_car.call("speed_kmh"))
	_max_kmh = maxf(_max_kmh, kmh)
	if float(_car.call("brake_light")) > 0.5:
		_saw_brake_light = true
	var pos := _car.global_position
	var dist_parked := Vector2(pos.x, pos.z).distance_to(Vector2(1.75, -54.0))
	_min_parked_dist = minf(_min_parked_dist, dist_parked)

	if bool(_car.call("route_arrived")) or pos.z <= -89.0:
		if _max_kmh < 36.0:
			_fail("slalom peak speed too low: %.1f km/h" % _max_kmh)
			return
		if _min_parked_dist < 2.1:
			_fail("passed too close to parked car at (1.75, -54): %.2f m" % _min_parked_dist)
			return
		_car.call("stop_autopilot")
		_host.call("respawn_car", Vector3(1.75, 0.12, 2.0))
		_phase = 2
		_phase_time = 0.0
		return

	if _phase_time > LEG_TIMEOUT_S:
		_fail("avenue slalom timed out at z=%.1f m (%.1f km/h)" % [pos.z, kmh])


func _step_cross_settle() -> void:
	_car.call("set_controls", 0.0, 0.0, 0.0, 1.0)
	if _phase_time < 0.35:
		return
	var turn_route := PackedVector3Array(
		[
			Vector3(1.75, 0.0, 2.0),
			Vector3(1.75, 0.0, -14.0),
			Vector3(1.40, 0.0, -21.5),
			Vector3(-0.6, 0.0, -26.8),
			Vector3(-5.5, 0.0, -29.6),
			Vector3(-14.0, 0.0, -30.0),
			Vector3(-24.0, -0.15, -30.0),
			Vector3(-34.0, -0.30, -30.0),
		]
	)
	if not bool(_car.call("follow_route", turn_route, false)):
		_fail("DcCar refused cross-street turn route")
		return
	var length := float(_car.call("route_length"))
	_car.call("limit_route_speed", 0.0, length, 44.0)
	_car.call("limit_route_speed", 16.0, 36.0, 26.0)
	_phase = 3
	_phase_time = 0.0


func _step_cross_turn() -> void:
	if float(_car.call("brake_light")) > 0.5:
		_saw_brake_light = true
	var pos := _car.global_position
	if bool(_car.call("route_arrived")) or pos.x <= -31.5:
		var contacts := int(_car.call("wheels_in_contact"))
		var drop := _start_y - pos.y
		if contacts < 3:
			_fail("lost ground contact on sloped cross-street (%d wheels)" % contacts)
			return
		# V02 has no sidewalks and a flat cross-street; later scenes slope down.
		var sloped: bool = _host.get("lab").get_node_or_null("Sidewalks") != null
		if sloped and drop < 0.18:
			_fail("car did not follow cross-street 1.5%% downgrade (drop=%.3f m)" % drop)
			return
		if not _saw_brake_light:
			_fail("brake light never activated during urban braking")
			return
		var lab: Node = _host.get("lab")
		var weather := lab.get("weather") as Node3D
		if weather != null and weather.position.x > -10.0:
			_fail(
				"rain emitter did not track camera onto cross-street (x=%.1f)" % weather.position.x
			)
			return
		print(
			(
				"OK: Paulista avenue drive (max %.1f km/h, clearance %.2f m, cross-street drop %.2f m)"
				% [_max_kmh, _min_parked_dist, drop]
			)
		)
		_host.get_tree().quit(0)
		return

	if _phase_time > LEG_TIMEOUT_S:
		_fail("cross-street turn timed out at (%.1f, %.1f)" % [pos.x, pos.z])


func _fail(reason: String) -> void:
	push_error("avenue_smoke FAILED: " + reason)
	_host.get_tree().quit(1)
