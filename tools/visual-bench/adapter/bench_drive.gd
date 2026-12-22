extends Node
# Drives the hatch up and down the avenue while the bench measures: the slalom
# past the parked cars, then a handbrake slide so smoke, spray, marks and squeal
# are part of the cost, then back to the start. Same laps in every round.

const START := Vector3(1.75, 0.12, 2.0)
const ROUTE := [
	Vector3(1.75, 0.0, 2.0),
	Vector3(1.75, 0.0, -14.0),
	Vector3(1.25, 0.0, -28.0),
	Vector3(1.90, 0.0, -38.0),
	Vector3(4.85, 0.0, -48.0),
	Vector3(4.85, 0.0, -60.0),
	Vector3(1.75, 0.0, -72.0),
	Vector3(1.75, 0.0, -110.0),
]
const SLIDE_FROM_Z := -78.0
const SLIDE_S := 1.6
const LAP_LIMIT_S := 25.0

var host: Node3D
var laps := 0

var _car: RigidBody3D
var _lap_s := 0.0
var _slide_s := -1.0


func _ready() -> void:
	_car = host.get_node("Car")
	_car.set("player_controlled", false)
	_start_lap()


func before_scene() -> void:
	pass


func wetness() -> Variant:
	return host.lab.road.get_shader_parameter("wetness")


func raining() -> bool:
	return host.lab.weather.emitting


func _physics_process(delta: float) -> void:
	_lap_s += delta
	if _slide_s >= 0.0:
		_slide_s += delta
		_car.call("set_controls", 0.0, 0.0, 0.5, 1.0 if _slide_s < 0.8 else 0.0)
		if _slide_s > SLIDE_S:
			_start_lap()
	elif _car.global_position.z < SLIDE_FROM_Z:
		_car.call("stop_autopilot")
		_slide_s = 0.0
	elif _lap_s > LAP_LIMIT_S:
		push_error("bench: the car got stuck at %s" % _car.global_position)
		_start_lap()


func _start_lap() -> void:
	laps += 1
	_lap_s = 0.0
	_slide_s = -1.0
	_car.call("stop_autopilot")
	host.call("respawn_car", START)
	if not bool(_car.call("follow_route", PackedVector3Array(ROUTE), false)):
		push_error("bench: the car refused the route")
