# Everything the player feels, sees and hears coming from the car itself:
# rumble, tyre marks, smoke and sound. One scene, so every track gets the same
# set by pointing `car_path` at its car. It also owns the main sound output:
# the volume and how the closed cabin dulls everything outside.
extends Node3D

const GameSettings := preload("res://shared/settings/game_settings.gd")
const Buses := preload("res://shared/sound/buses.gd")
const MASTER := 0
## Heard from the driver's seat with the windows up.
const CABIN_CUTOFF_HZ := 1700.0
const CABIN_VOLUME := 0.8

@export var car_path: NodePath

var _settings: RefCounted
var _muffler: AudioEffectLowPassFilter
var _inside := false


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
	Buses.open()
	_settings = GameSettings.shared()
	_settings.connect("changed", _apply_volume)
	_apply_volume(GameSettings.VOLUME)
	var cabin := get_node(car_path).get_node_or_null("Cabin")
	if cabin != null and cabin.has_signal("occupied"):
		cabin.connect("occupied", _on_cabin_occupied)


func _exit_tree() -> void:
	if _settings != null and _settings.is_connected("changed", _apply_volume):
		_settings.disconnect("changed", _apply_volume)
	# The output outlives the scene.
	_on_cabin_occupied(false)


func _apply_volume(key: String) -> void:
	if key != GameSettings.VOLUME:
		return
	var share := float(str(_settings.call("value", key))) / 100.0
	AudioServer.set_bus_mute(MASTER, share <= 0.0)
	# The ear hears in ratios: squaring makes the steps sound even.
	AudioServer.set_bus_volume_linear(MASTER, share * share)


func _on_cabin_occupied(inside: bool) -> void:
	if inside == _inside:
		return
	_inside = inside
	var street := AudioServer.get_bus_index(Buses.WORLD)
	AudioServer.set_bus_volume_linear(street, CABIN_VOLUME if inside else 1.0)
	if inside:
		_muffler = AudioEffectLowPassFilter.new()
		_muffler.cutoff_hz = CABIN_CUTOFF_HZ
		AudioServer.add_bus_effect(street, _muffler)
		return
	for i in range(AudioServer.get_bus_effect_count(street) - 1, -1, -1):
		if AudioServer.get_bus_effect(street, i) == _muffler:
			AudioServer.remove_bus_effect(street, i)
	_muffler = null
