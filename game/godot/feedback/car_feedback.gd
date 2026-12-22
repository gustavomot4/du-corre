# Everything the player feels, sees and hears coming from the car itself:
# rumble, tyre marks and smoke. One scene, so every track gets the same set by
# pointing `car_path` at its car.
extends Node3D

@export var car_path: NodePath


# Children run _ready before their parent, so hand them the car on the way in.
func _enter_tree() -> void:
	var car := get_node_or_null(car_path)
	if car == null:
		push_error("car_feedback: car_path does not point at the car")
		return
	for child in get_children():
		if "car_path" in child:
			child.set("car_path", child.get_path_to(car))
