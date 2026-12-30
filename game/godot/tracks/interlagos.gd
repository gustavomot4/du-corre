# The autodrome of Interlagos closed for a race: only its own blocks of the map, without
# traffic nor people, in the light of any hour. Open it alone to drive, or let another
# scene bring the cars.
extends Node3D

const CityMaterials := preload("res://world/city_materials.gd")
const PropMeshes := preload("res://world/prop_meshes.gd")
const BrandSigns := preload("res://world/brand_signs.gd")
const Daylight := preload("res://world/daylight.gd")
const FALLBACK := "res://tracks/circuit.tscn"
const STREET_MATERIALS := ["leaves", "bark", "pole", "lamp_post"]
const WETNESS := {"wet": 1.0, "damp": 0.55, "dry": 0.0}
const GRIP := {"wet": 0.72, "damp": 0.84, "dry": 1.0}
const CLOUDS := {"wet": 1.0, "damp": 0.72, "dry": 0.32}
const LAMPS_ON := Vector2(0.3, 0.85)

@export_range(0.0, 24.0) var hour := 14.5
@export_enum("wet", "damp", "dry") var weather := "dry"

var materials := CityMaterials.new()
var props := PropMeshes.new()

@onready var world: Node3D = $World
@onready var track: Node3D = $Track
@onready var _lights: Node3D = $StreetLights
@onready var _sun: DirectionalLight3D = $Sun
@onready var _environment: Environment = $WorldEnvironment.environment


func _ready() -> void:
	if not bool(world.call("is_open")) or not bool(track.call("read")):
		get_tree().change_scene_to_file.call_deferred(FALLBACK)
		return
	while not materials.make_next():
		pass
	for key: String in STREET_MATERIALS:
		materials.adopt(props.get(key))
	var brands := BrandSigns.new()
	brands.connect("drawn", func(map: Texture2D) -> void: materials.put(&"brand_map", map))
	add_child(brands)
	world.set("materials", materials.all)
	world.set("prop_meshes", props.call("all"))
	world.set("prop_variants", PropMeshes.VARIANTS)
	_lights.set("materials", materials)
	show_sky(hour, weather)
	materials.finish()
	var pole: Transform3D = (track.call("grid") as Array)[0]
	world.call("load_around", pole.origin)
	var car := get_node_or_null("Car") as RigidBody3D
	if car != null:
		car.global_transform = pole.translated(Vector3.UP * 0.2)
		car.linear_velocity = Vector3.ZERO
		car.angular_velocity = Vector3.ZERO
		car.reset_physics_interpolation()
		watch(car)


## The blocks of the map come and go around this car, and around everyone asked for.
func watch(car: Node3D, first := true) -> void:
	world.call("follow" if first else "follow_too", car)


func show_sky(at_hour: float, with: String) -> void:
	hour = at_hour
	weather = with
	var wet: float = WETNESS[weather]
	var dark := Daylight.darkness(hour, CLOUDS[weather])
	var lamps := smoothstep(LAMPS_ON.x, LAMPS_ON.y, dark)
	Daylight.paint(_environment, _sun, hour, CLOUDS[weather], wet)
	materials.set_darkness(dark, lamps)
	materials.put(&"hour", hour)
	materials.set_wetness(wet)
	world.call("set_weather_grip", GRIP[weather])
	_lights.set("strength", lamps)
	(props.get("glass") as ShaderMaterial).set_shader_parameter("power", 9.0 * lamps)
