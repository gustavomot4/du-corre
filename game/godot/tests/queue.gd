# Headless test of the way between the lanes: waits for a queue at the red light
# of the made-up map and sends the player's car, with its real size and tyres, down
# the gap the drivers leave, far above the limit. It must come out on the other side
# as fast as it went in, and without touching anybody.
# How the gap opens on every kind of street is tested in dc-traffic, tests/weave.rs.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/queue.gd -- map=<folder>
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const CITY := "res://world/paulista.tscn"
const TICK := 1.0 / 120.0
const OPEN_S := 60.0
const QUEUE_S := 500.0
const RUN_S := 14.0
const TOP_KMH := 125.0
const LEAST_KMH := 95.0
## The long street of the map runs along z; this side of it drives towards -z.
const STREET_X := 100.0
const LINE_Z := 71.0
## Between its two lanes, each 3.25 m wide, from the middle of the street.
const GAP_M := 3.25
const RUN_UP_M := 210.0
const CLEAR_M := 25.0
const BUS := 5
## Out of everybody's way, beyond the kerb, until the queue is there.
const ASIDE_M := 11.0
const STANDING_MPS := 0.3
const QUEUED := 3

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _traffic: Node3D
var _phase := "open"
var _time := 0.0
var _slowest := INF
## Who stood in the queue it went by.
var _passed := {}


func _initialize() -> void:
	PlayerGarage.file = ""
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_traffic = _city.get_node("Traffic")
	_car = _city.get_node("Car")
	_car.set("player_controlled", false)
	# Those who race use the same way, and two do not fit.
	_city.get_node("StreetRacers").set("enabled", false)
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			_world.set("folder", argument.substr(4))
	root.add_child(_city)


func _physics_process(_delta: float) -> bool:
	_time += TICK
	match _phase:
		"open":
			# The streets are read on another thread, in real time.
			OS.delay_msec(4)
			if int(_traffic.call("count")) > 0:
				_stand_aside()
				_go("wait")
			elif _time > OPEN_S:
				_finish("no car showed up")
		"wait":
			_wait_for_the_queue()
		"run":
			_watch_the_run()
	return false


func _go(phase: String) -> void:
	_phase = phase
	_time = 0.0


func _road(x: float, z: float) -> Vector3:
	var from := Vector3(x, 60.0, z)
	var ray := PhysicsRayQueryParameters3D.create(from, from + Vector3.DOWN * 120.0, 1)
	ray.exclude = [_car.get_rid()]
	var hit := _car.get_world_3d().direct_space_state.intersect_ray(ray)
	return hit["position"] if hit.has("position") else Vector3(x, 0.0, z)


func _stand_aside() -> void:
	var at := Vector3(STREET_X + ASIDE_M, 0.0, LINE_Z + RUN_UP_M)
	_world.call("load_around", at)
	_city.call("place_car", Transform3D(Basis(), _road(at.x, at.z)))


func _wait_for_the_queue() -> void:
	var standing := 0
	for car: Dictionary in _traffic.call("nearest", Vector3(STREET_X, 0.0, LINE_Z), 110):
		var at: Vector3 = car["position"]
		var aside := at.x - STREET_X
		if aside < 0.0 or aside > 2.0 * GAP_M:
			continue
		var back := at.z - LINE_Z
		if car["speed"] < STANDING_MPS and back > 0.0 and back < 60.0:
			standing += 1
		# The car comes out of nowhere, which no mirror shows to who is right there,
		# and keeps to one line. Beside a bus the gap is narrower and further left.
		var bus: bool = int(car["kind"]) == BUS and back > 0.0 and back < RUN_UP_M
		if bus or absf(back - RUN_UP_M) < CLEAR_M:
			return
	if standing >= QUEUED:
		_set_off()
	elif _time > QUEUE_S:
		_finish("no queue at the light")


func _set_off() -> void:
	var way := PackedVector3Array()
	for k in 70:
		way.append(_road(STREET_X + GAP_M, LINE_Z + RUN_UP_M - k * 5.0))
	var ahead := way[1] - way[0]
	_city.call("place_car", Transform3D(Basis.looking_at(ahead), way[0]))
	_car.linear_velocity = ahead.normalized() * TOP_KMH / 3.6
	if not _car.call("follow_route", way, false):
		_finish("the car refuses the way")
	_car.call("limit_route_speed", 0.0, 340.0, TOP_KMH)
	_go("run")


func _watch_the_run() -> void:
	var z := _car.global_position.z
	for car: Dictionary in _traffic.call("nearest", _car.global_position, 6):
		if car["loose"]:
			_finish("ran into somebody %.0f m before the line" % (z - LINE_Z))
			return
		if absf(car["position"].z - z) < 4.0 and car["speed"] < STANDING_MPS:
			_passed[car["id"]] = true
	if z > LINE_Z:
		_slowest = minf(_slowest, _car.call("speed_kmh"))
	else:
		if _slowest < LEAST_KMH:
			_finish("%.0f km/h is slow" % _slowest)
		elif _passed.size() < 2:
			_finish("the queue was gone")
		else:
			_finish()
	if _time > RUN_S:
		_finish("never got to the line, %.0f m short" % (z - LINE_Z))


func _finish(problem := "") -> void:
	if _phase == "done":
		return
	_phase = "done"
	print(
		"  slowest between the lanes: %.0f km/h, past %d in the queue" % [_slowest, _passed.size()]
	)
	if problem.is_empty():
		print("OK: a car goes between the lanes of a queue at speed")
	else:
		push_error("queue: " + problem)
	quit(0 if problem.is_empty() else 1)
