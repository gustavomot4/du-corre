# Those who race in the streets of the city: brings the dressed car of whoever is out,
# lends it to DcTraffic, which drives it among the others, and gives it an engine to be
# heard. Who they are is in game/data/career/racers.toml; how they drive, in dc-traffic.
extends Node3D

const CAR := preload("res://cars/test_hatch.tscn")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Models := preload("res://cars/models.gd")
const Buses := preload("res://shared/sound/buses.gd")
const CarModel := preload("res://cars/car_model.gd")
## How many of them may be out at once: the night is theirs.
const MOST := {"day": 2, "night": 3}
## As in rival.gd: wheels only feel for the ground on the first layer.
const CARS_LAYER := 2
const GROUND_LAYER := 1
## The car comes when its driver gets this close, m. Farther than that the traffic draws
## one with fewer triangles.
const DRESS_M := 170.0
const LOOK_S := 0.25
## The files a dressed car is made of (cars/models.gd).
const FILES: PackedStringArray = ["road", "kit"]
## The engine is at full volume up to here, m, and silent from the other on.
const NEAR_M := 6.0
const SILENT_M := 80.0
const LOUD := 0.8
## After a race: how long until one more, s, and how far a car has to be to just vanish
## when it finds no room in the traffic, m.
const BREATH_S := 60.0
const REST_S := 240.0
const VANISH_M := 90.0
const SLOW_MPS := 14.0

@export var world_path: NodePath
@export var traffic_path: NodePath
@export var car_path: NodePath

## Set by the city.
var night := false:
	set(value):
		night = value
		_tell_how_many()
## Off for whoever wants the streets without them.
var enabled := true:
	set(value):
		enabled = value
		_tell_how_many()

var _cast: Array = []
var _garages: Array[RefCounted] = []
var _ratings: Array[int] = []
var _known := false
# By the place in the list: the car, its sound, and until when nobody bothers them, s.
var _cars: Dictionary[int, RigidBody3D] = {}
var _sounds: Dictionary[int, Node] = {}
var _tired: Dictionary[int, float] = {}
# Whose files are on the way, and a car that still has to be dressed.
var _warmed := {}
var _bare: RigidBody3D
var _bare_who := -1
# Those who race now, and those on the way back to the traffic.
var _racing: Array[int] = []
var _returning: Array[int] = []
var _look := 0.0
var _clock := 0.0
var _lit := false
var _wet := 0.0

@onready var _world: Node3D = get_node(world_path)
@onready var _traffic: Node3D = get_node(traffic_path)
@onready var _car: RigidBody3D = get_node(car_path)


func _ready() -> void:
	if ClassDB.class_exists(&"DcCareer"):
		_cast = (ClassDB.instantiate(&"DcCareer") as RefCounted).call("street_cast")


## Everybody there is, as in DcCareer.street_cast().
func cast() -> Array:
	return _cast


## How much car it is, as the garage says.
func rating_of(who: int) -> int:
	return _ratings[who]


func car_of(who: int) -> RigidBody3D:
	return _cars.get(who)


## Those driving around who would take a race now, as in DcTraffic.racers().
func ready_ones() -> Array:
	return (_traffic.call("racers") as Array).filter(
		func(racer: Dictionary) -> bool:
			var who: int = racer["who"]
			return not racer["loose"] and _cars.has(who) and _clock > _tired.get(who, 0.0)
	)


## Takes the car of a racer out of the traffic: from here on it drives itself.
func send(racer: Dictionary) -> RigidBody3D:
	var who: int = racer["who"]
	var car: RigidBody3D = _cars.get(who)
	if car == null or not bool(_traffic.call("send_away", racer["id"])):
		return null
	car.collision_layer = CARS_LAYER
	car.collision_mask = GROUND_LAYER | CARS_LAYER
	_racing.append(who)
	return car


## The race is over: it goes back among the others as soon as there is room.
func let_go(who: int) -> void:
	_racing.erase(who)
	if _cars.has(who):
		_returning.append(who)
		_tired[who] = _clock + BREATH_S
		_traffic.call("rest_racer", who, REST_S)


func set_look(dark: bool, wet: float) -> void:
	_lit = dark
	_wet = wet
	for car: RigidBody3D in _cars.values():
		_light(car)


func _tell_how_many() -> void:
	if _known:
		var most: int = MOST["night" if night else "day"]
		_traffic.call("set_most_racers", most if enabled else 0)


func _process(delta: float) -> void:
	_clock += delta
	if not _known:
		_get_known()
		return
	_hear()
	_look -= delta
	if _look > 0.0:
		return
	_look = LOOK_S
	var out := {}
	for racer: Dictionary in _traffic.call("racers"):
		out[racer["who"]] = racer
		_bring(racer)
	for who: int in _cars.keys():
		if not out.has(who) and who not in _racing and who not in _returning:
			_drop(who)
	for who: int in _returning.duplicate():
		_bring_back(who)
	if _bare != null and not out.has(_bare_who):
		_bare.queue_free()
		_bare = null


# One garage per frame: each one works out what its car does.
func _get_known() -> void:
	if _garages.size() < _cast.size():
		var garage := PlayerGarage.of(_cast[_garages.size()])
		_garages.append(garage)
		_ratings.append((garage.call("figures") as Dictionary)["rating"])
		return
	if _cast.is_empty() or not bool(_traffic.call("is_open")):
		return
	var sheets: Array[Dictionary] = []
	for i in _cast.size():
		var one: Dictionary = _cast[i]
		var tints: Dictionary = (_garages[i].call("look") as Dictionary)["tints"]
		(
			sheets
			. append(
				{
					"garage": _garages[i],
					"model": Models.FILES.get(one["car"], one["car"]),
					"color": tints["body"],
					"pace": one["pace"],
				}
			)
		)
	_traffic.call("set_racers", sheets, 0)
	_known = true
	_tell_how_many()


