# The trains that run beside the avenue. `trains.json`, in the folder of each area,
# has the tracks they follow and where they stop (tools/osm-import/src/trains.rs);
# each track has a train every few minutes, on a timetable that never ends. Only the
# ones near the camera are drawn.
extends Node3D

const TrainMesh := preload("res://world/train_mesh.gd")
const Buses := preload("res://shared/sound/buses.gd")
const SHADER := preload("res://world/train.gdshader")
const FILE := "trains.json"
const CITY := "city.toml"
## Farther apart than this, m, two tracks are not one that crosses a border.
const GAP_M := 14.0
const KINDS := ["metro", "train"]
## Cars of a train, top speed in m/s, pull in m/s², seconds in a station and seconds
## from one train to the next.
const CARS := {"metro": 6, "train": 8}
const FAST := {"metro": 17.0, "train": 20.0}
const PULL := {"metro": 0.95, "train": 0.7}
const WAITS := {"metro": 19.0, "train": 26.0}
const EVERY := {"metro": 98.0, "train": 170.0}
## Farther than this nobody sees a train, m.
const SEEN_M := 1100.0
const MOST := 96
## From the middle of a car to the pivots of its bogies.
const PIVOT_M := 7.0
const DOORS_S := 1.6
const RATE := 22050
const HEARD := 2

## Where the map is, as in DcWorld.
@export var world_path: NodePath

var materials := {}

var _runs: Array[Run] = []
## One for the ends and one for the middles of each kind.
var _drawn := {}
var _clock := 0.0
var _voices: Array[AudioStreamPlayer3D] = []


## One track from end to end and the timetable of a train on it.
class Run:
	var kind := ""
	var points := PackedVector3Array()
	var along := PackedFloat32Array()
	## Legs between two stops: [when it leaves, from, to, when it arrives].
	var legs: Array[PackedFloat64Array] = []
	var lasts := 0.0
	var around := AABB()

	func open(facts: Dictionary) -> void:
		kind = facts["kind"]
		var flat: Array = facts["points"]
		var so_far := 0.0
		for i in range(0, flat.size(), 3):
			var p := Vector3(flat[i], flat[i + 1], flat[i + 2])
			if i > 0:
				so_far += p.distance_to(points[points.size() - 1])
			points.append(p)
			along.append(so_far)
		around = AABB(points[0], Vector3.ZERO)
		for p in points:
			around = around.expand(p)
		var half: float = CARS[kind] * TrainMesh.LONG[kind] / 2.0
		var from := -half
		var time := 0.0
		var halts: Array = facts["stops"].duplicate()
		halts.append(so_far + half)
		for halt: float in halts:
			if halt - from < 1.0:
				continue
			var took := _takes(halt - from)
			legs.append(PackedFloat64Array([time, from, halt, time + took]))
			time += took + float(WAITS[kind])
			from = halt
		lasts = time

	func _takes(way: float) -> float:
		var fast: float = FAST[kind]
		var pull: float = PULL[kind]
		if way < fast * fast / pull:
			return 2.0 * sqrt(way / pull)
		return way / fast + fast / pull

	## Where the middle of the train is, how fast it goes and how open its doors are.
	func at(time: float) -> Vector3:
		var fast: float = FAST[kind]
		var pull: float = PULL[kind]
		var leg := legs[0]
		for one in legs:
			if one[0] > time:
				break
			leg = one
		var gone := time - leg[0]
		var took := leg[3] - leg[0]
		if gone >= took:
			var stood := gone - took
			var left := float(WAITS[kind]) - stood
			return Vector3(leg[2], 0.0, clampf(minf(stood, left) / DOORS_S, 0.0, 1.0))
		var way := leg[2] - leg[1]
		var speeding := minf(took / 2.0, fast / pull)
		var top := speeding * pull
		if gone < speeding:
			return Vector3(leg[1] + pull * gone * gone / 2.0, pull * gone, 0.0)
		if took - gone < speeding:
			var rest := took - gone
			return Vector3(leg[1] + way - pull * rest * rest / 2.0, pull * rest, 0.0)
		return Vector3(leg[1] + top * speeding / 2.0 + top * (gone - speeding), top, 0.0)

	func spot(s: float) -> Vector3:
		var i := clampi(along.bsearch(s) - 1, 0, points.size() - 2)
		var share := (s - along[i]) / maxf(along[i + 1] - along[i], 0.01)
		return points[i].lerp(points[i + 1], clampf(share, 0.0, 1.0))


