# The planes of the airport. `flights.json`, next to the map of an area, has the runway,
# the ways between it and the gates, and the planes that just stand there
# (tools/osm-import/src/airport/routes.rs). Seven planes come and go on a timetable that
# never ends: each lands, taxies to its gate, waits, is pushed back, goes to the end of
# the runway and takes off between two landings. Two draws for all that move, two more
# for each kind that stands, and none far from here.
extends Node3D

const AreaFiles := preload("res://world/area_files.gd")
const PlaneShapes := preload("res://world/plane_mesh.gd")
const PlaneNames := preload("res://world/plane_names.gd")
const SideWork := preload("res://shared/side_work.gd")
const Buses := preload("res://shared/sound/buses.gd")
const SHADER := preload("res://world/plane.gdshader")
const FILE := "flights.json"

## From one landing to the next, s, and when between them one takes off.
const EVERY_S := 112.0
const GAP := 0.50
## How far away a plane appears and leaves, m, and the slope it comes down.
const SKY_M := 9000.0
const GLIDE := 0.0524
## Where the wheels touch, m from the threshold.
const TOUCH_M := 300.0
## Speeds in m/s: before landing, on the taxiways, pushed, off the ground.
const APPROACH := 69.0
const TAXI := 9.0
const PUSH := 1.7
const LIFT := 72.0
const PULL := 2.1
const CLIMB := 12.5
const EASY := 0.7
const LEAST_WAIT_S := 70.0
const LINE_UP_S := 7.0
const HOOKED_S := 16.0
## From the wheels a plane turns around to those of the nose, m.
const BASE_M := 12.6
## Farther than the first a plane has no more than its shape; those on the ground are
## drawn up to the second and those in the air up to the third, m.
const NEAR_M := 190.0
const SEEN_M := 3200.0
const IN_THE_AIR_M := 7000.0
const DEAL_S := 0.4
const RATE := 22050
const HEARD := 2
const LOUD_M := 1500.0

## Where the map is, as in DcWorld.
@export var world_path: NodePath

## By kind; they take `night` and `wetness` from the city.
var materials := {}

var _runway := Way.new()
var _threshold := 0.0
var _trips: Array[Trip] = []
var _parked: Array[Dictionary] = []
var _clock := 0.0
var _making: SideWork.Work
var _meshes := {}
## [near, far] for those that move, and by kind for those that stand.
var _moving: Array[MultiMesh] = []
var _standing := {}
var _since_deal := 100.0
var _voices: Array[AudioStreamPlayer3D] = []


## A line on the ground.
class Way:
	var points := PackedVector3Array()
	var along := PackedFloat32Array()

	func read(flat: Array) -> void:
		var so_far := 0.0
		for i in range(0, flat.size(), 3):
			var p := Vector3(flat[i], flat[i + 1], flat[i + 2])
			if i > 0:
				so_far += p.distance_to(points[points.size() - 1])
			points.append(p)
			along.append(so_far)

	func long() -> float:
		return along[along.size() - 1]

	## It goes on straight before its first point and after its last one.
	func spot(s: float) -> Vector3:
		var i := clampi(along.bsearch(s) - 1, 0, points.size() - 2)
		var share := (s - along[i]) / maxf(along[i + 1] - along[i], 0.01)
		return points[i].lerp(points[i + 1], share)


## A plane and its gate: when each part of its trip starts, s after it appears.
class Trip:
	var arrive := Way.new()
	var push := Way.new()
	var leave := Way.new()
	var livery := 0
	var luck := 0.0
	var starts := PackedFloat64Array()
	## Metres along the runway where it leaves it, and where it starts to take off.
	var exit := 0.0
	var line := 0.0


## Where a plane is now.
class Pose:
	var at := Vector3.ZERO
	var basis := Basis.IDENTITY
	## As `INSTANCE_CUSTOM` of plane.gdshader has them.
	var lamps := 0.0
	var wheels := 1.0
	## How hard its engines work, 0 to 1.
	var power := 0.0
	var flies := false


func _ready() -> void:
	for kind: int in [PlaneShapes.JET, PlaneShapes.PROP, PlaneShapes.SMALL]:
		var material := ShaderMaterial.new()
		material.shader = SHADER
		material.set_shader_parameter("kind", kind)
		materials[kind] = material
	_read(String(get_node(world_path).get("folder")))
	if _trips.is_empty():
		set_process(false)
		return
	var sheet := PlaneNames.new()
	sheet.drawn.connect(
		func(map: Texture2D) -> void:
			for kind: int in materials:
				(materials[kind] as ShaderMaterial).set_shader_parameter("names", map)
	)
	add_child(sheet)
	_making = SideWork.begin(_make)


