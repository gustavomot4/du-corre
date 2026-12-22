# Headless traffic test: opens a map and watches the streets fill, the cars
# move on the ground and one that waits be knocked away when the player hits it.
# Who yields to whom is tested in the dc-traffic crate.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/traffic.gd -- map=<folder>
extends SceneTree

const CITY := "res://world/paulista.tscn"
const TICK := 1.0 / 120.0
const OPEN_S := 60.0
const FLOW_S := 12.0
const RAM_MPS := 13.0

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _traffic: Node3D
var _phase := "open"
var _time := 0.0
var _frames := 0
var _moving := 0.0
var _seen := 0
var _worst_lift := 0.0
var _loose := 0
var _failures: Array[String] = []


func _initialize() -> void:
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_traffic = _city.get_node("Traffic")
	_car = _city.get_node("Car")
	_car.set("player_controlled", false)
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
				_go("flow")
			elif _time > OPEN_S:
				_finish("no car showed up")
		"flow":
			_watch_flow()
		"wait":
			_ram()
		"ram":
			_watch_ram()
	return false


func _go(phase: String) -> void:
	_phase = phase
	_time = 0.0


func _cars(count: int) -> Array:
	return _traffic.call("nearest", _car.global_position, count)


func _watch_flow() -> void:
	_frames += 1
	if _frames % 30 != 0:
		return
	for car: Dictionary in _cars(200):
		_seen += 1
		_moving += car["speed"]
		var at: Vector3 = car["position"]
		if at.distance_to(_car.global_position) < 80.0:
			_worst_lift = maxf(_worst_lift, absf(_height_above_road(at)))
	if _time > FLOW_S:
		if _seen == 0 or _moving / _seen < 1.0:
			_failures.append("the traffic does not move")
		if _worst_lift > 0.35:
			_failures.append("a car stood %.2f m off the road" % _worst_lift)
		_go("wait")


func _height_above_road(at: Vector3) -> float:
	var ray := PhysicsRayQueryParameters3D.create(at + Vector3.UP * 2.0, at + Vector3.DOWN * 3.0, 1)
	ray.exclude = [_car.get_rid()]
	var hit := _car.get_world_3d().direct_space_state.intersect_ray(ray)
	return at.y - (hit["position"] as Vector3).y if hit.has("position") else 0.0


# Into the side of whoever is nearest, from a few metres away.
func _ram() -> void:
	var target: Dictionary = {}
	for car: Dictionary in _cars(20):
		if float(car["speed"]) < 0.5 and int(car["kind"]) != 5:
			target = car
			break
	if target.is_empty():
		if _time > 60.0:
			_finish("nobody waits near the player")
		return
	var at: Vector3 = target["position"]
	var side := (_car.global_position - at).slide(Vector3.UP).normalized()
	var start := at + side * 7.0
	var facing := Basis.looking_at(-side, Vector3.UP)
	_car.global_transform = Transform3D(facing, start + Vector3.UP * 0.4)
	_car.linear_velocity = -side * RAM_MPS
	_car.angular_velocity = Vector3.ZERO
	_go("ram")


func _watch_ram() -> void:
	for car: Dictionary in _cars(20):
		if car["loose"] and float(car["speed"]) > 1.5:
			_loose += 1
	if _loose > 10:
		_finish()
	elif _time > 4.0:
		_finish("the car that was hit did not budge")


func _finish(problem := "") -> void:
	_phase = "done"
	if not problem.is_empty():
		_failures.append(problem)
	print(
		(
			"  %d cars, %.1f km/h on average, %.2f m off the road at most"
			% [_traffic.call("count"), 3.6 * _moving / maxi(_seen, 1), _worst_lift]
		)
	)
	for failure in _failures:
		push_error("traffic: " + failure)
	if _failures.is_empty():
		print("OK: traffic fills the streets, waits and can be hit")
	quit(0 if _failures.is_empty() else 1)
