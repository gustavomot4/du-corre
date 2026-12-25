# Headless check of what the tyres leave behind:
#   godot --headless --path godot --fixed-fps 120 --script res://tests/feedback.gd
# Cruising must leave nothing; a handbrake slide must smoke and mark dry
# asphalt, throw spray on a wet road and dust on grass, and sound like it. A
# hard stop is heard even though no wheel locks.
extends SceneTree

const SPEED_KMH := 60.0
# Same metas the tracks use on their colliders.
const DRY := {"dc_grip": 1.0, "dc_roughness": 0.0}
const WET := {"dc_grip": 0.6, "dc_roughness": 0.0}
const GRASS := {"dc_grip": 0.55, "dc_roughness": 0.5}

var _failed := false
var _car: RigidBody3D
var _ground: Node
var _smoke: Node
var _marks: Node
var _sound: Node


func _initialize() -> void:
	var track: Node = (load("res://tracks/test_track.tscn") as PackedScene).instantiate()
	root.add_child(track)
	_car = track.get_node("Car")
	_car.set("player_controlled", false)
	_smoke = track.get_node("Feedback/TyreSmoke")
	_marks = track.get_node("Feedback/TyreMarks")
	_sound = track.get_node("Feedback/Sound")
	await _wait_for_sound()
	await _steps(60)
	_ground = _find_ground(track)
	if _ground == null:
		_fail("no collider with dc_grip in the test track")
		quit(1)
		return

	await _on(DRY)
	var before := int(_marks.call("updates"))
	_car.call("set_controls", 0.3, 0.0, 0.0, 0.0)
	await _steps(120)
	_expect(int(_marks.call("updates")) == before, "cruising left tyre marks")
	_expect(_level("smoke") == 0.0, "cruising smoked")
	_expect(_hear("squeal") < 0.01, "cruising squealed")
	_expect(_hear("engine") > 0.3 and _hear("road") > 0.02, "the car is silent while moving")

	_car.call("honk", true)
	await _steps(12)
	_expect(_hear("horn") > 0.4, "the horn is silent")
	_car.call("honk", false)
	await _steps(12)
	_expect(_hear("horn") < 0.02, "the horn got stuck")

	await _on(DRY)
	var stop := await _stop()
	_expect(stop["squeal"] > 0.05, "a hard stop is silent: %s" % stop)
	_expect(stop["abs"] > 0.1, "the ABS is silent: %s" % stop)
	_expect(stop["brake"] > 0.05, "the pads are silent: %s" % stop)
	_expect(stop["lock"] < 0.02, "the wheels locked under ABS: %s" % stop)

	await _on(DRY)
	var dry := await _slide()
	_expect(_hear("squeal") > 0.15, "no squeal in a dry slide")
	_expect(dry["smoke"] > 0.5, "no smoke in a dry slide: %s" % dry)
	_expect(dry["spray"] == 0.0 and dry["dust"] == 0.0, "dry asphalt splashed: %s" % dry)
	_expect(int(_marks.call("updates")) > before + 40, "the dry slide left no marks")

	await _on(WET)
	var wet := await _slide()
	_expect(_hear("hiss") > 0.1 and _hear("squeal") < 0.01, "a wet slide should only hiss")
	_expect(wet["spray"] > 0.5, "no spray in a wet slide: %s" % wet)
	_expect(wet["smoke"] == 0.0, "a wet road smoked: %s" % wet)

	await _on(GRASS)
	var grass := await _slide()
	_expect(_hear("scrub") > 0.1 and _hear("squeal") < 0.01, "a slide on grass should scrub")
	_expect(grass["dust"] > 0.3, "no dust on grass: %s" % grass)
	_expect(grass["smoke"] == 0.0, "grass smoked: %s" % grass)

	_marks.call("clear")
	if _failed:
		quit(1)
		return
	print("OK: smoke %.2f, spray %.2f, dust %.2f" % [dry["smoke"], wet["spray"], grass["dust"]])
	quit(0)


# Puts the car back on the start line, rolling, on the given surface.
func _on(surface: Dictionary) -> void:
	for key: String in surface:
		_ground.set_meta(key, surface[key])
	_car.global_transform = Transform3D(Basis.IDENTITY, Vector3(0.0, 0.3, 0.0))
	_car.linear_velocity = Vector3.ZERO
	_car.angular_velocity = Vector3.ZERO
	_car.call("reset_car")
	_car.call("set_controls", 0.0, 0.0, 0.0, 0.0)
	await _steps(180)
	_car.linear_velocity = -_car.global_basis.z * SPEED_KMH / 3.6
	await _steps(30)


# Highest level of each effect during a short handbrake turn.
func _slide() -> Dictionary:
	var top := {"smoke": 0.0, "spray": 0.0, "dust": 0.0}
	_car.call("set_controls", 0.0, 0.0, 1.0, 1.0)
	for i in 72:
		await physics_frame
		for kind: String in top:
			top[kind] = maxf(top[kind], _level(kind))
	return top


# Highest level of each voice while braking as hard as it goes, down to a stop.
func _stop() -> Dictionary:
	var top := {"squeal": 0.0, "lock": 0.0, "abs": 0.0, "brake": 0.0}
	_car.call("set_controls", 0.0, 1.0, 0.0, 0.0)
	for i in 240:
		await physics_frame
		if _car.linear_velocity.length() < 0.5:
			break
		for voice: String in top:
			top[voice] = maxf(top[voice], _hear(voice))
	return top


func _level(kind: String) -> float:
	return float(_smoke.call("level", kind))


func _hear(voice: String) -> float:
	return float(_sound.call("level", voice))


# The sounds are computed on another thread, in real time even when the test
# runs faster than that.
func _wait_for_sound() -> void:
	var limit := Time.get_ticks_msec() + 20000
	while not bool(_sound.call("is_sounding")):
		if Time.get_ticks_msec() > limit:
			_fail("the sound synthesis did not finish")
			return
		await process_frame


func _find_ground(node: Node) -> Node:
	if node is StaticBody3D and node.has_meta("dc_grip"):
		return node
	for child in node.get_children():
		var found := _find_ground(child)
		if found != null:
			return found
	return null


func _steps(count: int) -> void:
	for i in count:
		await physics_frame


func _expect(condition: bool, message: String) -> void:
	if not condition:
		_fail(message)


func _fail(message: String) -> void:
	_failed = true
	printerr("FAIL: " + message)
