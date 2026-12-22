# Where the player is between scenes: what to open next and where the car was
# left, so that leaving the garage goes back to the same street.
extends RefCounted

const CITY := "res://world/paulista.tscn"
const CIRCUIT := "res://tracks/circuit.tscn"
const TITLE := "res://menu/title.tscn"
const GARAGE := "res://garage/garage.tscn"

## Scene to return to from the garage.
static var from_scene := TITLE
## Where the car was in it. Empty when it should start from the usual place.
static var car_spot: Variant = null
## Scene being driven when it is not the current one, because the title screen
## opened it. Empty otherwise.
static var playing := ""


## Opens the garage, remembering the way back.
static func to_garage(tree: SceneTree, car: Node3D) -> void:
	from_scene = playing
	if from_scene.is_empty():
		var here := tree.current_scene
		from_scene = here.scene_file_path if here != null else TITLE
	playing = ""
	car_spot = car.global_transform if car != null else null
	_open(tree, GARAGE)


static func to_title(tree: SceneTree) -> void:
	car_spot = null
	_open(tree, TITLE)


static func back(tree: SceneTree) -> void:
	_open(tree, from_scene)


## Where the car was left in `scene`, once: later visits start afresh.
static func take_spot(scene: String) -> Variant:
	if scene != from_scene:
		return null
	var spot: Variant = car_spot
	car_spot = null
	return spot


static func can_open(scene: String) -> bool:
	return ResourceLoader.exists(scene)


static func _open(tree: SceneTree, scene: String) -> void:
	tree.paused = false
	tree.change_scene_to_file.call_deferred(scene)
