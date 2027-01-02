# The car that poses for the photo booth: the body, the wheels and the inside of any car
# of the game, without engine, suspension or damage. It answers what the cabin asks a
# DcCar as one that is parked would. Its files are read in the background, so that nobody
# in the garage feels a frame of it.
extends Node3D

const CAR := preload("res://cars/test_hatch.tscn")
const CarModel := preload("res://cars/car_model.gd")
const CarWheels := preload("res://cars/car_wheels.gd")
const Models := preload("res://cars/models.gd")
const Wraps := preload("res://cars/finish/wraps.gd")
const Fittings := preload("res://cars/cabin/fittings.gd")
const LEFT_OUT: PackedStringArray = ["Collision", "CollisionCabin", "HoodCamera"]
## The files of a car, and whether each one is wanted with versions for far away, as
## Models and the cabin ask for them.
const FILES := {"road": true, "kit": true, "cabin": false}
## Off the road, or the shadow and the road would be drawn through each other, m.
const SHADOW_LIFT_M := 0.005
## Frames until the dials of the dashboard are printed (dash_prints.gd).
const PRINTING := 3
## Long enough for every needle and lever to get where it is going, s.
const SETTLED_S := 4.0
## Length of the car the distances of the shots were measured with, m.
const LENGTH_M := 3.8
## What the spots of the lamps come from. The lens has both sides in one mesh.
const TAIL_LAMPS: PackedStringArray = ["TaillightL", "BrakeL", "ReverseLightL"]
const HEAD_LAMPS := "lens"
const BODY := "pintura"
const LENS := Vector3(0.14, 0.08, 0.1)
const NAP_US := 500
## The share of the engine's threads that may read at once. Who reads also waits for the
## main thread; with every thread in that wait, a main one waiting for any of them, as a
## street does while it opens, would never come back.
const MOST_THREADS := 0.5
const REDLINE_RPM := 6800.0
## What is behind a wheel, by how its nodes start.
const BRAKE: Array[String] = ["freio_", "cubo_", "PlayerDisc", "PlayerHub"]

## What is being read, by file or design: static, because a garage that closes halfway
## leaves the rest for the next one.
static var _jobs := {}
## In the tree for as long as the game.
static var _keeper: Node
## Files that are there and make no scene.
static var _unreadable: PackedStringArray = []
static var _is_leaving := false

## What the rev counter shows.
var revs := 0.0

var _wheels := {}
var _spots := {}
var _tires_m := 0.29
var _track_m := 0.0
var _length_m := LENGTH_M
var _wait := 0
var _was_open := false
var _gauges := ""


# Read in a thread and handed over by the main one, the only that touches what Models
# and Wraps keep.
class Job:
	var task := -1
	var scene: PackedScene
	var sheet: Texture2D

	func is_done() -> bool:
		return WorkerThreadPool.is_task_completed(task)

	# Every task has to be waited for once.
	func close() -> void:
		WorkerThreadPool.wait_for_task_completion(task)


## Whether everything `look` needs was read; asks for what was not. A file that is not
## there counts as read.
static func is_at_hand(look: Dictionary, inside: bool) -> bool:
	var car: String = look.get("car", Models.STOCK)
	var ready := true
	for part: String in FILES:
		if part != "cabin" or inside:
			ready = _is_read(car, part) and ready
	if inside:
		ready = _is_read(Fittings.ID, "cabin") and ready
	var design: String = (look.get("styles", {}) as Dictionary).get("wrap", "")
	return ready and (design.is_empty() or _is_drawn(design))


static func _is_read(car: String, part: String) -> bool:
	for path in Models.paths(car, part):
		var full := ProjectSettings.globalize_path(path)
		if Models.has(full):
			return true
		if full in _unreadable or not FileAccess.file_exists(full):
			continue
		if not _jobs.has(full):
			if not _has_room():
				return false
			var fresh := Job.new()
			_begin(full, fresh, _read.bind(full, FILES[part], fresh))
		var job: Job = _jobs[full]
		if job.is_done():
			job.close()
			_jobs.erase(full)
			if job.scene == null:
				_unreadable.append(full)
			else:
				Models.keep(full, job.scene)
			return true
		return false
	return true


static func _is_drawn(design: String) -> bool:
	if Wraps._sheets.has(design):
		return true
	if not _jobs.has(design):
		if not _has_room():
			return false
		var fresh := Job.new()
		_begin(design, fresh, _draw_sheet.bind(design, fresh))
	var job: Job = _jobs[design]
	if not job.is_done():
		return false
	job.close()
	_jobs.erase(design)
	Wraps._sheets.take(design, func() -> Texture2D: return job.sheet)
	return true


# Whether one more file may be read: at least one at a time, or no picture would ever
# come. Who gets a no asks again in the next frame.
static func _has_room() -> bool:
	var busy := _jobs.values().filter(func(job: Job) -> bool: return not job.is_done())
	return busy.size() < maxi(int(OS.get_processor_count() * MOST_THREADS), 1)


