# Headless traffic test: opens a map and watches the streets fill, the cars
# move on the ground and one of them be knocked away when the player hits it.
# People have to be on the sidewalks, or on a crossing, and never under a car.
# Who yields to whom is tested in the dc-traffic crate.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/traffic.gd -- map=<folder>
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Models := preload("res://cars/models.gd")
const TrafficCars := preload("res://world/traffic_cars.gd")
const CITY := "res://world/paulista.tscn"
const TICK := 1.0 / 120.0
const OPEN_S := 60.0
const FLOW_S := 12.0
const RAM_MPS := 13.0
const RUN_UP_M := 6.0
const AIM_S := 0.2
const BUS := 5
## Triangles, as in STEPS of art/cars/coachwork/street.cjs, with the roof of a patrol.
const MOST_NEAR := 9100
const MOST_FAR := 800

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
var _most_people := 0
var _strays := 0
var _crossed := 0
var _loose := 0
var _dent := 0.0
var _target: Dictionary = {}
var _failures: Array[String] = []


func _initialize() -> void:
	PlayerGarage.file = ""
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_traffic = _city.get_node("Traffic")
	_car = _city.get_node("Car")
	_car.set("player_controlled", false)
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			_world.set("folder", argument.substr(4))
	root.add_child(_city)
	_check_meshes()


# The cars of the game come light enough to fill a street, and lighter from afar.
func _check_meshes() -> void:
	var kinds: Array = _traffic.call("kinds")
	var cars := TrafficCars.new()
	var near: Array = cars.all(kinds, true)
	var far: Array = cars.all(kinds, false, true)
	for i in kinds.size():
		var model: String = kinds[i]["model"]
		var made := Array(Models.paths(model, "street")).any(
			func(path: String) -> bool: return FileAccess.file_exists(path)
		)
		if model.is_empty() or not made:
			continue
		var counts: Array = [near[i], far[i]].map(
			func(mesh: Mesh) -> int: return mesh.surface_get_array_index_len(0) / 3
		)
		if counts[0] > MOST_NEAR or counts[1] > MOST_FAR or counts[1] == 0:
			_failures.append("%s has %s triangles, near and far" % [model, counts])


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
		"aim":
			_aim()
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
	_watch_people()
	_watch_boxes()
	if _time > FLOW_S:
		if _most_people < 5:
			_failures.append("the sidewalks are empty")
		if _strays > 0:
			_failures.append("%d times someone strolled off the pavement" % _strays)
		if _seen == 0 or _moving / _seen < 1.0:
			_failures.append("the traffic does not move")
		if _worst_lift > 0.35:
			_failures.append("a car stood %.2f m off the road" % _worst_lift)
		_go("aim")


# What the motion blur hears: five vectors for each moving car, the box around it first.
func _watch_boxes() -> void:
	var eye := _car.global_position
	var rows: PackedVector3Array = _traffic.call("moving_boxes", eye, 60.0, 6)
	if rows.size() % 5 != 0 or rows.size() > 30:
		_failures.append("moving_boxes gave %d vectors" % rows.size())
		return
	for i in range(0, rows.size(), 5):
		var ahead := -rows[i + 3].normalized()
		var pace := rows[i + 4]
		if rows[i].distance_to(eye) > 70.0 or rows[i + 3].length() < 1.0:
			_failures.append("moving_boxes gave a box that is not a car near the player")
		elif pace.length() > 1.5 and absf(pace.normalized().dot(ahead)) < 0.9:
			_failures.append("moving_boxes gave a car that slides sideways")


func _watch_people() -> void:
	var people: Array = _traffic.call("people")
	_most_people = maxi(_most_people, people.size())
	for one: Dictionary in people:
		var at: Vector3 = one["position"]
		if one["crossing"]:
			_crossed += 1
		elif at.distance_to(_car.global_position) < 80.0 and absf(_height_above_road(at)) > 0.3:
			_strays += 1


func _height_above_road(at: Vector3) -> float:
	var ray := PhysicsRayQueryParameters3D.create(at + Vector3.UP * 2.0, at + Vector3.DOWN * 3.0, 1)
	ray.exclude = [_car.get_rid()]
	var hit := _car.get_world_3d().direct_space_state.intersect_ray(ray)
	return at.y - (hit["position"] as Vector3).y if hit.has("position") else 0.0


# Picks whoever is nearest, sees where it goes and comes at its side.
func _aim() -> void:
	if _target.is_empty():
		for car: Dictionary in _cars(20):
			if int(car["kind"]) != BUS and not bool(car["loose"]):
				_target = car
				_time = 0.0
				return
		if _time > 60.0:
			_finish("nobody comes near the player")
		return
	if _time < AIM_S:
		return
	var before: Vector3 = _target["position"]
	var at := before
	for car: Dictionary in _cars(200):
		if car["id"] == _target["id"]:
			at = car["position"]
	var pace := (at - before) / _time
	var side := (_car.global_position - at).slide(Vector3.UP).normalized()
	if pace.length() > 0.5:
		side = pace.normalized().cross(Vector3.UP)
	var meeting := at + pace * RUN_UP_M / RAM_MPS
	var facing := Basis.looking_at(-side, Vector3.UP)
	_car.global_transform = Transform3D(facing, meeting + side * RUN_UP_M + Vector3.UP * 0.4)
	_car.linear_velocity = -side * RAM_MPS
	_car.angular_velocity = Vector3.ZERO
	_go("ram")


func _watch_ram() -> void:
	for car: Dictionary in _cars(20):
		if car["loose"] and float(car["speed"]) > 1.5:
			_loose += 1
		_dent = maxf(_dent, car["damage"])
	if _loose > 10 and _dent > 0.0:
		_finish()
	elif _loose > 10 and _time > 4.0:
		_finish("the car that was hit has no dent")
	elif _time > 4.0:
		_finish("the car that was hit did not budge")


func _finish(problem := "") -> void:
	_phase = "done"
	if not problem.is_empty():
		_failures.append(problem)
	print(
		(
			"  %d cars, %.1f km/h on average, %.2f m off the road at most; %d people, %s"
			% [
				_traffic.call("count"),
				3.6 * _moving / maxi(_seen, 1),
				_worst_lift,
				_most_people,
				"some crossing" if _crossed > 0 else "none crossing"
			]
		)
	)
	for failure in _failures:
		push_error("traffic: " + failure)
	if _failures.is_empty():
		print("OK: cars and people fill the streets, and a car can be hit")
	quit(0 if _failures.is_empty() else 1)
