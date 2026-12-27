# Headless camera test on the flat track: the chase camera dives in under
# hard braking and falls back under acceleration, looks back on dc_look_back,
# orbits with the right stick and returns, lets the car run away while the nitrous
# flows, and cycles its views.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/camera.gd
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const MotionBlur := preload("res://shared/graphics/motion_blur.gd")
const TRACK := "res://tracks/test_track.tscn"
const TICK := 1.0 / 120.0
## How much further away the camera is with the nitrous on, at least and at most, m, how
## much wider the view gets, degrees, and how fast it may move because of it, m/s: the
## first version went 1.3 m away at 3.6 m/s, and felt far and rough.
const PULL_M := Vector2(0.15, 0.7)
const PULL_DEG := Vector2(1.5, 6.0)
const PULL_MPS := 1.2
const PULL_FROM_MPS := 22.0

var _car: RigidBody3D
var _camera: Camera3D
var _phase := "settle"
var _t := 0.0
var _accel_gap := 0.0
var _brake_gap := INF
## Distance and field of view in each step of the three runs of _check_pull.
var _seen := {"plain": [], "nitro": [], "still": []}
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


# The same seconds of full throttle three times, from the same speed: plain, with the
# nitrous, held and let go, and with it but for a player who wants the camera calm.
func _check_pull() -> void:
	if _t <= TICK:
		_camera.set("nitro_pull", 0.0 if _phase == "still" else 1.0)
		_car.linear_velocity = -_car.global_basis.z * PULL_FROM_MPS
	_car.call("set_controls", 1.0, 0.0, 0.0, 0.0)
	_car.call("squeeze", _phase != "plain" and _t > 2.0 and _t < 4.0)
	if _t > 2.0:
		_seen[_phase].append(Vector2(_gap(), _camera.fov))
	if _t < 5.5:
		return
	match _phase:
		"plain":
			_next("nitro")
		"nitro":
			_check_pulled()
			_next("still")
		"still":
			if _most("still").x > _most("nitro").x * 0.6:
				_fail("without nitro_pull the nitrous should leave the camera alone")
			_next("views")


func _check_pulled() -> void:
	var most := _most("nitro")
	_report.append(
		(
			"  nitro: câmera %.2f m mais longe, %.1f graus mais aberta, a %.2f m/s"
			% [most.x, most.y, most.z]
		)
	)
	if most.x < PULL_M.x or most.y < PULL_DEG.x:
		_fail("the car should run away from the camera on nitrous")
	elif most.x > PULL_M.y or most.y > PULL_DEG.y:
		_fail("the nitrous takes the camera too far from the car")
	elif most.z > PULL_MPS:
		_fail("the nitrous jerks the camera")


# How much further, wider and faster than the plain camera this one got, at most.
func _most(phase: String) -> Vector3:
	var most := Vector3.ZERO
	var before := 0.0
	for i in mini(_seen["plain"].size(), _seen[phase].size()):
		var more: Vector2 = _seen[phase][i] - _seen["plain"][i]
		var pace := absf(more.x - before) / TICK if i > 0 else 0.0
		most = most.max(Vector3(more.x, more.y, pace))
		before = more.x
	return most


func _check_views() -> bool:
	var count: int = _camera.call("view_count")
	# The driver's seat, when there is one, comes after the hood: tests/cabin.gd.
	_camera.call("set_view", 3)
	var hood_current := _car.get_node("HoodCamera") as Camera3D
	if not (_camera.call("is_hood_view") and hood_current.current):
		_fail("the hood should come after the three chase views")
	for lens: Camera3D in [_camera, hood_current]:
		var effects := lens.compositor.compositor_effects if lens.compositor != null else []
		if effects.size() != 1 or not effects[0] is MotionBlur:
			_fail("%s has no motion blur" % lens.name)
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
