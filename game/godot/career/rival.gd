# Another driver in a car of their own: the same DcCar as the player's, with the
# parts of game/data/career/rivals.toml and the autopilot in a hurry.
extends Node3D

const CAR := preload("res://cars/test_hatch.tscn")
const CarBeams := preload("res://world/car_beams.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Buses := preload("res://shared/sound/buses.gd")
const BUS := &"Rival"
## Wheels only feel for the ground on the first physics layer; other cars are on
## the second, as in DcTraffic.
const CARS_LAYER := 2
const GROUND_LAYER := 1
## Full volume up to here, m, then it fades with distance.
const NEAR_M := 7.0
const REV_S := 0.9
## The map is only solid near the player. Without ground from here to this far
## ahead, m, the rival glides along its way instead.
const AHEAD_M := 45.0
## Stuck against something for this long, it glides past, for this far, m.
const STUCK_S := 2.5
const STUCK_MPS := 1.0
const PAST_M := 14.0

var car: RigidBody3D

var _world: Node3D
var _way := PackedVector3Array()
var _pace := 1.0
var _grip := 1.0
var _clock := 0.0
var _waiting := true
var _still := 0.0
var _free_until := -1.0


## `race` is DcCareer.race(), against `player`. The rival waits on the grid, revving.
func setup(
	race: Dictionary, player: RigidBody3D, world: Node3D, night: bool, wet: float, grip: float
) -> void:
	_world = world
	_way = race["rival_way"]
	_pace = race["pace"]
	_grip = grip
	var garage := PlayerGarage.of(race)
	car = CAR.instantiate() as RigidBody3D
	car.name = "RivalCar"
	car.set("player_controlled", false)
	# The race is decided at the wheel, not by who got hit.
	car.set("mechanical_damage", false)
	car.collision_layer = CARS_LAYER
	car.collision_mask = GROUND_LAYER | CARS_LAYER
	# Nobody sits in it, and the inside costs a second of loading.
	var cabin := car.get_node("Cabin")
	car.remove_child(cabin)
	cabin.free()
	var body := car.get_node("Body")
	body.set("car_id", race["car"])
	add_child(car)
	world.call("strikes", car)
	car.call("wear", garage)
	car.call("mind", player)
	body.call("dress", garage.call("look"))
	body.set("running_lights", night)
	body.call("set_weather", wet, 0.12)
	car.call("hold", true)
	if night:
		var beams := CarBeams.new()
		beams.car_path = NodePath("../RivalCar")
		add_child(beams)
	_add_sound()


## Off the line.
func go() -> void:
	_waiting = false
	car.call("hold", false)
	car.call("race_route", _way, _pace, _grip)


func _physics_process(delta: float) -> void:
	if not _waiting:
		_keep_going(delta)
		return
	_clock += delta
	var beat := fposmod(_clock, REV_S) / REV_S
	car.call("set_controls", 0.75 if beat < 0.4 else 0.05, 0.0, 0.0, 1.0)


func _keep_going(delta: float) -> void:
	var at := car.global_position
	var along: float = car.call("route_distance")
	var arriving := along > float(car.call("route_length")) - 2.0 * PAST_M
	var still := car.linear_velocity.length() < STUCK_MPS and not arriving
	_still = _still + delta if still else 0.0
	if _still > STUCK_S:
		_still = 0.0
		_free_until = along + PAST_M
	var ahead := at - car.global_basis.z * AHEAD_M
	var solid: bool = _world.call("has_ground", at) and _world.call("has_ground", ahead)
	var glides := not solid or along < _free_until
	car.call("glide", glides)
	# Nobody is hit by a car that no longer minds what is in its way.
	car.collision_layer = 0 if glides else CARS_LAYER


# The engine is synthesised for whoever sits beside it: here its bus is turned
# down with distance and panned to where the car is.
func _add_sound() -> void:
	var index := AudioServer.get_bus_index(BUS)
	if index < 0:
		AudioServer.add_bus()
		index = AudioServer.bus_count - 1
		AudioServer.set_bus_name(index, BUS)
		AudioServer.set_bus_send(index, Buses.WORLD)
		AudioServer.add_bus_effect(index, AudioEffectPanner.new())
	AudioServer.set_bus_volume_linear(index, 0.0)
	var sound := ClassDB.instantiate("DcCarSound") as Node
	sound.set("car_path", NodePath("../RivalCar"))
	sound.set("seed", 7)
	sound.set("bus", BUS)
	add_child(sound)


func _process(_delta: float) -> void:
	var camera := get_viewport().get_camera_3d()
	var index := AudioServer.get_bus_index(BUS)
	if camera == null or index < 0:
		return
	var gap := car.global_position - camera.global_position
	var near := NEAR_M / maxf(gap.length(), NEAR_M)
	AudioServer.set_bus_volume_linear(index, 0.85 * near)
	var panner := AudioServer.get_bus_effect(index, 0) as AudioEffectPanner
	panner.pan = clampf(gap.normalized().dot(camera.global_basis.x) * 0.8, -1.0, 1.0)


func _exit_tree() -> void:
	var index := AudioServer.get_bus_index(BUS)
	if index >= 0:
		AudioServer.set_bus_volume_linear(index, 0.0)
