# One material per dc_world::Surface, in its order, and the switches they share:
# night, rain and the light of the street lamps.
extends RefCounted

const GROUND := preload("res://world/ground.gdshader")
const FACADE := preload("res://world/facade.gdshader")
const ROOF := preload("res://world/roof.gdshader")
const Textures := preload("res://world/surface_textures.gd")
## Measured: with this the lamp map matches the real lights of street_lights.gd.
const LAMP_POWER := 2.3
## kind in ground.gdshader, colour, roughness.
const GROUNDS := [
	[0, Color(0.30, 0.305, 0.315), 0.86],
	[1, Color(0.42, 0.41, 0.385), 0.82],
	[2, Color(0.56, 0.55, 0.52), 0.88],
	[3, Color(0.60, 0.59, 0.56), 0.85],
	[4, Color(0.44, 0.42, 0.39), 0.92],
	[5, Color(0.25, 0.33, 0.14), 0.97],
	[6, Color(0.06, 0.09, 0.10), 0.05],
	[7, Color(0.80, 0.79, 0.74), 0.7],
	[],
	[],
	[8, Color(0.50, 0.49, 0.47), 0.9],
]

var all: Array[Material] = []


func _init() -> void:
	for index in GROUNDS.size():
		var material := ShaderMaterial.new()
		if GROUNDS[index].is_empty():
			material.shader = FACADE if index == 8 else ROOF
		else:
			material.shader = GROUND
			material.set_shader_parameter("kind", GROUNDS[index][0])
			material.set_shader_parameter("tint", GROUNDS[index][1])
			material.set_shader_parameter("rough", GROUNDS[index][2])
		all.append(material)
	var textures := Textures.new().load_all()
	for key in textures:
		put(key, textures[key])
	put(&"photos", not textures.is_empty())


## Lets another shader follow the night, the rain and the street lamps.
func adopt(material: ShaderMaterial) -> void:
	all.append(material)


func put(key: StringName, value: Variant) -> void:
	for material: ShaderMaterial in all:
		material.set_shader_parameter(key, value)


## `dark` turns the lights on indoors and `lamps` those of the street, 0..1.
func set_darkness(dark: float, lamps: float) -> void:
	put(&"night", dark)
	put(&"window_power", lerpf(0.35, 1.0, dark))
	put(&"lamp_power", LAMP_POWER * lamps)


func set_wetness(wetness: float) -> void:
	put(&"wetness", wetness)
