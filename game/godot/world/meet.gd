# The cars brought to the petrol station at night, one for each rival of
# game/data/career/rivals.toml, with the paint and the parts they race with. They
# only stand there: no engine and no suspension, but they give when hit. Where
# they stand comes from the map (dc_world::LifeMap::shown).
extends Node3D

## The player has just got to where the cars are.
signal reached

const CAR := preload("res://cars/test_hatch.tscn")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const CarModel := preload("res://cars/car_model.gd")
const CarPrep := preload("res://cars/car_prep.gd")
## As in rival.gd: a layer the wheels do not feel.
const CARS_LAYER := 2
const GROUND_LAYER := 1
const MASS_KG := 960.0
## The box of the four tyres, between the ground and the body, m.
const TYRES := Vector3(1.6, 0.3, 2.9)
## Drawn from this close, m.
const SEEN_M := 190.0
## They come and go while nobody looks: this far away, or behind the camera.
const UNSEEN_M := 120.0
## The player has arrived this close to the middle, m, and left at the other.
const HERE_M := 17.0
const GONE_M := 60.0
const LOOK_S := 0.3

@export var world_path: NodePath
@export var traffic_path: NodePath
@export var car_path: NodePath

## Set by the city.
var night := false

var _spots: Array[Transform3D] = []
var _cars: Array[RigidBody3D] = []
var _names: PackedStringArray = []
# Whose cars are still to come, and the garage of the next one.
var _awaited: Array = []
var _garage: RefCounted
var _out := false
var _here := false
var _lent := ""
var _look := 0.0
var _lit := false
var _wet := 0.0

@onready var _world: Node3D = get_node(world_path)
@onready var _traffic: Node3D = get_node(traffic_path)
@onready var _car: RigidBody3D = get_node(car_path)
@onready var _city: Node3D = get_parent()


## Whether the map has such a place, and the map is open.
func exists() -> bool:
	return not _spots.is_empty()


## Whether every car that belongs there was built.
func is_ready() -> bool:
	return exists() and _awaited.is_empty()


## The middle of it.
func place() -> Vector3:
	var sum := Vector3.ZERO
	for spot in _spots:
		sum += spot.origin
	return sum / maxf(_spots.size(), 1.0)


## The cars standing there now, by the id of their owner.
func present() -> Dictionary:
	var out := {}
	for i in _cars.size():
		if _cars[i].visible:
			out[_names[i]] = _cars[i]
	return out


## The owner took the car away for a race; an empty name brings it back.
func lend(id: String) -> void:
	_lent = id
	_show_cars()


func set_look(dark: bool, wet: float) -> void:
	_lit = dark
	_wet = wet
	for car in _cars:
		_light(car)


func _process(delta: float) -> void:
	if _spots.is_empty():
		if bool(_traffic.call("is_open")):
			_spots.assign(_traffic.call("shown_cars"))
			set_process(not _spots.is_empty())
			_awaited = _cast().slice(0, _spots.size())
		return
	if not _awaited.is_empty():
		_get_ready()
		return
	_look -= delta
	if _look > 0.0:
		return
	_look = LOOK_S
	if night != _out and _is_unseen():
		_out = night
		_show_cars()
	_welcome()


func _is_unseen() -> bool:
	if bool(_city.call("is_covered")):
		return true
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return true
	var middle := place()
	var away := camera.global_position.distance_to(middle)
	return away > UNSEEN_M or (away > 25.0 and not camera.is_position_in_frustum(middle))


func _welcome() -> void:
	var away := _car.global_position.distance_to(place())
	if _here:
		_here = _out and away < GONE_M
	elif _out and away < HERE_M:
		_here = true
		reached.emit()


func _cast() -> Array:
	return (ClassDB.instantiate(&"DcCareer") as RefCounted).call("cast")


# One car after the other, and each only when nothing of it has to be waited for: all at
# once they would stop the game.
func _get_ready() -> void:
	if _garage == null:
		_garage = PlayerGarage.of(_awaited[0])
		return
	if not CarPrep.is_ready(_garage.call("look")):
		return
	_bring(_awaited.pop_front(), _garage)
	_garage = null


func _bring(rival: Dictionary, garage: RefCounted) -> void:
	var car := _strip()
	var body := car.get_node("Body") as CarModel
	body.car_id = rival["car"]
	car.visible = false
	add_child(car)
	_dress(body, garage)
	car.name = (rival["id"] as String).to_pascal_case()
	car.global_transform = _spots[_cars.size()]
	car.collision_layer = 0
	car.reset_physics_interpolation()
	_cars.append(car)
	_names.append(rival["id"])
	_light(car)


# The shapes, the body and the wheels of the car everybody drives, without what
# makes it drive.
func _strip() -> RigidBody3D:
	var car := RigidBody3D.new()
	car.mass = MASS_KG
	car.collision_layer = CARS_LAYER
	car.collision_mask = GROUND_LAYER | CARS_LAYER
	car.freeze_mode = RigidBody3D.FREEZE_MODE_STATIC
	car.freeze = true
	car.angular_damp = 1.5
	var whole := CAR.instantiate()
	for part in whole.get_children():
		if part.name in [&"Cabin", &"HoodCamera"]:
			continue
		part.owner = null
		whole.remove_child(part)
		car.add_child(part)
	whole.free()
	var tyres := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = TYRES
	tyres.shape = box
	tyres.position.y = TYRES.y * 0.5
	car.add_child(tyres)
	return car


func _dress(body: CarModel, garage: RefCounted) -> void:
	body.dress(garage.call("look"))
	for mesh: MeshInstance3D in body.get_parent().find_children("*", "MeshInstance3D", true, false):
		mesh.visibility_range_end = SEEN_M


func _light(car: RigidBody3D) -> void:
	var body := car.get_node("Body") as CarModel
	body.set_weather(_wet, 0.05)
	body.stand(_lit)


func _show_cars() -> void:
	for i in _cars.size():
		var car := _cars[i]
		var on := _out and _names[i] != _lent
		if on and not car.visible:
			# Whatever somebody did to it last time was put right.
			car.global_transform = _spots[i]
			car.reset_physics_interpolation()
		car.visible = on
		car.collision_layer = CARS_LAYER if on else 0


# The ground is only solid near the player; elsewhere they would fall through.
func _physics_process(_delta: float) -> void:
	for car in _cars:
		var held := not car.visible or not bool(_world.call("has_ground", car.global_position))
		if car.freeze != held:
			car.freeze = held
			car.sleeping = true
