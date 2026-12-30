# The wet street as a true mirror, for whoever turns it on in AJUSTES: it draws the city
# again from under the road where the car is. Away from that plane, on a hill or on the
# other side of a crest, the reflection fades out (ground.gdshader).
extends "res://shared/graphics/floor_mirror.gd"

const GameSettings := preload("res://shared/settings/game_settings.gd")
const Graphics := preload("res://shared/graphics/graphics.gd")
const RoadPlane := preload("res://world/road_plane.gd")
const FAR_M := 90.0
const HALF := 0.5
## Under this a street is only damp, and shows nothing.
const WET := 0.2

## The road it lies on, and the materials of the ground (city_materials.gd).
var road: RoadPlane
var materials: RefCounted
## The air and the level of graphics in force: on the screen itself the same street would
## show twice.
var air: Environment
var wetness := 0.0:
	set(value):
		wetness = value
		refresh()

## Behind the curtain it draws whatever the weather, so that the graphics card has its
## shaders ready when the rain comes.
var rehearsing := false:
	set(value):
		rehearsing = value
		refresh()

var _settings: RefCounted


func _ready() -> void:
	super()
	reach_m = FAR_M
	_settings = GameSettings.shared()
	_settings.connect("changed", _on_changed)


func _exit_tree() -> void:
	_settings.disconnect("changed", _on_changed)


func _on_changed(key: String) -> void:
	if key == GameSettings.REFLECTION:
		refresh()


## Whether the player wants it.
func is_chosen() -> bool:
	return _settings.call("value", GameSettings.REFLECTION) == "on"


## Turns it on or off, by the choice of the player and the weather.
func refresh() -> void:
	if materials == null or not is_inside_tree():
		return
	var on := is_chosen() and (rehearsing or wetness > WET)
	share = HALF if on else 0.0
	materials.call("put_road", &"mirror_map", get_texture() if on else null)
	materials.call("put_road", &"mirror_on", 1.0 if on else 0.0)
	materials.call("put_road", &"mirrors", 1.0 if on or _screen_mirrors() else 0.0)
	air.ssr_enabled = _screen_mirrors() and not on
	if on:
		dress(air)


func _process(delta: float) -> void:
	floor_plane = road.plane
	var up := road.plane.normal
	materials.call("put_road", &"mirror_plane", Vector4(up.x, up.y, up.z, road.plane.d))
	super(delta)


func _screen_mirrors() -> bool:
	return Graphics.chosen()["ssr"]
