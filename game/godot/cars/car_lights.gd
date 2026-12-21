# Drives tail/brake and reverse lamps from DcCar's per-step lighting state.
# Reusable on any car body that exposes Taillight* and optional ReverseLight*
# MeshInstance3D nodes (C3 vehicle contract in ag/claude-demo.md).
extends Node3D

const TAIL_IDLE_ENERGY := 0.45
const TAIL_BRAKE_ENERGY := 3.4
const REVERSE_ON_ENERGY := 2.6

@export var car_path: NodePath = NodePath("..")

var _car: Node
var _tail_mat: StandardMaterial3D
var _reverse_mat: StandardMaterial3D


func _ready() -> void:
	_car = get_node_or_null(car_path)
	if _car == null or not _car.has_method("brake_light"):
		set_process(false)
		return
	_tail_mat = _unique_material(["TaillightL", "TaillightR"])
	_reverse_mat = _unique_material(["ReverseLightL", "ReverseLightR"])


func _process(_delta: float) -> void:
	var brake := clampf(float(_car.call("brake_light")), 0.0, 1.0)
	if _tail_mat != null:
		_tail_mat.albedo_color = Color(0.52, 0.04, 0.04).lerp(Color(1.0, 0.14, 0.1), brake)
		_tail_mat.emission_energy_multiplier = lerpf(TAIL_IDLE_ENERGY, TAIL_BRAKE_ENERGY, brake)
	if _reverse_mat != null:
		var reversing := bool(_car.call("reverse_light"))
		_reverse_mat.albedo_color = (
			Color(0.95, 0.96, 0.98) if reversing else Color(0.24, 0.25, 0.27)
		)
		_reverse_mat.emission_energy_multiplier = REVERSE_ON_ENERGY if reversing else 0.0


func _unique_material(node_names: Array[String]) -> StandardMaterial3D:
	var shared: StandardMaterial3D = null
	for node_name in node_names:
		var mesh_node := get_node_or_null(node_name) as MeshInstance3D
		if mesh_node == null or mesh_node.mesh == null:
			continue
		if shared == null:
			var base := mesh_node.get_active_material(0) as StandardMaterial3D
			if base == null:
				continue
			shared = base.duplicate() as StandardMaterial3D
		mesh_node.set_surface_override_material(0, shared)
	return shared