static func _begin(what: String, job: Job, work: Callable) -> void:
	if not is_instance_valid(_keeper):
		_keeper = Node.new()
		_keeper.name = "PhotoBoothReading"
		_keeper.tree_exiting.connect(_finish_reading)
		(Engine.get_main_loop() as SceneTree).root.add_child(_keeper)
	_jobs[what] = job
	job.task = WorkerThreadPool.add_task(work, true)


# A thread that is making meshes needs the main one to answer it: a game that left
# without them would never end.
static func _finish_reading() -> void:
	_is_leaving = true
	for job: Job in _jobs.values():
		while not job.is_done():
			RenderingServer.force_sync()
			OS.delay_usec(NAP_US)
		job.close()
	_jobs.clear()


# With a document of its own: the player may step to this car meanwhile, and Models
# would be making a scene out of the same one.
static func _read(full: String, simpler: bool, job: Job) -> void:
	if _is_leaving:
		return
	var document := GLTFDocument.new()
	var state := GLTFState.new()
	if document.append_from_file(full, state) == OK:
		if simpler:
			Callable(Models, &"_simplify").call(state)
		job.scene = Callable(Models, &"_finish").call([document, state])


static func _draw_sheet(design: String, job: Job) -> void:
	job.sheet = Callable(Wraps, &"_draw").call(design)


## `car` as it leaves the factory. Dress it before the picture.
func _init(car: String) -> void:
	name = "Poser_" + car
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	var whole := CAR.instantiate()
	for part in whole.get_children():
		if part.name in LEFT_OUT:
			continue
		part.owner = null
		whole.remove_child(part)
		add_child(part)
	whole.free()
	(get_node("Body") as CarModel).car_id = car
	var file := Models.bring(Models.paths(car, "road"))
	for wheel: String in CarModel.WHEELS:
		var own := file.get_node_or_null(wheel) as Node3D if file != null else null
		_wheels[wheel] = own.position if own != null else (get_node(wheel) as Node3D).position
	for spot: String in CarModel.SPOTS:
		var own := file.get_node_or_null(spot) as Node3D if file != null else null
		_spots[spot] = own.position if own != null else CarModel.SPOTS[spot]
	_find_lamps(file)
	if file != null:
		file.free()
	_tires_m = (_wheels["WheelFL"] as Vector3).y
	_track_m = absf((_wheels["WheelFL"] as Vector3).x)


# The lamps, the roof and the middle of the car, which the file does not name.
func _find_lamps(file: Node3D) -> void:
	var tail := Vector3.ZERO
	var found := 0
	var whole := AABB(Vector3(-0.8, 0.2, -2.0), Vector3(1.6, 1.2, 3.8))
	var lens := AABB(Vector3(-0.7, 0.4, -1.9), Vector3(1.4, 0.3, 0.2))
	var body := file.get_node_or_null("Body") if file != null else null
	_spots["Exit"] = Models.vector(Models.MEASURES["exit"])
	if body != null:
		_spots["Exit"] = Models.vector(Models.measures(body)["exit"])
		whole = _bounds(body, BODY, whole)
		lens = _bounds(body, HEAD_LAMPS, lens)
		for lamp in TAIL_LAMPS:
			if body.has_node(lamp):
				tail += _bounds(body, lamp, whole).get_center()
				found += 1
	_length_m = whole.size.z
	var middle := whole.get_center()
	_spots["Middle"] = Vector3(0.0, 0.0, middle.z)
	_spots["Top"] = Vector3(0.0, whole.end.y, middle.z)
	_spots["Tail"] = Vector3(0.0, whole.end.y, whole.end.z)
	_spots["Headlight"] = (
		Vector3(lens.position.x, lens.end.y, lens.position.z) + LENS * Vector3(1.0, -1.0, 1.0)
	)
	_spots["Taillight"] = tail / found if found > 0 else Vector3(-0.6, 0.7, whole.end.z)


static func _bounds(body: Node, part: String, otherwise: AABB) -> AABB:
	var mesh := body.get_node_or_null(part) as MeshInstance3D
	return mesh.transform * mesh.get_aabb() if mesh != null else otherwise


## How much longer than the first car this one is.
func stretch() -> float:
	return _length_m / LENGTH_M


## Where the plates, the pipe, the end of a side exhaust, the wheels, the lamps on the left,
## the middle, the top and the tail of this car are.
func spot(which: String) -> Vector3:
	var at: Vector3 = _spots.get(which, _wheels.get(which, Vector3.ZERO))
	return to_global(at)


## Where a picture from inside is measured from.
func view_origin(shot: String) -> Vector3:
	return to_global(get_node("Cabin").call("view_origin", shot))


## Which way it looks from there.
func view_side(shot: String) -> Vector3:
	return get_node("Cabin").call("view_side", shot)


