# Gets a car ready before it is needed, a little per frame: its files are read, and the
# meshes of its body worked out for the dents (DcBodywork), on other threads. After that
# the car itself takes a couple of milliseconds to build instead of a visible stop.
extends RefCounted

const Models := preload("res://cars/models.gd")
const KitMeshes := preload("res://cars/kit_meshes.gd")
const CarModel := preload("res://cars/car_model.gd")
const CarWheels := preload("res://cars/car_wheels.gd")
const ExhaustMeshes := preload("res://cars/exhaust_meshes.gd")
const Finish := preload("res://cars/finish/car_finish.gd")
const SideWork := preload("res://shared/side_work.gd")
const FILES: PackedStringArray = ["road", "kit"]

static var _jobs := {}


## The meshes of one body, or of one part of the kit, on their way.
class Job:
	extends RefCounted
	var done := false
	var _worker: RefCounted = ClassDB.instantiate(&"DcBodywork")
	var _nodes: Array[MeshInstance3D] = []

	func _init(car: String, simple_m: float, nodes: Array[MeshInstance3D]) -> void:
		_worker.call("of_car", car)
		_worker.call("keep_simple", simple_m)
		_nodes = nodes

	func step() -> bool:
		if not done and bool(_worker.call("prepare", _nodes)):
			done = true
			for node in _nodes:
				node.free()
			_nodes.clear()
		return done


## Whether the car of a `DcGarage.look()` can be built without a stop. Call it once per
## frame until it answers true; the first call starts the work. `simple_m` as in
## car_model.gd.
static func is_ready(look: Dictionary, simple_m := 0.0) -> bool:
	var car: String = look.get("car", Models.STOCK)
	var read := true
	for part in FILES:
		if not Models.is_read(car, part):
			if not _jobs.has([car, part]):
				_jobs[[car, part]] = true
				Models.warm(car, part)
			read = false
	if not read:
		return false
	var styles: Dictionary = look.get("styles", {})
	if not _is_done([car, "", simple_m], _body.bind(car)):
		return false
	for slot in KitMeshes.SLOTS:
		var style: String = styles.get(slot, "")
		if (
			not style.is_empty()
			and not _is_done([car, slot + style, simple_m], _piece.bind(car, slot, style))
		):
			return false
	return _is_drawn(look)


# What is drawn by code for this look: wheels, tyres, brakes, exhaust and wrap. It is
# drawn by putting them on a car that nobody sees.
static func _is_drawn(look: Dictionary) -> bool:
	var key := var_to_str([look.get("car", ""), look.get("styles", {})])
	if not _jobs.has(key):
		_jobs[key] = SideWork.begin(_try_on.bind(look))
	return (_jobs[key] as SideWork.Work).is_done()


static func _try_on(look: Dictionary) -> void:
	var car: String = look.get("car", Models.STOCK)
	var body := Models.bring(Models.paths(car, "road"))
	if body == null:
		return
	var finish := Finish.new()
	if finish.bind(body):
		var measures := Models.measures(body.get_node("Body"))
		finish.wear(look)
		CarWheels.new(body, finish, Models.vector(measures["wheel"])).wear(look)
		var styles: Dictionary = look.get("styles", {})
		var pipe := body.get_node_or_null("Pipe") as Node3D
		if pipe != null:
			var room := CarModel.room_of(car)
			room.merge({"rear": styles.get("rear", ""), "skirts": styles.get("skirts", "")})
			ExhaustMeshes.exhaust(
				styles.get("exhaust", ""), pipe.position, Models.vector(measures["exit"]), room
			)
	body.free()


static func _is_done(key: Array, nodes: Callable) -> bool:
	if not _jobs.has(key):
		_jobs[key] = Job.new(key[0], key[2], nodes.call())
	return (_jobs[key] as Job).step()


# The same nodes that car_model.gd adopts: DcBodywork goes by their names.
static func _body(car: String) -> Array[MeshInstance3D]:
	var nodes: Array[MeshInstance3D] = []
	var fresh := Models.bring(Models.paths(car, "road"))
	if fresh == null:
		return nodes
	var body := fresh.get_node_or_null("Body")
	if body != null:
		for part in body.get_children():
			if part is MeshInstance3D and not part.name.begins_with("Caliper"):
				part.owner = null
				body.remove_child(part)
				nodes.append(part)
	fresh.free()
	return nodes


static func _piece(car: String, slot: String, style: String) -> Array[MeshInstance3D]:
	var nodes: Array[MeshInstance3D] = []
	for mesh: ArrayMesh in KitMeshes.pieces(car, slot, style):
		var node := MeshInstance3D.new()
		node.name = "Kit"
		node.mesh = mesh
		nodes.append(node)
	return nodes
