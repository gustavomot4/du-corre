# Headless test of what stands on the sidewalks: every light thing flies when a
# car hits it, keeps what is written on it, makes its noise and leaves the car
# going; a post stops a slow car, and a steel one gives way to a fast one.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/sidewalk.gd
# with -- map=<folder>. The folder comes from tools/osm-import or from the toy_map example.
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const SETTINGS := "user://sidewalk_test_settings.cfg"
const StreetNames := preload("res://world/street_names.gd")
const CITY := "res://world/paulista.tscn"
## In the order of dc_world::PropKind.
const NAMES := {
	# First, while the car is still on the avenue, the only street that has it.
	22: "railing",
	6: "bin",
	7: "rubbish",
	8: "sign",
	9: "telephone",
	10: "cone",
	18: "name post",
}
## The ones with something in their labels: words or, on a railing, its slope.
const WRITTEN := [8, 18, 22]
## Light, but it holds a slow car like a post.
const RAILING := 22
const POSTS_LAYER := 2
const RUN_UP_M := 7.0
const SPEED_MPS := 12.0
## Below what breaks a steel post, dc_world::BREAKS_MPS.
const SLOW_MPS := 5.5
const MOST_POSTS := 10
## From the middle of the car to the post its nose is against, at most, m.
const REACH_M := 2.6
## Some stand behind a tree or a post, out of reach of a straight run.
const MOST_TRIES := 14

var _city: Node3D
var _car: RigidBody3D
var _world: Node3D
var _knocks := 0
var _failures: Array[String] = []


func _initialize() -> void:
	PlayerGarage.file = ""
	# A player can turn damage off, but the post test measures the dent.
	GameSettings.use(GameSettings.new(SETTINGS))
	GameSettings.shared().choose(GameSettings.DAMAGE, "full")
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
	_check_names()
	for kind: int in NAMES:
		await _hit_one(kind)
	await _check_posts()
	_finish()


# Every name has its place in the drawing of the plates, whatever font is there.
func _check_names() -> void:
	var texts: PackedStringArray = _world.call("sign_texts")
	_expect(not texts.is_empty(), "the corners have no names")
	var atlas: SubViewport = StreetNames.new(texts)
	_expect(atlas.size.y <= 16384, "%d names do not fit in a texture" % texts.size())
	for text in texts:
		var lines: PackedStringArray = atlas.call("lines_of", text)
		_expect(" ".join(lines) == text, "%s is written %s" % [text, lines])
		var points: int = atlas.call("fit", lines, 40)
		_expect(points >= 20, "%s is written too small: %d" % [text, points])
	atlas.free()


func _hit_one(kind: int) -> void:
	var noise: AudioStream = ClassDB.instantiate("DcKnockSound").call("stream", kind)
	_expect(noise != null, "the %s makes no noise" % NAMES[kind])
	var tried := 0
	for thing: Vector4 in _things():
		if int(thing.x) != kind or tried == MOST_TRIES:
			continue
		tried += 1
		var at := Vector3(thing.y, thing.z, thing.w)
		# Something else may stand in between, or a wall: then take the next one.
		if not await _charge(at):
			continue
		var debris := _city.get_node("Debris")
		var body := debris.get("_bodies")[-1] as RigidBody3D
		# The run ends as the car gets there: give the thing time to fly.
		await _steps(30)
		var flew := Vector2(body.global_position.x - at.x, body.global_position.z - at.z).length()
		_expect(flew > 1.5, "the %s only moved %.1f m" % [NAMES[kind], flew])
		_expect(body.global_position.y > at.y - 3.0, "the %s fell off the map" % NAMES[kind])
		var look := body.get_node("Look") as MeshInstance3D
		var written: Vector4 = look.get_instance_shader_parameter("own_labels")
		_expect(
			(written != Vector4.ONE) == (kind in WRITTEN), "the %s says %s" % [NAMES[kind], written]
		)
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


# Steel posts hold a slow car and give way to a fast one; concrete and trees
# hold both.
func _check_posts() -> void:
	var broken := 0
	_world.connect(
		"knocked",
		func(kind: int, _m: Mesh, _a: Transform3D, _s: Vector3, _b: Node, _l: Vector4) -> void:
			# A cone or a bin that stood before the post says nothing about it.
			if kind == RAILING or not kind in NAMES:
				_knocks += 1
	)
	for post: Array in _find_posts():
		if broken > 1:
			break
		var past := await _ram(post, SLOW_MPS)
		_expect(past < -1.0 and _knocks == 0, "at walking pace the car went %.1f m past" % past)
		past = await _ram(post, SPEED_MPS)
		# What gives way takes less out of the car than what stops it.
		var least := 0.05
		if _knocks > 0:
			broken += 1
			_expect(past > -1.0, "the post fell and still stopped the car at %.1f m" % past)
			least = 0.01
		else:
			if _slid(post):
				continue
			_expect(past < -1.0, "the car went %.1f m through a post" % past)
		if past < -REACH_M:
			# Something else stands before it.
			continue
		var harm: Dictionary = _car.call("damage_report")
		_expect(harm["bodywork"] > least, "the post left no mark: %s" % harm)
	_expect(broken > 0, "no post gave way")


# Straight at it from the road: how far past it the car ends up, m.
func _ram(post: Array, speed: float) -> float:
	var at: Vector3 = post[0]
	var side: Vector3 = post[1]
	_car.global_transform = Transform3D(Basis.looking_at(side), at - side * 4.5 - Vector3.UP * 1.0)
	_car.call("repair")
	_car.call("reset_car")
	await _steps(50)
	_knocks = 0
	_car.linear_velocity = side * speed
	await _steps(90)
	return (_car.global_position - at).dot(side)


# True if the car glanced off and went by beside the post.
func _slid(post: Array) -> bool:
	var away: Vector3 = _car.global_position - post[0]
	return absf(away.dot((post[1] as Vector3).cross(Vector3.UP))) > 1.0


# Some posts beside the roads around, as [place, way to it from the road].
func _find_posts() -> Array:
	var space := _car.get_world_3d().direct_space_state
	var start: Transform3D = _world.call("nearest_road", _car.global_position)
	var posts := []
	for step in 1600:
		var side := start.basis.x * (1.0 if step % 2 == 0 else -1.0)
		var along := start.origin - start.basis.z * (step * 0.05 - 40.0) + Vector3.UP * 1.2
		var query := PhysicsRayQueryParameters3D.create(
			along, along + side * 12.0, POSTS_LAYER, [_car.get_rid()]
		)
		var found := space.intersect_ray(query)
		if found.is_empty() or not found["collider"] is StaticBody3D:
			continue
		var place: Vector3 = found["position"]
		if posts.all(func(post: Array) -> bool: return place.distance_to(post[0]) > 3.0):
			posts.append([place, side])
		if posts.size() == MOST_POSTS:
			break
	_expect(not posts.is_empty(), "no post beside the road")
	return posts


func _things() -> PackedVector4Array:
	return _world.call("things")


func _steps(count: int) -> void:
	for _i in count:
		await physics_frame


func _expect(condition: bool, message: String) -> void:
	if not condition:
		_failures.append(message)


func _finish() -> void:
	if FileAccess.file_exists(SETTINGS):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(SETTINGS))
	if _failures.is_empty():
		print("OK: light things fly, steel posts fall only to a fast car")
	for failure in _failures:
		push_error("sidewalk: " + failure)
	quit(0 if _failures.is_empty() else 1)
