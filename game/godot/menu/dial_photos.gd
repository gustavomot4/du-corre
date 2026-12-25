# The speedometer and the map of each look, drawn by the real thing for the cards of the
# settings: a car that revs in the lights, on a few invented streets.
extends Node

const GameSettings := preload("res://shared/settings/game_settings.gd")
const DriveState := preload("res://hud/drive_state.gd")
const Gauge := preload("res://hud/gauges/gauge.gd")
const StreetMap := preload("res://hud/map/street_map.gd")
const DrivingHud := preload("res://hud/driving_hud.gd")
const SIZE := Vector2i(720, 454)
## The part of the 1920x1080 frame each look fills: its middle, and pictures pixels for
## each of the frame's.
const GAUGE_AT := {
	"cup": [Vector2(1540, 838), 0.62],
	"blade": [Vector2(1440, 900), 0.74],
	"closing": [Vector2(960, 900), 0.70],
}
const MAP_AT := {
	"cup": [Vector2(264, 878), 0.94],
	"blade": [Vector2(330, 890), 0.96],
	"closing": [Vector2(296, 880), 0.90],
}
## Where the subject goes in the picture: the name of the card covers the foot of it.
const MIDDLE := Vector2(360, 178)
const STREETS := [
	["AV. PAULISTA", -300.0, 40.0, 300.0, -40.0, 22.0],
	["RUA AUGUSTA", 30.0, -260.0, -20.0, 260.0, 13.0],
	["", 120.0, -260.0, 84.0, 260.0, 10.0],
	["", -70.0, -260.0, -112.0, 260.0, 10.0],
	["", -300.0, 118.0, 300.0, 52.0, 10.0],
	["", -300.0, -52.0, 300.0, -122.0, 10.0],
	["", -170.0, -260.0, -196.0, 260.0, 8.0],
]
const REV_S := 3.4

var _views: Array[SubViewport] = []
var _gauge: Gauge
var _map: StreetMap
var _car := Node3D.new()
var _state := DriveState.new()
var _clock := 0.0


func _init() -> void:
	for i in 2:
		var view := SubViewport.new()
		view.size = SIZE
		view.disable_3d = true
		view.transparent_bg = true
		view.render_target_update_mode = SubViewport.UPDATE_DISABLED
		add_child(view)
		_views.append(view)
	_views[1].add_child(_car)
	_state.kmh = 64
	_state.gear = "2"


func _ready() -> void:
	set_process(false)
	GameSettings.shared().connect("changed", func(_key: String) -> void: _rebuild())


func gauge() -> Texture2D:
	return _views[0].get_texture()


func map() -> Texture2D:
	return _views[1].get_texture()


## Draws them only while there is a card in sight that shows them.
func run(on: bool) -> void:
	if on == is_processing():
		return
	set_process(on)
	if on:
		_rebuild()
	for view in _views:
		view.render_target_update_mode = (
			SubViewport.UPDATE_ALWAYS if on else SubViewport.UPDATE_DISABLED
		)


func _rebuild() -> void:
	if not is_processing():
		return
	for old: Control in [_gauge, _map]:
		if old != null:
			old.queue_free()
	var settings := GameSettings.shared()
	var look: String = settings.call("value", GameSettings.SPEEDOMETER)
	_gauge = DrivingHud.GAUGES[look].new()
	_put(_gauge, _views[0], GAUGE_AT[look])
	look = settings.call("value", GameSettings.MAP)
	_map = StreetMap.new()
	var streets := []
	for street: Array in STREETS:
		var line := PackedVector2Array(
			[Vector2(street[1], street[2]), Vector2(street[3], street[4])]
		)
		streets.append({"points": line, "width": street[5], "name": street[0]})
	_map.setup(look, streets, [], 0.0)
	_put(_map, _views[1], MAP_AT[look])


func _put(piece: Control, view: SubViewport, place: Array) -> void:
	piece.size = Vector2(1920, 1080)
	var zoom: float = place[1]
	piece.scale = Vector2(zoom, zoom)
	piece.position = MIDDLE - (place[0] as Vector2) * zoom
	view.add_child(piece)


func _process(delta: float) -> void:
	_clock += delta
	# Up quickly and down slowly, like a foot that plays with the pedal.
	var turn := fposmod(_clock / REV_S, 1.0)
	var push := smoothstep(0.0, 0.32, turn) - smoothstep(0.4, 1.0, turn)
	_state.rpm = lerpf(1900.0, 5200.0, push)
	_state.hot = _state.rpm >= _state.warn_rpm
	_gauge.show_state(_state)
	_map.follow(_car)
