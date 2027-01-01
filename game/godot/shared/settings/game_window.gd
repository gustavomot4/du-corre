# The window of the game: full screen or not, as the player chose. Lives over the
# scenes, because F11 and Alt+Enter work in all of them.
extends Node

const GameSettings := preload("res://shared/settings/game_settings.gd")
const FrameLog := preload("res://shared/frame_log.gd")
const FrameCounter := preload("res://shared/frame_counter.gd")
const NAME := "GameWindow"

var _settings: RefCounted


## The one keeper of the window, created the first time a scene asks for it.
static func of(tree: SceneTree) -> Node:
	if tree.root.has_meta(NAME):
		return tree.root.get_meta(NAME)
	var made: Node = (load("res://shared/settings/game_window.gd") as GDScript).new()
	made.name = NAME
	tree.root.set_meta(NAME, made)
	# The root is busy while a scene comes in.
	tree.root.add_child.call_deferred(made)
	return made


## Whether this run may change its window. A script run by hand (tests, photos) keeps the
## one it was given, and inside the editor's own panel there is no window to change.
static func is_ours() -> bool:
	return (
		DisplayServer.get_name() != "headless"
		and not Engine.is_embedded_in_editor()
		and not OS.get_cmdline_args().has("--script")
	)


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	_settings = GameSettings.shared()
	_settings.connect("changed", _on_setting_changed)
	_apply()
	# They follow the game through every scene too. Tests and photos have their own measures.
	if is_ours():
		add_child(FrameLog.new())
		add_child(FrameCounter.new())


func _exit_tree() -> void:
	if _settings != null and _settings.is_connected("changed", _on_setting_changed):
		_settings.disconnect("changed", _on_setting_changed)


# Before the scenes: a menu with the focus would take Alt+Enter for a choice.
func _input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed or key.echo:
		return
	if key.keycode == KEY_F11 or (key.keycode == KEY_ENTER and key.alt_pressed):
		_settings.call("step", GameSettings.WINDOW, 1)
		get_viewport().set_input_as_handled()


func _on_setting_changed(key: String) -> void:
	if key == GameSettings.WINDOW:
		_apply()


func _apply() -> void:
	if not is_ours():
		return
	var full: bool = _settings.call("value", GameSettings.WINDOW) == "full"
	var window := get_tree().root
	if full == (window.mode in [Window.MODE_FULLSCREEN, Window.MODE_EXCLUSIVE_FULLSCREEN]):
		return
	window.mode = Window.MODE_FULLSCREEN if full else Window.MODE_MAXIMIZED
