# Everything the player feels, sees and hears coming from the car itself:
# rumble, tyre marks, smoke and sound. One scene, so every track gets the same
# set by pointing `car_path` at its car.
extends Node3D

const GameSettings := preload("res://shared/settings/game_settings.gd")
const MASTER := 0

@export var car_path: NodePath

var _settings: RefCounted


# Children run _ready before their parent, so hand them the car on the way in.
func _enter_tree() -> void:
	var car := get_node_or_null(car_path)
	if car == null:
		push_error("car_feedback: car_path does not point at the car")
		return
	for child in get_children():
		if "car_path" in child:
			child.set("car_path", child.get_path_to(car))


func _ready() -> void:
	_settings = GameSettings.shared()
	_settings.connect("changed", _apply_volume)
	_apply_volume(GameSettings.VOLUME)


func _exit_tree() -> void:
	if _settings != null and _settings.is_connected("changed", _apply_volume):
		_settings.disconnect("changed", _apply_volume)


func _apply_volume(key: String) -> void:
	if key != GameSettings.VOLUME:
		return
	var share := float(str(_settings.call("value", key))) / 100.0
	AudioServer.set_bus_mute(MASTER, share <= 0.0)
	# The ear hears in ratios: squaring makes the steps sound even.
	AudioServer.set_bus_volume_linear(MASTER, share * share)