## The middle of the gauges that did not come with the car.
func dials() -> Vector3:
	var sum := Vector3.ZERO
	var model := get_node("Cabin").get("_model") as Node3D
	if model == null:
		return sum
	var faces := model.find_children("Dial_%s_*" % _gauges, "Node3D", true, false)
	for face: Node3D in faces:
		sum += face.global_position / faces.size()
	return sum


## Puts on a `DcGarage.look()` and turns the front wheels by `steer` degrees.
func wear(look: Dictionary, lit: bool, steer: float) -> void:
	var body := get_node("Body") as CarModel
	var styles: Dictionary = look.get("styles", {})
	if styles.get("gauges", "") != _gauges:
		_gauges = styles.get("gauges", "")
		_wait = PRINTING
	# DcCar keeps its frame where the springs leave the body: lower the car and the
	# wheels come up in it. Lower one end more and the car leans on its four wheels.
	var sunk: Vector2 = look.get("lowering_m", Vector2.ZERO)
	var front: Vector3 = _wheels["WheelFL"]
	var rear: Vector3 = _wheels["WheelRL"]
	rotation.x = atan2(sunk.y - sunk.x, rear.z - front.z)
	position.y = front.y - (front.y + sunk.x) * cos(rotation.x) + front.z * sin(rotation.x)
	var wider := float(look.get("half_track_m", _track_m)) - _track_m
	for wheel: String in _wheels:
		var at: Vector3 = _wheels[wheel]
		at += Vector3(signf(at.x) * wider, sunk.x if at.z < 0.0 else sunk.y, 0.0)
		var turned := deg_to_rad(steer) if at.z < 0.0 else 0.0
		var pose := Transform3D(Basis(Vector3.UP, turned), at)
		(get_node(wheel) as Node3D).transform = pose
		var caliper := body.get_node_or_null(wheel.replace("Wheel", "Caliper")) as Node3D
		if caliper != null:
			caliper.transform = pose
	body.dress(look)
	body.set_weather(0.0, 0.0)
	body.stand(lit)
	if lit:
		# The lamp of the neon would show as a spark on the polished floor.
		for lamp: OmniLight3D in body.find_children("*", "OmniLight3D", true, false):
			lamp.light_specular = 0.0
	var shadow := body.get_node_or_null("ContactShadow") as Node3D
	if shadow != null:
		shadow.transform = (
			transform.affine_inverse()
			* Transform3D(
				Basis.IDENTITY, position * Vector3(1.0, 0.0, 1.0) + Vector3.UP * SHADOW_LIFT_M
			)
		)


## Opens the inside or closes it. False on the frames it still needs.
func open(inside: bool) -> bool:
	# The cabin puts itself together even to be left.
	if not inside and not _was_open:
		return true
	var cabin := get_node("Cabin")
	cabin.call("visit", inside)
	cabin.set_process(false)
	if not inside:
		return true
	if not _was_open:
		_was_open = true
		_wait = PRINTING
	if cabin.get("eye") != null:
		cabin.call("_process", SETTLED_S)
	_wait -= 1
	return _wait < 0


## The meshes of the front right wheel and its tyre, without the brake and the hub behind them.
func bare_wheel() -> Node3D:
	var out := Node3D.new()
	for part: Node3D in get_node("WheelFR").get_children():
		if not _is_brake(part) and part.visible:
			_copy(part, Transform3D.IDENTITY, out)
	return out


## What was left out of bare_wheel(), and the caliper that goes with it.
func bare_brake() -> Node3D:
	var out := Node3D.new()
	for part: Node3D in get_node("WheelFR").get_children():
		if part.name == "PlayerHub" or _is_brake(part) and part.visible:
			_copy(part, Transform3D.IDENTITY, out)
	var caliper := get_node("Body").get_node_or_null("CaliperFR") as Node3D
	if caliper != null:
		_copy(caliper, caliper.transform.affine_inverse(), out)
	return out


static func _is_brake(part: Node3D) -> bool:
	if CarWheels.is_cover(part.get_parent(), part):
		return false
	return BRAKE.any(func(start: String) -> bool: return part.name.begins_with(start))


static func _copy(part: Node, into: Transform3D, table: Node3D) -> void:
	var shape := part as MeshInstance3D
	if shape == null or shape.mesh == null:
		return
	var copy := MeshInstance3D.new()
	copy.mesh = shape.mesh
	copy.transform = into * shape.transform
	for i in shape.mesh.get_surface_count():
		copy.set_surface_override_material(i, shape.get_surface_override_material(i))
	table.add_child(copy)


func speed_kmh() -> float:
	return 0.0


func acceleration() -> Vector3:
	return Vector3.ZERO


func rpm() -> float:
	return revs


func redline_rpm() -> float:
	return REDLINE_RPM


func gear() -> int:
	return 0


func gear_label() -> String:
	return "N"


func steer_angle() -> float:
	return 0.0


func handbrake_lever() -> float:
	return 1.0


func boost_bar() -> float:
	return 0.0


func nitro_left() -> float:
	return 1.0