func _ready() -> void:
	for kind: String in KINDS:
		var material := ShaderMaterial.new()
		material.shader = SHADER
		material.set_shader_parameter("metro", 1.0 if kind == "metro" else 0.0)
		materials[kind] = material
	_read(String(get_node(world_path).get("folder")))
	if _runs.is_empty():
		set_process(false)
		return
	for kind: String in KINDS:
		for ahead: bool in [true, false]:
			var crowd := MultiMesh.new()
			crowd.transform_format = MultiMesh.TRANSFORM_3D
			crowd.use_custom_data = true
			crowd.mesh = TrainMesh.build(kind, ahead, materials[kind])
			crowd.instance_count = MOST
			crowd.visible_instance_count = 0
			var node := MultiMeshInstance3D.new()
			node.multimesh = crowd
			node.ignore_occlusion_culling = true
			# They go everywhere: the box around all of them would be wrong each frame.
			node.custom_aabb = AABB(Vector3.ONE * -60000.0, Vector3.ONE * 120000.0)
			add_child(node)
			_drawn[[kind, ahead]] = crowd
	var rumble := _rumble()
	for i in HEARD:
		var player := AudioStreamPlayer3D.new()
		player.stream = rumble
		player.bus = Buses.WORLD
		player.unit_size = 14.0
		player.max_distance = 220.0
		player.volume_db = -80.0
		add_child(player)
		player.play(rumble.get_length() * i / HEARD)
		_voices.append(player)


func _read(folder: String) -> void:
	var all: Array[Dictionary] = []
	for place in _places(folder):
		var path := place.path_join(FILE)
		if not FileAccess.file_exists(path):
			continue
		var facts: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if facts is Dictionary:
			for one: Dictionary in facts["runs"]:
				all.append(one)
	for one in joined(all):
		var run := Run.new()
		run.open(one)
		_runs.append(run)


# The folder of the map and the ones beside it that `city.toml` puts in the same city,
# as dc-world does.
func _places(folder: String) -> PackedStringArray:
	var own := ProjectSettings.globalize_path(folder).simplify_path()
	var beside := own.get_base_dir()
	var list := ConfigFile.new()
	var names: Array = []
	if list.load(beside.path_join(CITY)) == OK:
		names = list.get_value("", "areas", [])
	var out := PackedStringArray([own])
	if own.get_file() in names:
		for area: String in names:
			if area != own.get_file():
				out.append(beside.path_join(area))
	return out


## The tracks that go on from one area to the next, as one: a train does not change at
## the border.
static func joined(runs: Array[Dictionary]) -> Array[Dictionary]:
	var out := runs.duplicate()
	var i := 0
	while i < out.size():
		var next := _follower(out, i)
		if next < 0:
			i += 1
			continue
		out[i] = _one_of(out[i], out[next])
		out.remove_at(next)
		if next < i:
			i -= 1
	return out


# Which run starts where this one ends, and goes the same way; -1 if none does.
static func _follower(runs: Array[Dictionary], index: int) -> int:
	var line: Array = runs[index]["points"]
	var end := _point(line, -1)
	var way := (end - _point(line, -2)).normalized()
	var best := -1
	var least := GAP_M
	for k in runs.size():
		if k == index or runs[k]["kind"] != runs[index]["kind"]:
			continue
		var other: Array = runs[k]["points"]
		var start := _point(other, 0)
		var goes := (_point(other, 1) - start).normalized()
		var gap := start - end
		# On the same track, not on the one beside it.
		if gap.length() < least and goes.dot(way) > 0.9 and gap.dot(way) > 0.9 * gap.length():
			least = gap.length()
			best = k
	return best


static func _one_of(a: Dictionary, b: Dictionary) -> Dictionary:
	var long := 0.0
	var line: Array = a["points"].duplicate()
	for i in range(1, line.size() / 3):
		long += _point(line, i).distance_to(_point(line, i - 1))
	long += _point(line, -1).distance_to(_point(b["points"], 0))
	line.append_array(b["points"])
	var stops: Array = a["stops"].duplicate()
	for stop: float in b["stops"]:
		stops.append(stop + long)
	return {"kind": a["kind"], "points": line, "stops": stops}


static func _point(line: Array, index: int) -> Vector3:
	var i := index * 3 if index >= 0 else line.size() + index * 3
	return Vector3(line[i], line[i + 1], line[i + 2])


