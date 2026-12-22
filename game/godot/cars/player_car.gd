# Puts the parts of the player's garage on the car of a scene. A scene without
# this node drives the car as it left the factory.
extends Node

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Trip := preload("res://shared/trip.gd")

@export var car_path: NodePath
## Puts the car back where it was when the player left for the garage. A scene
## that has to load the place first does it by itself.
@export var returns_to_spot := true


func _ready() -> void:
	var car := get_node_or_null(car_path)
	if car == null:
		push_error("player_car: car_path does not point at the car")
		return
	PlayerGarage.shared().call("dress", car)
	var spot: Variant = Trip.take_spot(owner.scene_file_path) if returns_to_spot else null
	if spot != null:
		(car as Node3D).global_transform = spot
		car.call("reset_car")