# The file of the car is read in the background, on the way here.
func _bring(racer: Dictionary) -> void:
	var who: int = racer["who"]
	if _cars.has(who):
		return
	var one: Dictionary = _cast[who]
	if not _warmed.has(who):
		_warmed[who] = true
		for part in FILES:
			Models.warm(one["car"], part)
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	if (racer["at"] as Transform3D).origin.distance_to(camera.global_position) > DRESS_M:
		return
	for part in FILES:
		if not Models.is_read(one["car"], part):
			return
	if _bare == null:
		_bare = _build(who)
		_bare_who = who
		return
	if _bare_who != who:
		return
	# In a frame of its own: each half takes some milliseconds.
	var car := _bare
	_bare = null
	_dress(who, car)
	_cars[who] = car
	_traffic.call("lend_body", who, car)


func _build(who: int) -> RigidBody3D:
	var one: Dictionary = _cast[who]
	var car := CAR.instantiate() as RigidBody3D
	car.name = "Racer%d" % who
	car.set("player_controlled", false)
	# The race is decided at the wheel, not by who got hit.
	car.set("mechanical_damage", false)
	car.collision_layer = 0
	car.collision_mask = 0
	car.visible = false
	# Nobody sits in it, and the inside costs a second of loading.
	var cabin := car.get_node("Cabin")
	car.remove_child(cabin)
	cabin.free()
	var body := car.get_node("Body") as CarModel
	body.car_id = one["car"]
	# Until the traffic takes it, it waits where nobody goes.
	car.freeze = true
	add_child(car)
	_world.call("strikes", car)
	car.collision_mask = 0
	return car


func _dress(who: int, car: RigidBody3D) -> void:
	car.call("wear", _garages[who])
	(car.get_node("Body") as CarModel).dress(_garages[who].call("look"))
	_light(car)
	_add_sound(who, car)


func _drop(who: int) -> void:
	_traffic.call("take_body", who)
	_traffic.call("leave_away", _cars[who])
	_cars[who].queue_free()
	_sounds[who].queue_free()
	_cars.erase(who)
	_sounds.erase(who)
	_returning.erase(who)
	var index := AudioServer.get_bus_index(_bus(who))
	if index >= 0:
		AudioServer.remove_bus(index)


func _bring_back(who: int) -> void:
	var car := _cars[who]
	var slow := car.linear_velocity.length() < SLOW_MPS
	if slow and bool(_traffic.call("take_back", who, car)):
		car.collision_layer = 0
		car.collision_mask = 0
		_returning.erase(who)
		return
	var camera := get_viewport().get_camera_3d()
	if camera != null and camera.global_position.distance_to(car.global_position) > VANISH_M:
		_returning.erase(who)
		_drop(who)


func _light(car: RigidBody3D) -> void:
	var body := car.get_node("Body") as CarModel
	body.running_lights = _lit
	body.set_weather(_wet, 0.05)


# --- What is heard. The engine is synthesised for whoever sits beside it: here its bus is
# turned down with distance and panned to where the car is.


func _bus(who: int) -> StringName:
	return StringName("Racer%d" % who)


func _add_sound(who: int, car: RigidBody3D) -> void:
	var bus := _bus(who)
	if AudioServer.get_bus_index(bus) < 0:
		AudioServer.add_bus()
		var index := AudioServer.bus_count - 1
		AudioServer.set_bus_name(index, bus)
		AudioServer.set_bus_send(index, Buses.WORLD)
		AudioServer.add_bus_effect(index, AudioEffectPanner.new())
		AudioServer.set_bus_volume_linear(index, 0.0)
	var sound := ClassDB.instantiate(&"DcCarSound") as Node
	sound.set("car_path", NodePath("../%s" % car.name))
	sound.set("seed", 11 + who)
	sound.set("bus", bus)
	sound.process_mode = Node.PROCESS_MODE_DISABLED
	add_child(sound)
	_sounds[who] = sound


func _hear() -> void:
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	for who: int in _cars:
		var gap := _cars[who].global_position - camera.global_position
		var far := gap.length()
		var heard := far < SILENT_M
		var sound := _sounds[who]
		if heard != (sound.process_mode == Node.PROCESS_MODE_INHERIT):
			sound.process_mode = (
				Node.PROCESS_MODE_INHERIT if heard else Node.PROCESS_MODE_DISABLED
			)
		var index := AudioServer.get_bus_index(_bus(who))
		if index < 0:
			continue
		var fade := clampf((SILENT_M - far) / (SILENT_M * 0.4), 0.0, 1.0)
		var loud := LOUD * NEAR_M / maxf(far, NEAR_M) * fade
		AudioServer.set_bus_volume_linear(index, loud)
		var panner := AudioServer.get_bus_effect(index, 0) as AudioEffectPanner
		panner.pan = clampf(gap.normalized().dot(camera.global_basis.x) * 0.8, -1.0, 1.0)


func _exit_tree() -> void:
	for who: int in _cars:
		var index := AudioServer.get_bus_index(_bus(who))
		if index >= 0:
			AudioServer.remove_bus(index)