func _process(delta: float) -> void:
	_clock += delta
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	var eye := camera.global_position
	var used := {}
	var heard: Array = []
	for index in _runs.size():
		var run := _runs[index]
		if not run.around.grow(SEEN_M).has_point(eye):
			continue
		var every: float = EVERY[run.kind]
		var trains := ceili(run.lasts / every)
		for k in trains:
			# Each track has its own minute.
			var time := fposmod(_clock + every * (k + 0.37 * index), every * trains)
			if time < run.lasts:
				_draw(run, run.at(time), eye, used, heard, float((index * 7 + k * 3) % 16) / 16.0)
	for key: Array in _drawn:
		(_drawn[key] as MultiMesh).visible_instance_count = used.get(key, 0)
	_sound(heard, delta)


func _draw(
	run: Run, now: Vector3, eye: Vector3, used: Dictionary, heard: Array, luck: float
) -> void:
	var middle := run.spot(now.x)
	var away := middle.distance_to(eye)
	if away > SEEN_M:
		return
	heard.append([away, middle, now.y])
	var cars: int = CARS[run.kind]
	var long: float = TrainMesh.LONG[run.kind]
	var last := run.along[run.along.size() - 1]
	for i in cars:
		var s := now.x + (cars / 2.0 - i - 0.5) * long
		# Not yet out of the tunnel, or gone.
		if s < 0.0 or s > last:
			continue
		var ahead := run.spot(s + PIVOT_M)
		var behind := run.spot(s - PIVOT_M)
		var end := i == 0 or i == cars - 1
		var key := [run.kind, end]
		var n: int = used.get(key, 0)
		if n >= MOST or ahead.is_equal_approx(behind):
			continue
		var way := (ahead - behind).normalized()
		# The driver of the last car looks back.
		var basis := Basis.looking_at(way if i < cars - 1 else -way)
		var crowd: MultiMesh = _drawn[key]
		crowd.set_instance_transform(n, Transform3D(basis, (ahead + behind) / 2.0))
		var lamps := 1.0 if i == 0 else 0.5
		crowd.set_instance_custom_data(n, Color(fposmod(luck + 0.13 * i, 1.0), lamps, now.z, 0.0))
		used[key] = n + 1


func _sound(heard: Array, delta: float) -> void:
	heard.sort_custom(func(a: Array, b: Array) -> bool: return a[0] < b[0])
	for i in _voices.size():
		var player := _voices[i]
		var loud := 0.0
		if i < heard.size():
			player.global_position = heard[i][1]
			loud = clampf(float(heard[i][2]) / 15.0, 0.0, 1.0)
			player.pitch_scale = lerpf(0.6, 1.1, loud)
		var wanted := maxf(linear_to_db(maxf(loud * 0.9, 1e-4)), -60.0)
		player.volume_db = move_toward(player.volume_db, wanted, delta * 40.0)


# Steel on steel: a low roar, and the wheels over a joint now and then.
func _rumble() -> AudioStreamWAV:
	var rng := RandomNumberGenerator.new()
	rng.seed = 23
	var count := RATE * 3
	var fade := RATE / 4
	var noise := PackedFloat32Array()
	noise.resize(count + fade)
	var low := 0.0
	var lower := 0.0
	for i in noise.size():
		var white := rng.randf_range(-1.0, 1.0)
		low += (white - low) * 0.09
		lower += (white - lower) * 0.015
		noise[i] = low * 0.6 + lower * 2.2
	var bytes := PackedByteArray()
	bytes.resize(count * 2)
	for i in count:
		var mixed := noise[i]
		if i < fade:
			mixed = lerpf(noise[count + i], noise[i], float(i) / fade)
		var t := float(i) / RATE
		var knock := 0.0
		for beat: float in [0.10, 0.23, 1.10, 1.23, 2.10, 2.23]:
			var after := t - beat
			if after > 0.0 and after < 0.12:
				knock += sin(TAU * 96.0 * after) * exp(-after * 42.0)
		var whine := sin(TAU * 310.0 * t) * 0.03
		bytes.encode_s16(
			i * 2, int(clampf(mixed * 0.75 + knock * 0.35 + whine, -1.0, 1.0) * 30000.0)
		)
	var out := AudioStreamWAV.new()
	out.format = AudioStreamWAV.FORMAT_16_BITS
	out.mix_rate = RATE
	out.data = bytes
	out.loop_mode = AudioStreamWAV.LOOP_FORWARD
	out.loop_end = count
	return out
