# Headless drive test: the hatch on the test track, driven by script through
# Godot's real physics (Jolt, 120 Hz) and the Rust model.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/drive.gd
# --fixed-fps makes each frame one physics step and runs faster than real time.
extends SceneTree

const TRACK := "res://tracks/test_track.tscn"
const TICK := 1.0 / 120.0

var _car: RigidBody3D
var _phase := "settle"
var _phase_time := 0.0
var _phase_ticks := 0
var _failures: Array[String] = []
var _report: Array[String] = []
var _start_position := Vector3.ZERO
var _start_heading := 0.0
var _last_heading := 0.0
var _turned_rad := 0.0
var _min_up := 1.0
var _slide_min := INF
var _slide_max := 0.0


func _initialize() -> void:
	if not ClassDB.class_exists("DcCar"):
		_finish("class DcCar is not registered; was the extension built and imported?")
		return
	var track := (load(TRACK) as PackedScene).instantiate()
	_car = track.get_node("Car") as RigidBody3D
	_car.set("player_controlled", false)
	root.add_child(track)


func _physics_process(_delta: float) -> bool:
	if _car == null:
		return false
	_phase_time += TICK
	_phase_ticks += 1
	_min_up = minf(_min_up, _car.global_transform.basis.y.dot(Vector3.UP))
	if not _car.global_position.is_finite():
		_finish("car position is not finite in phase %s" % _phase)
		return true
	match _phase:
		"settle":
			_settle()
		"accelerate":
			_accelerate()
		"brake":
			_brake()
		"corner_entry":
			_corner_entry()
		"corner":
			_corner()
		"slide_entry":
			_slide_entry()
		"slide":
			_slide()
	return false


func _settle() -> void:
	_car.call("set_controls", 0.0, 0.0, 0.0, 0.0)
	if _phase_time < 3.0:
		return
	var speed := absf(float(_car.call("speed_kmh")))
	var contacts := int(_car.call("wheels_in_contact"))
	_expect(bool(_car.call("is_ready_to_drive")), "vehicle data did not load")
	_expect(contacts == 4, "parked car should have 4 wheels down, has %d" % contacts)
	_expect(speed < 0.2, "parked car should be still, moves at %.2f km/h" % speed)
	var height := _car.global_position.y
	_expect(height > -0.05 and height < 0.1, "parked body origin at y=%.3f" % height)
	_report.append("parado: %.2f km/h, origem a %.3f m" % [speed, height])
	_next("accelerate")


func _accelerate() -> void:
	_car.call("set_controls", 1.0, 0.0, 0.0, 0.0)
	_trace()
	if float(_car.call("speed_kmh")) >= 100.0:
		_report.append("0-100 km/h: %.2f s, marcha %s" % [_phase_time, _car.call("gear_label")])
		_expect(_phase_time > 8.0 and _phase_time < 15.0, "0-100 in %.2f s" % _phase_time)
		_start_position = _car.global_position
		_start_heading = _heading()
		_next("brake")
	elif _phase_time > 25.0:
		_finish("never reached 100 km/h, top %.1f" % float(_car.call("speed_kmh")))


func _brake() -> void:
	_car.call("set_controls", 0.0, 1.0, 0.0, 0.0)
	if absf(float(_car.call("speed_kmh"))) < 0.5:
		var travelled := (_car.global_position - _start_position).length()
		var turned := rad_to_deg(absf(angle_difference(_start_heading, _heading())))
		_report.append("100-0 km/h: %.1f m, desvio de %.1f graus" % [travelled, turned])
		_expect(travelled > 30.0 and travelled < 55.0, "100-0 in %.1f m" % travelled)
		_expect(turned < 3.0, "braking straight turned the car %.1f degrees" % turned)
		_next("corner_entry")
	elif _phase_time > 10.0:
		_finish("did not stop within 10 s")