func _read(folder: String) -> void:
	for path in AreaFiles.find(folder, FILE):
		var facts: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if facts is Dictionary:
			open(facts)
			return


## Takes the ways of an airport and works out the timetable.
func open(facts: Dictionary) -> void:
	_runway.read(facts["runway"])
	_threshold = facts["threshold"]
	for one: Dictionary in facts["trips"]:
		var trip := Trip.new()
		trip.arrive.read(one["arrive"])
		trip.push.read(one["push"])
		trip.leave.read(one["leave"])
		trip.livery = _trips.size()
		trip.luck = fposmod(0.37 * _trips.size(), 1.0)
		trip.exit = _on_runway(trip.arrive.points[0])
		trip.line = _on_runway(trip.leave.points[trip.leave.points.size() - 1])
		_trips.append(trip)
	for trip in _trips:
		_plan(trip)
	for i in (facts["parked"] as Array).size():
		var one: Array = facts["parked"][i]
		(
			_parked
			. append(
				{
					"kind": int(one[4]),
					"place":
					Transform3D(Basis(Vector3.UP, one[3]), Vector3(one[0], one[1], one[2])),
					"looks":
					Color(float((i * 5 + 3) % 8) / 16.0, 0.0, 1.0, fposmod(i * 0.618, 1.0)),
				}
			)
		)


## How long all the planes take to be back where they were, s.
func lasts() -> float:
	return EVERY_S * _trips.size()


func _on_runway(p: Vector3) -> float:
	var way := _runway.points[_runway.points.size() - 1] - _runway.points[0]
	return (p - _runway.points[0]).dot(way.normalized())


# Seconds to go `way` metres from a speed to another one, never faster than `top`.
func _takes(way: float, top: float) -> float:
	return way / top + top / (2.0 * EASY)


func _plan(trip: Trip) -> void:
	var touch := _threshold + TOUCH_M
	var before := SKY_M / APPROACH
	var rolls := 2.0 * (trip.exit - touch) / (APPROACH + TAXI)
	var parts := [
		before,
		rolls,
		_takes(trip.arrive.long(), TAXI),
		LEAST_WAIT_S,
		_takes(trip.push.long(), PUSH),
		HOOKED_S,
		_takes(trip.leave.long(), TAXI) + TAXI / (2.0 * EASY),
		LINE_UP_S,
		LIFT / PULL,
		SKY_M / (LIFT + 8.0),
	]
	var sum := 0.0
	for part: float in parts:
		sum += part
	# It takes off half way between two landings, and stays at its gate for as long as
	# the others leave it time.
	var goes := 0.0
	for i in 8:
		goes += parts[i]
	var late := fposmod(before + EVERY_S * GAP - goes, EVERY_S)
	while sum + late + EVERY_S < lasts() - 4.0:
		late += EVERY_S
	parts[3] += late
	trip.starts = PackedFloat64Array([0.0])
	for part: float in parts:
		trip.starts.append(trip.starts[trip.starts.size() - 1] + part)


## Where the plane of a trip is at a moment of the timetable, or null while it is away.
func pose(index: int, clock: float) -> Pose:
	var trip := _trips[index]
	var time := fposmod(clock + EVERY_S * index, lasts())
	var part := trip.starts.bsearch(time, false) - 1
	if part > 9:
		return null
	var gone: float = time - trip.starts[part]
	var whole: float = trip.starts[part + 1] - trip.starts[part]
	var it := Pose.new()
	match part:
		0:
			_come_down(it, (whole - gone) * APPROACH)
		1:
			var slows := (APPROACH - TAXI) / whole
			var s := _threshold + TOUCH_M + APPROACH * gone - slows * gone * gone / 2.0
			_stand(it, _runway, s, false)
			it.basis = it.basis * Basis(Vector3.RIGHT, 0.075 * (1.0 - smoothstep(0.6, 3.4, gone)))
			it.lamps = 1.0
			it.power = 0.75 if gone > 2.0 and gone < 10.0 else 0.2
		2:
			_stand(
				it,
				trip.arrive,
				trip.arrive.long() - _left(whole - gone, trip.arrive.long(), TAXI),
				false
			)
			it.lamps = 0.5
			it.power = 0.22
		3:
			_stand(it, trip.arrive, trip.arrive.long(), false)
			it.lamps = 0.5 if gone < 9.0 or whole - gone < 25.0 else 0.0
		4:
			_stand(it, trip.push, _done(gone, trip.push.long(), PUSH), true)
			it.lamps = 0.5
			it.power = 0.1
		5:
			_stand(it, trip.push, trip.push.long(), true)
			it.lamps = 0.5
			it.power = 0.15
		6:
			var s := _done(gone, trip.leave.long(), TAXI)
			_stand(it, trip.leave, s, false)
			it.lamps = 0.5
			it.power = 0.24
		7:
			_stand(it, trip.leave, trip.leave.long(), false)
			it.lamps = 1.0
			it.power = 0.3 + 0.5 * gone / whole
		8:
			_stand(it, _runway, trip.line + PULL * gone * gone / 2.0, false)
			it.basis = it.basis * Basis(Vector3.RIGHT, 0.17 * smoothstep(whole - 2.6, whole, gone))
			it.lamps = 1.0
			it.power = 1.0
		_:
			_go_up(it, trip, gone)
	return it


