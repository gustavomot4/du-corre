# Brings a scene that takes seconds to build without ever stopping the picture: the curtain
# and its film go up at once, the files are read on other threads, and a scene with a
# `warm_up` of its own (world/city.gd) gets ready a slice per frame before it enters the
# tree. The scene takes over the curtain, which stays here until it goes.
extends Node

signal built(scene: Node3D)

const OpeningCurtain := preload("res://world/opening_curtain.gd")
const LoadingFilm := preload("res://loading/loading_film.gd")
## The film has to be on the screen before the work begins.
const SHOWN_FRAMES := 2
## Main thread time per frame while the film plays, ms.
const BUDGET_MS := 6.0

## What the curtain says from the start; the scene may change it.
var title := ""

var _path := ""
var _curtain := OpeningCurtain.new()


func _init(path: String) -> void:
	_path = path


## Goes to another scene through here.
static func go(tree: SceneTree, path: String) -> void:
	var opening := new(path)
	opening.name = "SceneOpening"
	opening.built.connect(opening._change_to)
	tree.root.add_child(opening)
	tree.unload_current_scene.call_deferred()


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	_curtain.title = title
	_curtain.waiting = true
	if LoadingFilm.is_here():
		_curtain.film = LoadingFilm.new()
	add_child(_curtain)
	_build()


func _build() -> void:
	for i in SHOWN_FRAMES:
		await get_tree().process_frame
	ResourceLoader.load_threaded_request(_path, "", true)
	while ResourceLoader.load_threaded_get_status(_path) == ResourceLoader.THREAD_LOAD_IN_PROGRESS:
		await get_tree().process_frame
	var scene := (ResourceLoader.load_threaded_get(_path) as PackedScene).instantiate() as Node3D
	await get_tree().process_frame
	if scene.has_method("warm_up"):
		while not bool(scene.call("warm_up", BUDGET_MS)):
			await get_tree().process_frame
	if "curtain" in scene:
		scene.set("curtain", _curtain)
	else:
		_curtain.waiting = false
	built.emit(scene)


func _change_to(scene: Node3D) -> void:
	# Whoever leaves in the middle takes the curtain along.
	scene.tree_exited.connect(queue_free)
	_curtain.tree_exited.connect(queue_free)
	get_tree().change_scene_to_node(scene)
