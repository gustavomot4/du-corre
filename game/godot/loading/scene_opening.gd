# Brings a scene that takes seconds to build without ever stopping the picture: the curtain
# and its film go up at once, the files are read on other threads, and a scene with a
# `warm_up` of its own (world/city.gd) gets ready a slice per frame before it enters the
# tree. The scene takes over the curtain, which stays here until it goes.
extends Node

signal built(scene: Node3D)

const OpeningCurtain := preload("res://world/opening_curtain.gd")
const Graphics := preload("res://shared/graphics/graphics.gd")
const ShaderQueue := preload("res://shared/graphics/shader_queue.gd")
const LoadingFilm := preload("res://loading/loading_film.gd")
## The film has to be on the screen before the work begins.
const SHOWN_FRAMES := 2
## Main thread time per frame while the film plays, ms.
const BUDGET_MS := 6.0
const NAP_MS := 2
const LET_GO_MS := 100

## What the curtain says from the start; the scene may change it.
var title := ""

var _path := ""
var _shaders := ShaderQueue.new()
var _reading := false
# Until somebody takes it.
var _scene: Node3D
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
	Graphics.prepare([get_viewport()])
	_build()


# Leaving in the middle: the reading ends first, or the engine closes under it, and a
# scene that nobody got yet goes away here.
func _exit_tree() -> void:
	_shaders.leave()
	while _reading and _is_on_its_way():
		RenderingServer.force_sync()
		OS.delay_msec(NAP_MS)
	if _reading:
		# It counts as read a moment before its thread lets go of it.
		OS.delay_msec(LET_GO_MS)
		ResourceLoader.load_threaded_get(_path)
	if _scene != null:
		_scene.free()


func _is_on_its_way() -> bool:
	return ResourceLoader.load_threaded_get_status(_path) == ResourceLoader.THREAD_LOAD_IN_PROGRESS


func _build() -> void:
	for i in SHOWN_FRAMES:
		await get_tree().process_frame
	_reading = ResourceLoader.load_threaded_request(_path, "", true) == OK
	while _is_on_its_way():
		await get_tree().process_frame
	_reading = false
	_scene = (ResourceLoader.load_threaded_get(_path) as PackedScene).instantiate() as Node3D
	await get_tree().process_frame
	if _scene.has_method("warm_up"):
		while not bool(_scene.call("warm_up", BUDGET_MS)):
			await get_tree().process_frame
	# Coming in asks the threads that build shaders for a few small things: they come once
	# the big ones are done.
	while not _shaders.is_empty():
		await get_tree().process_frame
	if "curtain" in _scene:
		_scene.set("curtain", _curtain)
	else:
		_curtain.waiting = false
	var ready := _scene
	_scene = null
	built.emit(ready)


func _change_to(scene: Node3D) -> void:
	# Whoever leaves in the middle takes the curtain along.
	scene.tree_exited.connect(queue_free)
	_curtain.tree_exited.connect(queue_free)
	get_tree().change_scene_to_node(scene)
