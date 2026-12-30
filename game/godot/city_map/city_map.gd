# The map of the city: what is marked on it, the way to where the player wants to
# go and the screen that shows it all. Whoever has something to put on the map
# hands over a source with `provide`; its kinds are in map_kinds.gd.
extends Node3D

const Vao := preload("res://shared/ui/vao.gd")
const JobMarker := preload("res://career/job_marker.gd")
const Kinds := preload("res://hud/map/map_kinds.gd")
const MapScreen := preload("res://city_map/map_screen.gd")
const PlayerPoints := preload("res://city_map/player_points.gd")
const Texts := preload("res://city_map/map_texts.gd")

## The way is worked out again after this long, if the car moved this far, m.
const WAY_S := 0.6
const WAY_MOVE_M := 12.0
## This close to the end of the way, or to the place itself, is being there, m.
const ARRIVE_M := 16.0
## What the small map marks is looked for this often, and this far around, m.
const NEAR_S := 0.5
const NEAR_M := 330.0

## Off while the title screen is up.
var driving := true:
	set(value):
		driving = value
		if not value and _marker != null:
			_marker.visible = false

var _live: Array[Callable] = []
var _asked: Array[Callable] = []
var _target := Vector2.INF
var _target_name := ""
var _way := PackedVector3Array()
var _way_from := Vector3.INF
var _way_age := 0.0
var _near_age := 0.0
var _hid := false
var _hidden_glass: Array[CanvasLayer] = []
var _fixed: Array[Dictionary] = []
## Whether the police posts are among them already.
var _posted := false

var _screen: MapScreen
var _marker: JobMarker

@onready var _city: Node3D = get_parent()
@onready var _car: RigidBody3D = _city.get_node("Car")
@onready var _world: Node3D = _city.get_node("World")
@onready var _hud: CanvasLayer = _city.get_node("Hud")
@onready var _career: Node3D = _city.get_node("Career")


func _ready() -> void:
	_marker = JobMarker.new()
	add_child(_marker)
	var small: Control = _hud.get("map")
	if not bool(_world.call("is_open")) or small == null:
		set_physics_process(false)
		return
	_screen = MapScreen.new()
	_screen.gather = points.bind(true)
	_screen.aimed.connect(_on_aimed)
	_screen.dropped.connect(drop)
	_screen.closed.connect(_show_glass)
	add_child(_screen)
	# Long enough for a frame of its own.
	_set_up.call_deferred()
	provide(_places)
	provide(func() -> Array: return PlayerPoints.shared().get("list"))
	provide(Callable(_career, "map_points"))
	provide(Callable(_career, "map_offers"), false)
	_hud.get_node("PauseMenu").set("open_map", open)


func _set_up() -> void:
	await get_tree().process_frame
	if is_inside_tree():
		_screen.setup(_world, _car)


## `source` returns an Array of `{kind, at: Vector2, name, about}`, with a kind of
## map_kinds.gd. One that is not `live` is only asked when the big map opens.
func provide(source: Callable, live := true) -> void:
	(_live if live else _asked).append(source)


## Everything that is marked now.
func points(everything := false) -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for source in _live + (_asked if everything else [] as Array[Callable]):
		for point: Dictionary in source.call():
			out.append(point)
	return out


func open() -> void:
	if not driving or _screen == null or get_tree().paused or bool(_city.call("is_covered")):
		return
	_hidden_glass.clear()
	for sheet: CanvasLayer in [_hud] + (_career.call("glass") as Array):
		if sheet.visible:
			_hidden_glass.append(sheet)
			sheet.visible = false
	var job: Dictionary = _career.call("shown_way")
	_screen.show_way("job", job["points"], job["tone"])
	_screen.show_way("own", _flat(), Vao.OWN)
	_screen.open(_target, _target_name)


func is_open() -> bool:
	return _screen != null and _screen.visible


## Traces a way to the street nearest to `at`. False when no street leads there.
func aim(at: Vector2, title: String) -> bool:
	var way := _find(at)
	if way.size() < 2:
		return false
	_target = at
	_target_name = title
	_take(way)
	return true


func drop() -> void:
	_target = Vector2.INF
	_target_name = ""
	_way = PackedVector3Array()
	_way_from = Vector3.INF
	_marker.visible = false
	_show_way()
	_near_age = NEAR_S


## Where the player is going, or Vector2.INF.
func target() -> Vector2:
	return _target


