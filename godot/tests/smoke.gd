# Headless smoke test for the Rust bridge.
# Run: godot --headless --path godot --script res://tests/smoke.gd
# assert() is stripped from release builds, so every check reports and exits explicitly.
extends SceneTree

const CLASS_NAME := "DcTestCube"


func _initialize() -> void:
	var reason := _run()
	if reason.is_empty():
		print("OK: %s loaded, drives forward on -Z, turns left, rejects bad dt" % CLASS_NAME)
		quit(0)
	else:
		print("FAIL: %s" % reason)
		quit(1)


func _run() -> String:
	if not ClassDB.class_exists(CLASS_NAME):
		return "class %s is not registered; was the extension built and imported?" % CLASS_NAME
	var cube := ClassDB.instantiate(CLASS_NAME) as Node3D
	if cube == null:
		return "could not instantiate %s as Node3D" % CLASS_NAME
	root.add_child(cube)

	var failures: Array[String] = []
	_expect(failures, cube.call("drive", 0.5, 1.0, 0.0), "drive forward was rejected")
	_expect(failures, cube.position.z < 0.0, "throttle should decrease z: %s" % cube.position)
	_expect(failures, is_zero_approx(cube.position.x), "x should stay 0: %s" % cube.position)

	_expect(failures, cube.call("drive", 0.5, 0.0, 1.0), "drive steer was rejected")
	var heading: float = cube.call("heading")
	_expect(failures, heading > 0.0, "positive steer should turn left: %f" % heading)
	_expect(failures, is_equal_approx(cube.rotation.y, heading), "rotation.y != heading")

	# The bridge logs this rejection with godot_error!, so one ERROR line is expected here.
	_expect(failures, not cube.call("drive", -1.0, 0.0, 0.0), "negative dt should be rejected")

	cube.queue_free()
	return "; ".join(PackedStringArray(failures))


func _expect(failures: Array[String], passed: bool, message: String) -> void:
	if not passed:
		failures.append(message)
