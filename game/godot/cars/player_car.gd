# Puts the parts of the player's garage on the car of a scene. A scene without
# this node drives the car as it left the factory.
extends Node

const GameSettings := preload("res://shared/settings/game_settings.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Trip := preload("res://shared/trip.gd")
## The garage hears about the damage this long after the last hit, s. Writing the
## file in the middle of a crash could drop a frame.
const SETTLE_S := 1.5

@export var car_path: NodePath
## Puts the car back where it was when the player left for the garage. A scene
## that has to load the place first does it by itself.
@export var returns_to_spot := true

var _settings: RefCounted
var _car: Node
var _wait := 0.0


# Before the car puts itself together, or it would be built twice.
func _enter_tree() -> void:
	var garage: RefCounted = PlayerGarage.shared().get("garage")
	var body := get_node_or_null(String(car_path) + "/Body")
	if garage != null and body != null and not body.is_node_ready():
		body.set("car_id", garage.call("driving"))


func _ready() -> void:
	set_process(false)
	var car := get_node_or_null(car_path)
	if car == null:
		push_error("player_car: car_path does not point at the car")
		return
	PlayerGarage.shared().call("dress", car)
	var spot: Variant = Trip.take_spot(owner.scene_file_path) if returns_to_spot else null
	if spot != null:
		(car as Node3D).global_transform = spot
		car.call("reset_car")
	if not car.has_signal("damaged"):
		return
	_car = car
	_car.connect("damaged", _on_damaged)
	_settings = GameSettings.shared()
	_settings.connect("changed", _apply_damage)
	_apply_damage(GameSettings.DAMAGE)


func _process(delta: float) -> void:
	_wait -= delta
	if _wait <= 0.0:
		_note_damage()


func _exit_tree() -> void:
	if _settings != null and _settings.is_connected("changed", _apply_damage):
		_settings.disconnect("changed", _apply_damage)
	if is_processing() and is_instance_valid(_car):
		_note_damage()


func _apply_damage(key: String) -> void:
	if key != GameSettings.DAMAGE:
		return
	var choice: String = _settings.call("value", key)
	_car.call("set_damage_mode", choice != "off", choice == "full")


func _on_damaged(crash: bool) -> void:
	if crash:
		_wait = SETTLE_S
		set_process(true)


func _note_damage() -> void:
	set_process(false)
	var garage: RefCounted = PlayerGarage.shared().get("garage")
	if garage != null:
		garage.call("note_damage", _car)
