# The one at the wheel of a car the computer brings: goes round the track on a line of its
# own, leaves room for whoever is nearest, comes back to the track when stuck, and is heard
# by the people it passes. The driving itself is DcCar's autopilot, in Rust.
extends Node

## It has not moved for a while, or lies on its roof.
signal stuck

const Buses := preload("res://shared/sound/buses.gd")
const LOOK_EVERY_S := 0.1
## It leaves room for whoever is nearest, up to this far ahead and behind, m.
const SEES_M := 40.0
const BEHIND_M := 2.5
const STUCK_S := 3.0
const STUCK_MPS := 1.2
const UPRIGHT := 0.4
## Full volume up to here, m, then it fades with distance.
const NEAR_M := 7.0
const LOUD := 0.5
const COOL_KMH := 60.0

var car: RigidBody3D
## Everybody else on the track, and the cars of the people, who hear it.
var others: Array[RigidBody3D] = []
var people: Array[RigidBody3D] = []

var _line := PackedVector3Array()
var _pace := 1.0
var _wait := 0.0
var _still := 0.0
var _going := false
var _bus := &""


## `line` is the whole track; it drives `aside` metres to the right of it.
func setup(body: RigidBody3D, line: PackedVector3Array, aside: float, pace: float) -> void:
	car = body
	_pace = pace
	for i in line.size():
		var way := line[(i + 1) % line.size()] - line[i - 1]
		_line.append(line[i] + way.cross(Vector3.UP).normalized() * aside)


## Its engine, on a bus of its own. Call it with this node and the car in the tree.
func add_sound(number: int) -> void:
	_bus = StringName("PartyRival%d" % number)
	if AudioServer.get_bus_index(_bus) < 0:
		AudioServer.add_bus()
		AudioServer.set_bus_name(AudioServer.bus_count - 1, _bus)
		AudioServer.set_bus_send(AudioServer.bus_count - 1, Buses.WORLD)
	AudioServer.set_bus_volume_linear(AudioServer.get_bus_index(_bus), 0.0)
	var sound := ClassDB.instantiate("DcCarSound") as Node
	sound.set("car_path", car.get_path())
	sound.set("seed", 20 + number)
	sound.set("bus", _bus)
	add_child(sound)


func go() -> void:
	_going = true
	car.call("hold", false)
	car.call("race_laps", _line, _pace, 1.0)


func stop() -> void:
	_going = false
	car.call("stop_autopilot")


## Home: rolls on without getting in anybody's way.
func cool_down() -> void:
	car.call("limit_route_speed", 0.0, car.call("route_length"), COOL_KMH)


func _exit_tree() -> void:
	var index := AudioServer.get_bus_index(_bus)
	if index >= 0:
		AudioServer.remove_bus(index)


func _physics_process(delta: float) -> void:
	if not _going:
		return
	_wait -= delta
	if _wait <= 0.0:
		_wait = LOOK_EVERY_S
		_mind_the_nearest()
	var bad := car.linear_velocity.length() < STUCK_MPS or car.global_basis.y.y < UPRIGHT
	_still = _still + delta if bad else 0.0
	if _still > STUCK_S:
		_still = 0.0
		stuck.emit()


func _mind_the_nearest() -> void:
	var nearest: RigidBody3D = null
	var least := SEES_M
	for other in others:
		var gap := other.global_position - car.global_position
		var ahead := gap.dot(-car.global_basis.z)
		if ahead > -BEHIND_M and gap.length() < least:
			nearest = other
			least = gap.length()
	if nearest != null:
		car.call("mind", nearest)


func _process(_delta: float) -> void:
	var index := AudioServer.get_bus_index(_bus)
	if index < 0:
		return
	var nearest := INF
	for listener in people:
		nearest = minf(nearest, listener.global_position.distance_to(car.global_position))
	AudioServer.set_bus_volume_linear(index, LOUD * NEAR_M / maxf(nearest, NEAR_M))
