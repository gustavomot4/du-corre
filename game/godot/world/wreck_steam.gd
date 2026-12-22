# Steam over the cars of the traffic that will not drive again: the same as the
# player's, from a few emitters that go to the nearest wrecks.
extends Node3D

const Puffs := preload("res://feedback/puffs.gd")
const EngineSmoke := preload("res://feedback/engine_smoke.gd")
const AT_ONCE := 3
const LOOK_EVERY_S := 0.4

@export var traffic_path: NodePath

var _emitters: Array[GPUParticles3D] = []
var _since := 0.0

@onready var _traffic: Node3D = get_node(traffic_path)


func _process(delta: float) -> void:
	_since += delta
	if _since < LOOK_EVERY_S:
		return
	_since = 0.0
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	var noses: PackedVector3Array = _traffic.call("dead_noses", camera.global_position, AT_ONCE)
	if noses.is_empty() and _emitters.is_empty():
		return
	if _emitters.is_empty():
		_emitters = Puffs.make(self, EngineSmoke.STEAM, AT_ONCE)
	# Each stays with its wreck, or the plume would jump from one to another.
	var free := noses.duplicate()
	var idle: Array[GPUParticles3D] = []
	for emitter in _emitters:
		var mine := _closest(free, emitter.global_position)
		if emitter.emitting and mine >= 0:
			emitter.global_position = free[mine]
			free.remove_at(mine)
		else:
			emitter.emitting = false
			idle.append(emitter)
	for nose in free:
		if idle.is_empty():
			return
		var emitter: GPUParticles3D = idle.pop_back()
		emitter.global_position = nose
		emitter.emitting = true


func _closest(places: PackedVector3Array, to: Vector3) -> int:
	for i in places.size():
		if places[i].distance_to(to) < 4.0:
			return i
	return -1
