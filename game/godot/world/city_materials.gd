# One material per dc_world::Surface, in its order, and the switches they share:
# night, rain and the light of the street lamps.
extends RefCounted

const GROUND := preload("res://world/ground.gdshader")
const FACADE := preload("res://world/facade.gdshader")
const ROOF := preload("res://world/roof.gdshader")
const TRIM := preload("res://world/trim.gdshader")
const BARS := preload("res://world/bars.gdshader")
const WIRE := preload("res://world/wire.gdshader")
const VENUE := preload("res://world/venue.gdshader")
const Grain := preload("res://world/grain.gd")
## Measured: with this the lamp map matches the real lights of street_lights.gd.
const LAMP_POWER := 2.3
## kind in ground.gdshader, colour, roughness; or a shader of its own.
const SURFACES := [
	[0, Color(0.30, 0.305, 0.315), 0.86],
	[1, Color(0.42, 0.41, 0.385), 0.82],
	[2, Color(0.56, 0.55, 0.52), 0.88],
	[3, Color(0.60, 0.59, 0.56), 0.85],
	[4, Color(0.44, 0.42, 0.39), 0.92],
	[5, Color(0.25, 0.33, 0.14), 0.97],
	[6, Color(0.06, 0.09, 0.10), 0.05],
	[7, Color(0.80, 0.79, 0.74), 0.7],
	[FACADE],
	[ROOF],
	[8, Color(0.50, 0.49, 0.47), 0.9],
	[TRIM],
	[BARS],
	[WIRE],
	[VENUE],
]

## Place of the cables in the table.
const WIRES := 13

var all: Array[Material] = []
var _road: Array[int] = []


func _init() -> void:
	# Drawn on other threads while the city opens, and handed over in `finish`.
	Grain.begin()


## Makes one more, and answers whether that was the last. The engine takes up to 70 ms to
## read a big shader, so whoever can wait asks for one per frame.
func make_next() -> bool:
	var index := all.size()
	if index < SURFACES.size():
		var material := ShaderMaterial.new()
		if SURFACES[index].size() == 1:
			material.shader = SURFACES[index][0]
		else:
			material.shader = GROUND
			_road.append(index)
			material.set_shader_parameter("kind", SURFACES[index][0])
			material.set_shader_parameter("tint", SURFACES[index][1])
			material.set_shader_parameter("rough", SURFACES[index][2])
		material.shader.get_rid()
		all.append(material)
	return all.size() >= SURFACES.size()


## Gives the relief to walls and streets. Waits for it if need be.
func finish() -> void:
	put(&"grain_map", Grain.sheets())


## Lets another shader follow the night, the rain and the street lamps.
func adopt(material: ShaderMaterial) -> void:
	all.append(material)


func put(key: StringName, value: Variant) -> void:
	for material: ShaderMaterial in all:
		material.set_shader_parameter(key, value)


## The same, only for what lies on the ground.
func put_road(key: StringName, value: Variant) -> void:
	for index in _road:
		(all[index] as ShaderMaterial).set_shader_parameter(key, value)


## `dark` turns the lights on indoors and `lamps` those of the street, 0..1.
func set_darkness(dark: float, lamps: float) -> void:
	put(&"night", dark)
	put(&"window_power", lerpf(0.35, 1.0, dark))
	put(&"lamp_power", LAMP_POWER * lamps)


func set_wetness(wetness: float) -> void:
	put(&"wetness", wetness)