func _corner_entry() -> void:
	# Release the brake first: holding it at a standstill engages reverse.
	var throttle := 0.6 if float(_car.call("speed_kmh")) < 50.0 else 0.25
	_car.call("set_controls", throttle, 0.0, 0.0, 0.0)
	if float(_car.call("speed_kmh")) >= 50.0:
		_start_heading = _heading()
		_last_heading = _start_heading
		_turned_rad = 0.0
		_next("corner")
	elif _phase_time > 15.0:
		_finish("never reached 50 km/h for the corner")


func _corner() -> void:
	_car.call("set_controls", 0.25, 0.0, 0.5, 0.0)
	var now_heading := _heading()
	_turned_rad += angle_difference(_last_heading, now_heading)
	_last_heading = now_heading
	if _phase_time >= 4.0:
		var turned := rad_to_deg(_turned_rad)
		var speed := float(_car.call("speed_kmh"))
		_report.append("curva à esquerda por 4 s: %.0f graus a %.0f km/h" % [turned, speed])
		_expect(turned > 45.0, "positive steer should turn left, turned %.1f degrees" % turned)
		_expect(turned < 400.0, "car spun: turned %.1f degrees" % turned)
		_next("slide_entry")


func _slide_entry() -> void:
	_car.call("set_controls", 1.0, 0.0, 0.0, 0.0)
	if float(_car.call("speed_kmh")) >= 60.0:
		_next("slide")
	elif _phase_time > 15.0:
		_finish("never reached 60 km/h for the slide")


# Handbrake tap, then throttle and steering in: the tail must stay out at a
# steady angle, neither gripping back at once nor spinning.
func _slide() -> void:
	var tapping := _phase_time < 0.45
	_car.call("set_controls", 0.0 if tapping else 1.0, 0.0, 1.0, 1.0 if tapping else 0.0)
	var angle := _slide_angle()
	_slide_max = maxf(_slide_max, angle)
	if _phase_time > 0.6 and _phase_time < 1.6:
		_slide_min = minf(_slide_min, angle)
	if _phase_time >= 2.0:
		var span := [_slide_min, _slide_max]
		_report.append("freio de mão a 60 km/h: de %.0f a %.0f graus por 1 s" % span)
		_expect(_slide_min > 15.0, "slide died early, down to %.0f degrees" % _slide_min)
		_expect(_slide_max < 65.0, "slide became a spin, %.0f degrees" % _slide_max)
		_expect(_min_up > 0.9, "car rolled or flipped: lowest up.y %.2f" % _min_up)
		_finish("")


# Set DC_TRACE=1 to print telemetry every half second while tuning.
func _trace() -> void:
	if OS.get_environment("DC_TRACE").is_empty():
		return
	if _phase_ticks % 60 == 0:
		print(
			(
				"  %s t=%.1f v=%.1f gear=%s rpm=%.0f slip=%.2f wheels=%d y=%.3f"
				% [
					_phase,
					_phase_time,
					float(_car.call("speed_kmh")),
					_car.call("gear_label"),
					float(_car.call("rpm")),
					float(_car.call("max_slip")),
					int(_car.call("wheels_in_contact")),
					_car.global_position.y,
				]
			)
		)


func _next(phase: String) -> void:
	_phase = phase
	_phase_time = 0.0
	_phase_ticks = 0


func _heading() -> float:
	var forward := -_car.global_transform.basis.z
	return atan2(-forward.x, -forward.z)


# Degrees between the nose and the path, positive in a left-hand slide.
func _slide_angle() -> float:
	var velocity := _car.linear_velocity
	return rad_to_deg(angle_difference(atan2(-velocity.x, -velocity.z), _heading()))


func _expect(passed: bool, message: String) -> void:
	if not passed:
		_failures.append(message)


func _finish(extra: String) -> void:
	if not extra.is_empty():
		_failures.append(extra)
	for line in _report:
		print("  ", line)
	if _failures.is_empty():
		print(
			"OK: DcCar parks, accelerates, brakes straight, turns left and drifts on the test track"
		)
		quit(0)
	else:
		print("FAIL: %s" % "; ".join(PackedStringArray(_failures)))
		quit(1)
	_car = null
