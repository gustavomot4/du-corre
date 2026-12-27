# Headless camera test on the flat track: the chase camera dives in under
# hard braking and falls back under acceleration, looks back on dc_look_back,
# orbits with the right stick and returns, lets the car run away while the nitrous
# flows, and cycles its views.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/camera.gd
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const TRACK := "res://tracks/test_track.tscn"
const TICK := 1.0 / 120.0
## How much further away and how much wider the view has to be with the nitrous on.
const PULL_M := 0.6
const PULL_DEG := 4.0

var _car: RigidBody3D
var _camera: Camera3D
var _phase := "settle"
var _t := 0.0
var _accel_gap := 0.0
var _brake_gap := INF
var _plain := Vector2.ZERO
var _pulled := Vector2.ZERO
var _report: Array[String] = []


func _initialize() -> void:
	if not ClassDB.class_exists("DcCar"):
		_finish("class DcCar is not registered; was the extension built and imported?")
		return
	var track := (load(TRACK) as PackedScene).instantiate()
	_car = track.get_node("Car") as RigidBody3D
	_car.set("player_controlled", false)
	_camera = track.get_node("ChaseCamera") as Camera3D
	root.add_child(track)
	if not _car.has_method("jolt"):
		_car = null
		_finish("DcCar has no jolt(); rebuild the extension (cargo build -p dc-bridge)")


func _physics_process(_delta: float) -> bool:
	if _car == null:
		return false
	_t += TICK
	if not _camera.global_position.is_finite():
		_finish("camera position is not finite in phase " + _phase)
		return true
	match _phase:
		"settle":
			_car.call("set_controls", 0.0, 0.0, 0.0, 1.0)
			if _t > 2.0:
				# Only on a car that is already on the road.
				var garage: RefCounted = PlayerGarage.new("").get("garage")
				garage.call("install", "nitro", "nitro/street")
				_car.call("wear", garage)
				_next("accelerate")
		"accelerate":
			_car.call("set_controls", 1.0, 0.0, 0.0, 0.0)
			if _behind() < 0.5:
				_fail("camera is not behind the car while accelerating")
			if _t > 3.5:
				_accel_gap = maxf(_accel_gap, _gap())
			if _t > 4.0:
				_next("brake")
		"brake":
			_car.call("set_controls", 0.0, 1.0, 0.0, 0.0)
			_brake_gap = minf(_brake_gap, _gap())
			if float(_car.call("speed_kmh")) < 15.0:
				_report.append(
					(
						"  distância: %.2f m acelerando, %.2f m freando forte"
						% [_accel_gap, _brake_gap]
					)
				)
				if _brake_gap > _accel_gap - 1.0:
					_fail("the camera should dive in under braking")
				_next("cruise")
		"cruise":
			_car.call("set_controls", 0.25, 0.0, 0.0, 0.0)
			if _t > 1.0:
				Input.action_press("dc_look_back")
				_next("look_back")
		"look_back":
			if _t > 0.3:
				if _behind() > -0.5:
					_fail("dc_look_back should put the camera in front of the car")
				Input.action_release("dc_look_back")
				Input.action_press("dc_look_right", 1.0)
				_next("orbit")
		"orbit":
			if _t > 1.0:
				var angle := _angle_from_behind()
				_report.append("  analógico direito: câmera a %.0f graus de trás do carro" % angle)
				if angle < 80.0:
					_fail("the right stick should swing the camera round the car")
				Input.action_release("dc_look_right")
				_next("return")
		"return":
			if _t > 1.5:
				if _angle_from_behind() > 20.0:
					_fail("the camera should swing back behind the car")
				_next("plain")
		"plain", "nitro", "still":
			_check_pull()
		"views":
			_check_views()
	return _phase == "done"


# The same second of full throttle three times: plain, with the nitrous, and with it
# but for a player who wants the camera to stay calm.
func _check_pull() -> void:
	if _t <= TICK:
		_camera.set("nitro_pull", 0.0 if _phase == "still" else 1.0)
	_car.call("set_controls", 1.0, 0.0, 0.0, 0.0)
	_car.call("squeeze", _phase != "plain" and _t > 1.0)
	if _t < 1.8:
		return
	var seen := Vector2(_gap(), _camera.fov)
	match _phase:
		"plain":
			_plain = seen
			_next("nitro")
		"nitro":
			_pulled = seen
			_report.append(
				(
					"  nitro: câmera %.2f m mais longe e %.1f graus mais aberta"
					% [_pulled.x - _plain.x, _pulled.y - _plain.y]
				)
			)
			if _pulled.x < _plain.x + PULL_M or _pulled.y < _plain.y + PULL_DEG:
				_fail("the car should run away from the camera on nitrous")
			_next("still")
		"still":
			_car.call("squeeze", false)
			if seen.x > _pulled.x - PULL_M * 0.5 or seen.y > _pulled.y - PULL_DEG * 0.5:
				_fail("without nitro_pull the nitrous should leave the camera alone")
			_next("views")


func _check_views() -> bool:
	var count: int = _camera.call("view_count")
	# The driver's seat, when there is one, comes after the hood: tests/cabin.gd.
	_camera.call("set_view", 3)
	var hood_current := _car.get_node("HoodCamera") as Camera3D
	if not (_camera.call("is_hood_view") and hood_current.current):
		_fail("the hood should come after the three chase views")
	_camera.call("set_view", count)
	if int(_camera.call("current_view")) != 0 or not _camera.current:
		_fail("dc_camera should wrap back to the first chase view")
	_report.append("  %d vistas: três distâncias e as que andam no carro" % count)
	for line in _report:
		print(line)
	_finish("")
	_phase = "done"
	return true


## How far the camera sits behind the car along its length, m (negative in
## front).
func _behind() -> float:
	var forward := -_car.global_transform.basis.z
	return -(_camera.global_position - _car.global_position).dot(forward)


func _gap() -> float:
	var d := _camera.global_position - _car.global_position
	return Vector2(d.x, d.z).length()


func _angle_from_behind() -> float:
	var back := _car.global_transform.basis.z
	var d := _camera.global_position - _car.global_position
	return rad_to_deg(absf(Vector2(back.x, back.z).angle_to(Vector2(d.x, d.z))))


func _next(phase: String) -> void:
	if _phase == "done":
		return
	_phase = phase
	_t = 0.0


func _fail(message: String) -> bool:
	_finish(message)
	_phase = "done"
	return true


func _finish(failure: String) -> void:
	if failure.is_empty():
		print(
			"OK: the chase camera dives, looks back, orbits, feels the nitro and cycles its views"
		)
		quit(0)
	else:
		for line in _report:
			print(line)
		printerr("FAIL: " + failure)
		quit(1)