# Metres still to go when `left` seconds are, and metres gone after `gone` seconds.
func _left(left: float, long: float, top: float) -> float:
	var slowing := top / EASY
	if left < slowing:
		return EASY * left * left / 2.0
	return minf(top * (left - slowing / 2.0), long)


func _done(gone: float, long: float, top: float) -> float:
	var whole := _takes(long, top)
	var speeding := top / EASY
	if gone < speeding:
		return EASY * gone * gone / 2.0
	if gone > whole:
		return long
	return minf(top * (gone - speeding / 2.0), long)


# On its wheels, `s` metres along a way, or pushed along it tail first.
func _stand(it: Pose, way: Way, s: float, backwards: bool) -> void:
	it.at = way.spot(s)
	var nose := way.spot(s + (-BASE_M if backwards else BASE_M))
	it.basis = Basis.looking_at((nose - it.at).normalized())


func _heading() -> Vector3:
	var way := _runway.points[_runway.points.size() - 1] - _runway.points[0]
	way.y = 0.0
	return way.normalized()


func _come_down(it: Pose, left: float) -> void:
	var touch := _threshold + TOUCH_M
	var ground := _runway.spot(touch)
	# Rounded out over the last 350 m.
	var high := left * GLIDE
	if left < 350.0:
		high = left * left / 700.0 * GLIDE
	else:
		high -= 175.0 * GLIDE
	it.at = ground - _heading() * left + Vector3(0, high, 0)
	# On the runway it is never under it.
	if left < touch:
		it.at.y = maxf(it.at.y, _runway.spot(touch - left).y)
	var nose := 0.035 + 0.045 * (1.0 - smoothstep(0.0, 400.0, left))
	it.basis = Basis.looking_at(_heading()) * Basis(Vector3.RIGHT, nose)
	it.basis = it.basis * Basis(Vector3.BACK, 0.012 * sin(left * 0.011))
	it.lamps = 1.0
	it.wheels = 1.0 - smoothstep(4200.0, 4900.0, left)
	it.power = 0.42
	it.flies = true


func _go_up(it: Pose, trip: Trip, gone: float) -> void:
	var from := trip.line + LIFT * LIFT / PULL / 2.0
	var ground := _runway.spot(from)
	var high := CLIMB * (gone - 3.0 + 3.0 * exp(-gone / 3.0))
	it.at = ground + _heading() * (LIFT + 4.0 + 4.0 * minf(gone / 30.0, 1.0)) * gone
	it.at.y = ground.y + high
	it.basis = (
		Basis.looking_at(_heading())
		* Basis(Vector3.RIGHT, 0.17 + 0.09 * smoothstep(0.0, 5.0, gone))
	)
	it.lamps = 1.0
	it.wheels = 1.0 - smoothstep(5.0, 10.0, gone)
	it.power = 1.0
	it.flies = true


# On another thread.
func _make() -> void:
	for kind: int in materials:
		_meshes[kind] = [PlaneShapes.build(kind, false), PlaneShapes.build(kind, true)]


func _open_crowds() -> void:
	for far in 2:
		_moving.append(_crowd(PlaneShapes.JET, far, _trips.size()))
	for kind: int in materials:
		var many := _parked.filter(func(p: Dictionary) -> bool: return p["kind"] == kind).size()
		if many > 0:
			_standing[kind] = [_crowd(kind, 0, many), _crowd(kind, 1, many)]
	var roar := _roar()
	for i in HEARD:
		var player := AudioStreamPlayer3D.new()
		player.stream = roar
		player.bus = Buses.WORLD
		player.unit_size = 42.0
		player.max_distance = LOUD_M
		player.attenuation_filter_cutoff_hz = 6000.0
		player.volume_db = -80.0
		add_child(player)
		player.play(roar.get_length() * i / HEARD)
		_voices.append(player)


