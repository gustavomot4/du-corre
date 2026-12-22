# Headless test of what stands on the sidewalks: every light thing flies when a
# car hits it, makes its noise and leaves the car going, and a post stops it.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/sidewalk.gd
# with -- map=<folder>. The folder comes from tools/osm-import or from the toy_map example.
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const CITY := "res://world/paulista.tscn"
## In the order of dc_world::PropKind.
const NAMES := {6: "bin", 7: "rubbish", 8: "sign", 9: "telephone", 10: "cone"}
const POSTS_LAYER := 2
const RUN_UP_M := 7.0
const SPEED_MPS := 12.0

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _failures: Array[String] = []


func _initialize() -> void:
	PlayerGarage.use(PlayerGarage.new(""))
	_city = (load(CITY) as PackedScene).instantiate()
	_world = _city.get_node("World")
	_car = _city.get_node("Car")
	_car.set("player_controlled", false)
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			_world.set("folder", argument.substr(4))
	_city.get_node("Traffic").set("most", 0)
	_city.get_node("Traffic").set("parked_share", 0.0)
	root.add_child(_city)
	_run()


func _run() -> void:
	await _steps(5)
	if not bool(_world.call("is_open")):
		_failures.append("no map; pass map=<folder>")
		_finish()
		return
	for kind: int in NAMES:
		await _hit_one(kind)
	await _check_post()
	_finish()


func _hit_one(kind: int) -> void:
	var noise: AudioStream = ClassDB.instantiate("DcKnockSound").call("stream", kind)
	_expect(noise != null, "the %s makes no noise" % NAMES[kind])
	var tried := 0
	for thing: Vector4 in _things():
		if int(thing.x) != kind or tried == 6:
			continue
		tried += 1
		var at := Vector3(thing.y, thing.z, thing.w)
		# Something else may stand in between, or a wall: then take the next one.
		if not await _charge(at):
			continue
		var debris := _city.get_node("Debris")
		var body := debris.get("_bodies")[-1] as RigidBody3D
		var flew := Vector2(body.global_position.x - at.x, body.global_position.z - at.z).length()
		_expect(flew > 1.5, "the %s only moved %.1f m" % [NAMES[kind], flew])
		_expect(body.global_position.y > at.y - 3.0, "the %s fell off the map" % NAMES[kind])
		return
	_failures.append("no %s could be hit, of %d tried" % [NAMES[kind], tried])


# Drives along the street into something on the sidewalk. True if it went.
func _charge(at: Vector3) -> bool:
	var road: Transform3D = _world.call("nearest_road", at)
	var way := -road.basis.z
	_car.global_transform = Transform3D(
		Basis.looking_at(way), at - way * RUN_UP_M + Vector3.UP * 0.1
	)
	_world.call("load_around", _car.global_position)
	_car.call("repair")
	_car.call("reset_car")
	_car.call("set_controls", 0.0, 0.0, 0.0, 0.0)
	await _steps(50)
	var standing := _things().size()
	_car.linear_velocity = way * SPEED_MPS
	await _steps(75)
	return _things().size() < standing and _car.linear_velocity.length() > SPEED_MPS * 0.6


# Feels for a post beside the road and drives into it.
func _check_post() -> void:
	var space := _car.get_world_3d().direct_space_state
	var start: Transform3D = _world.call("nearest_road", _car.global_position)
	for step in 400:
		var along := start.origin - start.basis.z * (step * 0.1 - 20.0) + Vector3.UP * 1.2
		var query := PhysicsRayQueryParameters3D.create(
			along, along + start.basis.x * 12.0, POSTS_LAYER, [_car.get_rid()]
		)
		var found := space.intersect_ray(query)
		if found.is_empty() or not found["collider"] is StaticBody3D:
			continue
		var post: Vector3 = found["position"]
		var side := start.basis.x
		# From the road, straight at it.
		_car.global_transform = Transform3D(
			Basis.looking_at(side), post - side * 4.5 - Vector3.UP * 1.0
		)
		_car.call("repair")
		_car.call("reset_car")
		await _steps(50)
		_car.linear_velocity = side * SPEED_MPS
		await _steps(90)
		var past := (_car.global_position - post).dot(side)
		_expect(past < -1.0, "the car went %.1f m through a post" % past)
		var harm: Dictionary = _car.call("damage_report")
		_expect(harm["bodywork"] > 0.05, "the post left no mark: %s" % harm)
		return
	_failures.append("no post beside the road")


func _things() -> PackedVector4Array:
	return _world.call("things")


func _steps(count: int) -> void:
	for _i in count:
		await physics_frame


func _expect(condition: bool, message: String) -> void:
	if not condition:
		_failures.append(message)


func _finish() -> void:
	if _failures.is_empty():
		print("OK: light things fly, posts stay")
	for failure in _failures:
		push_error("sidewalk: " + failure)
	quit(0 if _failures.is_empty() else 1)
