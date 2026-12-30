# What every city is furnished with and never changes: the meshes of trees, posts, cars and
# people, the pictures of leaves and walls. Making it takes seconds, so `begin` does it on
# another thread, behind the opening curtain, and it is kept for the next city.
extends RefCounted

## One more sheet is ready, for the uniform of this name.
signal sheet_drawn(uniform: StringName, map: Texture2D)

const SideWork := preload("res://shared/side_work.gd")
const PropMeshes := preload("res://world/prop_meshes.gd")
const TrafficCars := preload("res://world/traffic_cars.gd")
const PeopleMesh := preload("res://world/people_mesh.gd")
const BicycleMesh := preload("res://world/bicycle_mesh.gd")
const DogMesh := preload("res://world/dog_mesh.gd")
const CarBeams := preload("res://world/car_beams.gd")
const Cues := preload("res://career/cues.gd")
const TrafficSound := preload("res://world/traffic_sound.gd")
const Foliage := preload("res://world/foliage.gd")
const Grain := preload("res://world/grain.gd")
const DrawnSheet := preload("res://shared/graphics/drawn_sheet.gd")
const ShopSigns := preload("res://world/shop_signs.gd")
const BrandSigns := preload("res://world/brand_signs.gd")
const RoadBoards := preload("res://world/road_boards.gd")
const StreetPaper := preload("res://world/street_paper.gd")
const SignFaces := preload("res://world/sign_faces.gd")
const StreetNames := preload("res://world/street_names.gd")
const TrafficSigns := preload("res://world/traffic_signs.gd")

static var _kept: RefCounted
static var _makers: Array[SideWork.Work] = []

var props: PropMeshes
var traffic_cars := TrafficCars.new()
var people := PeopleMesh.new()
var bicycles := BicycleMesh.new()
var dogs := DogMesh.new()
## For DcWorld.prop_meshes.
var things: Array[Mesh] = []
## For the properties of DcTraffic, by name.
var traffic_meshes := {}
var crowd_meshes := {}
## The lettering of the streets drawn so far, by the uniform that takes it.
var sheets: Dictionary[StringName, Texture2D] = {}

var _to_draw: Array[Callable] = []
var _asked := false


## Starts to make it, on other threads.
static func begin() -> void:
	Grain.begin()
	Foliage.begin()
	if _kept != null or not _makers.is_empty():
		return
	_kept = new()
	var kinds := _kinds()
	var works: Array[Callable] = [
		_kept._make_props, _kept._make_traffic.bind(kinds), _kept._make_people, _make_rest
	]
	for work in works:
		_makers.append(SideWork.begin(work))


## Whether `take` answers without waiting.
static func is_ready() -> bool:
	return (
		_kept != null
		and _makers.all(func(maker: SideWork.Work) -> bool: return maker.is_done())
		and Grain.is_ready()
		and Foliage.is_ready()
	)


## The stock. Without a `begin` before, or too soon after it, this makes whoever asks wait.
static func take() -> RefCounted:
	begin()
	for maker in _makers:
		SideWork.wait(maker)
	_makers.clear()
	_kept.props.hang_leaves()
	return _kept


## Draws the lettering of the streets, one sheet after the other. `names` is
## DcWorld.sign_texts(). Asking again changes nothing.
func draw_sheets(tree: SceneTree, names: PackedStringArray) -> void:
	if _asked:
		return
	_asked = true
	var painters := {
		&"sign_map": ShopSigns.new,
		&"brand_map": BrandSigns.new,
		&"board_map": RoadBoards.new,
		&"paper_map": StreetPaper.new,
		&"faces": SignFaces.new,
		&"names": StreetNames.new.bind(names),
		&"signs": TrafficSigns.new,
	}
	for uniform: StringName in painters:
		_to_draw.append(_draw_sheet.bind(tree, uniform, painters[uniform]))
	_next_sheet()


## Whether nothing is left to draw. Nobody draws without a screen.
func has_sheets() -> bool:
	return _asked and _to_draw.is_empty()


func _next_sheet() -> void:
	if not _to_draw.is_empty():
		_to_draw[0].call()


func _draw_sheet(tree: SceneTree, uniform: StringName, paint: Callable) -> void:
	var sheet: DrawnSheet = paint.call()
	sheet.drawn.connect(
		func(map: Texture2D) -> void:
			sheets[uniform] = map
			sheet_drawn.emit(uniform, map)
	)
	sheet.tree_exited.connect(
		func() -> void:
			_to_draw.pop_front()
			_next_sheet()
	)
	# The scene of now may be on its way out.
	tree.root.add_child.call_deferred(sheet)


static func _kinds() -> Array:
	var traffic := ClassDB.instantiate(&"DcTraffic") as Node
	var kinds: Array = traffic.call("kinds")
	traffic.free()
	return kinds


func _make_props() -> void:
	props = PropMeshes.new(false)
	things = props.all()


func _make_traffic(kinds: Array) -> void:
	traffic_meshes["meshes"] = traffic_cars.all(kinds)
	traffic_meshes["near_meshes"] = traffic_cars.all(kinds, true)
	traffic_meshes["far_meshes"] = traffic_cars.all(kinds, false, true)
	traffic_meshes["ground_mesh"] = traffic_cars.ground()


func _make_people() -> void:
	crowd_meshes["person_mesh"] = people.build(true)
	crowd_meshes["person_far_mesh"] = people.build(false)
	crowd_meshes["bicycle_mesh"] = bicycles.build()
	crowd_meshes["dog_mesh"] = dogs.build()


# What others keep by themselves.
static func _make_rest() -> void:
	CarBeams.patterns()
	TrafficSound.sounds()
	Cues.sounds()