func _show_glass() -> void:
	for sheet in _hidden_glass:
		if is_instance_valid(sheet):
			sheet.visible = true
	_hidden_glass.clear()
	_near_age = NEAR_S


# A place off the points goes to the street: that is where the car can stop.
func _on_aimed(at: Vector2, title: String, exact: bool) -> void:
	var before := _target
	if not aim(at, title):
		_screen.refuse()
		return
	if not exact:
		var end := _way[-1]
		_target = Vector2(end.x, end.z)
		_target_name = _world.call("street_at", _target)
	if before != _target:
		_screen.set_target(_target, _target_name)


func _unhandled_input(event: InputEvent) -> void:
	if driving and InputMap.has_action("dc_map") and event.is_action_pressed("dc_map"):
		get_viewport().set_input_as_handled()
		open()


func _physics_process(delta: float) -> void:
	if not driving:
		return
	_near_age += delta
	if _near_age >= NEAR_S:
		_near_age = 0.0
		_mark_near()
	if not _target.is_finite():
		return
	# A race has a way of its own.
	var hide_it: bool = _career.call("is_racing")
	if hide_it != _hid:
		_hid = hide_it
		_marker.visible = not hide_it
		_show_way()
	if hide_it:
		return
	var at := _car.global_position
	var end := Vector2(_way[-1].x, _way[-1].z)
	var here := Vector2(at.x, at.z)
	if minf(here.distance_to(end), here.distance_to(_target)) < ARRIVE_M:
		var title := _target_name.to_upper()
		_hud.call("notify", Texts.ARRIVED if title.is_empty() else Texts.ARRIVED_AT % title)
		drop()
		return
	_way_age += delta
	if _way_age > WAY_S and at.distance_to(_way_from) > WAY_MOVE_M:
		var way := _find(_target)
		# Off the streets for a moment: the last one still serves.
		if way.size() > 1:
			_take(way)


func _find(to: Vector2) -> PackedVector3Array:
	return _world.call("way_to", _car.global_position, -_car.global_basis.z, to)


func _take(way: PackedVector3Array) -> void:
	var moved := _way.is_empty() or _way[-1].distance_to(way[-1]) > 1.0
	_way = way
	_way_from = _car.global_position
	_way_age = 0.0
	if moved or not _marker.visible:
		var place := Transform3D(Basis.IDENTITY, way[-1])
		_marker.show_at(place, Vao.OWN, _city.get("night"))
		_marker.visible = not _hid
	_show_way()


func _show_way() -> void:
	var line := PackedVector2Array() if _hid else _flat()
	_hud.call("show_own_way", line)
	if _screen != null:
		_screen.show_way("own", _flat(), Vao.OWN)


func _flat() -> PackedVector2Array:
	var line := PackedVector2Array()
	for p in _way:
		line.append(Vector2(p.x, p.z))
	return line


# The marks of the small map: what is around, and where the player is going.
func _mark_near() -> void:
	var here := Vector2(_car.global_position.x, _car.global_position.z)
	var near: Array[Dictionary] = []
	for point in points():
		var look: Dictionary = Kinds.KINDS[point["kind"]]
		if not (look.get("near", false) or look.get("own", false)):
			continue
		if here.distance_to(point["at"]) < NEAR_M:
			near.append({"kind": point["kind"], "at": point["at"]})
	if _target.is_finite() and not _hid:
		near.append({"kind": "target", "at": _target})
	_hud.call("show_points", near)


# What never moves: the names of the map and, once the traffic has read its
# streets, the police and the petrol station.
func _places() -> Array[Dictionary]:
	if _fixed.is_empty():
		for place: Dictionary in _world.call("map_places"):
			if Kinds.KINDS.has(place["kind"]):
				_fixed.append(place)
	var traffic := _city.get_node("Traffic")
	if not _posted and bool(traffic.call("is_open")):
		_posted = true
		for post: Vector2 in traffic.call("police_posts"):
			_fixed.append({"kind": "police", "at": post, "name": Texts.POLICE})
	var meet := _city.get_node("Meet")
	if not bool(meet.call("exists")):
		return _fixed
	var at: Vector3 = meet.call("place")
	var station := {
		"kind": "meet",
		"at": Vector2(at.x, at.z),
		"name": Texts.MEETING,
		"about": Texts.MEETING_ABOUT
	}
	return _fixed + ([station] as Array[Dictionary])