func _crowd(kind: int, far: int, many: int) -> MultiMesh:
	var mesh: ArrayMesh = _meshes[kind][far]
	mesh.surface_set_material(0, materials[kind])
	var crowd := MultiMesh.new()
	crowd.transform_format = MultiMesh.TRANSFORM_3D
	crowd.use_custom_data = true
	crowd.mesh = mesh
	crowd.instance_count = many
	crowd.visible_instance_count = 0
	var node := MultiMeshInstance3D.new()
	node.multimesh = crowd
	node.ignore_occlusion_culling = true
	# They go everywhere: the box around all of them would be wrong each frame.
	node.custom_aabb = AABB(Vector3.ONE * -60000.0, Vector3.ONE * 120000.0)
	add_child(node)
	return crowd


func _process(delta: float) -> void:
	_clock += delta
	if _moving.is_empty():
		if _making.is_done():
			_open_crowds()
		return
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	var eye := camera.global_position
	var used := [0, 0]
	var heard: Array = []
	for i in _trips.size():
		var now := pose(i, _clock)
		if now == null:
			continue
		var away := now.at.distance_to(eye)
		if away > (IN_THE_AIR_M if now.flies else SEEN_M):
			continue
		var far := int(away > NEAR_M)
		var crowd := _moving[far]
		crowd.set_instance_transform(used[far], Transform3D(now.basis, now.at))
		var trip := _trips[i]
		var looks := Color(trip.livery / 16.0, now.lamps, now.wheels, trip.luck)
		crowd.set_instance_custom_data(used[far], looks)
		used[far] += 1
		if now.power > 0.0 and away < LOUD_M:
			heard.append([away / (0.15 + now.power), now])
	for far in 2:
		_moving[far].visible_instance_count = used[far]
	_since_deal += delta
	if _since_deal > DEAL_S:
		_since_deal = 0.0
		_deal(eye)
	_sound(heard, delta)


# Those that stand: who is near is drawn whole.
func _deal(eye: Vector3) -> void:
	var used := {}
	for one in _parked:
		var place: Transform3D = one["place"]
		var away := place.origin.distance_to(eye)
		if away > SEEN_M:
			continue
		var key := [one["kind"], int(away > NEAR_M)]
		var n: int = used.get(key, 0)
		var crowd: MultiMesh = _standing[key[0]][key[1]]
		crowd.set_instance_transform(n, place)
		crowd.set_instance_custom_data(n, one["looks"])
		used[key] = n + 1
	for kind: int in _standing:
		for far in 2:
			(_standing[kind][far] as MultiMesh).visible_instance_count = used.get([kind, far], 0)


func _sound(heard: Array, delta: float) -> void:
	heard.sort_custom(func(a: Array, b: Array) -> bool: return a[0] < b[0])
	for i in _voices.size():
		var player := _voices[i]
		var loud := 0.0
		if i < heard.size():
			var now: Pose = heard[i][1]
			player.global_position = now.at
			loud = now.power
			player.pitch_scale = lerpf(0.72, 1.12, loud)
		var wanted := maxf(linear_to_db(maxf(loud * 0.85, 1e-4)), -60.0)
		player.volume_db = move_toward(player.volume_db, wanted, delta * 30.0)


# Air torn apart behind the engines: deep noise that crackles, and a thin whistle.
func _roar() -> AudioStreamWAV:
	var rng := RandomNumberGenerator.new()
	rng.seed = 41
	var count := RATE * 3
	var fade := RATE / 3
	var noise := PackedFloat32Array()
	noise.resize(count + fade)
	var low := 0.0
	var lower := 0.0
	var high := 0.0
	for i in noise.size():
		var white := rng.randf_range(-1.0, 1.0)
		high += (white - high) * 0.34
		low += (white - low) * 0.055
		lower += (white - lower) * 0.009
		var crackle := 0.75 + 0.25 * sin(TAU * i / 1470.0) * sin(TAU * i / 409.0)
		noise[i] = (lower * 3.6 + low * 1.1) * crackle + high * 0.16
	var bytes := PackedByteArray()
	bytes.resize(count * 2)
	for i in count:
		var mixed := noise[i]
		if i < fade:
			mixed = lerpf(noise[count + i], noise[i], float(i) / fade)
		var whistle := sin(TAU * 1180.0 * i / RATE) * 0.012 + sin(TAU * 1743.0 * i / RATE) * 0.007
		bytes.encode_s16(i * 2, int(clampf(mixed * 0.8 + whistle, -1.0, 1.0) * 30000.0))
	var out := AudioStreamWAV.new()
	out.format = AudioStreamWAV.FORMAT_16_BITS
	out.mix_rate = RATE
	out.data = bytes
	out.loop_mode = AudioStreamWAV.LOOP_FORWARD
	out.loop_end = count
	return out
