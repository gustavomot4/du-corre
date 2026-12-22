# The real Paulista: the generated map around the car, with night, rain and
# street lights. The map is made by tools/osm-import and is not in the
# repository; without it the game goes back to the circuit.
extends Node3D

const CityMaterials := preload("res://world/city_materials.gd")
const PropMeshes := preload("res://world/prop_meshes.gd")
const ShopSigns := preload("res://world/shop_signs.gd")
const OpeningCurtain := preload("res://world/opening_curtain.gd")
const TrafficCars := preload("res://world/traffic_cars.gd")
const PeopleMesh := preload("res://world/people_mesh.gd")
const TrafficSigns := preload("res://world/traffic_signs.gd")
const Trip := preload("res://shared/trip.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const CareerTexts := preload("res://career/career_texts.gd")
const FALLBACK := "res://tracks/circuit.tscn"
const WEATHERS := ["wet", "damp", "dry"]
const WEATHER_NAMES := {"wet": "CHUVA", "damp": "ASFALTO ÚMIDO", "dry": "SECO"}
const WETNESS := {"wet": 1.0, "damp": 0.55, "dry": 0.0}
const GRIP := {"wet": 0.72, "damp": 0.84, "dry": 1.0}
const LIFT_M := 0.15
## Below the ground by this much, the car fell off the map.
const FALL_M := 25.0

@export var start_name := "Av. Paulista"
@export var night := true
@export_enum("wet", "damp", "dry") var weather := "damp"

## What the opening curtain says; the name of the street when empty.
var curtain_title := ""
var materials := CityMaterials.new()
var props: RefCounted
var traffic_cars := TrafficCars.new()
var people := PeopleMesh.new()

var _start := Transform3D.IDENTITY
var _floor := 0.0
var _curtain: OpeningCurtain

@onready var world: Node3D = $World
@onready var car: RigidBody3D = $Car
@onready var hud: CanvasLayer = $Hud
@onready var traffic: Node3D = $Traffic
@onready var _lights: Node3D = $StreetLights
@onready var _beams: Node3D = $CarBeams
@onready var _rain: GPUParticles3D = $Rain
@onready var _rain_sound: Node = $RainSound
@onready var _sun: DirectionalLight3D = $Sun
@onready var _environment: Environment = $WorldEnvironment.environment


func _ready() -> void:
	var cabin := car.get_node("Cabin")
	cabin.connect("occupied", func(inside: bool) -> void: _rain_sound.set("inside", inside))
	cabin.connect("wiped", func() -> void: _rain_sound.call("wipe"))
	if not bool(world.call("is_open")):
		get_tree().change_scene_to_file.call_deferred(FALLBACK)
		return
	_read_arguments()
	cover(curtain_title if not curtain_title.is_empty() else start_name)
	props = PropMeshes.new()
	materials.adopt(props.get("leaves"))
	materials.adopt(props.get("bark"))
	var signs := ShopSigns.new()
	signs.drawn.connect(func(map: Texture2D) -> void: materials.put(&"sign_map", map))
	add_child(signs)
	world.set("materials", materials.all)
	world.set("prop_meshes", props.call("all"))
	world.set("prop_variants", PropMeshes.VARIANTS)
	_lights.set("materials", materials)
	_open_traffic()
	_start = _spawn(start_name)
	apply_look()
	var left: Variant = Trip.take_spot(scene_file_path)
	var at := _start if left == null else _upright(left)
	world.call("load_around", at.origin)
	place_car(at)
	world.call("follow", car)
	world.call("strikes", car)
	traffic.call("follow", car)


## Names of the places a drive can start from.
func start_names() -> PackedStringArray:
	var names := PackedStringArray()
	for spot: Dictionary in world.call("spawns"):
		names.append(spot["name"])
	return names


## Starts again from another street.
func start_at(place: String) -> void:
	start_name = place
	_start = _spawn(place)
	cover(place)
	restart()


func restart() -> void:
	world.call("load_around", _start.origin)
	place_car(_start)
	traffic.call("reset")


## Hides the streets for a moment, while something big changes. The curtain
## leaves the tree by itself.
func cover(title: String) -> Node:
	var curtain := OpeningCurtain.new()
	curtain.title = title
	curtain.credits = world.call("attribution")
	add_child(curtain)
	_curtain = curtain
	return curtain


## Whether a curtain is still up.
func is_covered() -> bool:
	return is_instance_valid(_curtain) and _curtain.is_inside_tree()


## Time of day and weather, at once.
func set_sky(at_night: bool, wanted_weather: String) -> void:
	night = at_night
	weather = wanted_weather
	if is_node_ready():
		apply_look()


## Water on the road, 0..1.
func wetness() -> float:
	return WETNESS[weather]


## What the weather leaves of the road's grip, 0..1.
func grip() -> float:
	return GRIP[weather]


func _upright(at: Transform3D) -> Transform3D:
	var back := at.basis.z
	return Transform3D(Basis(Vector3.UP, atan2(back.x, back.z)), at.origin)


func _open_traffic() -> void:
	traffic.set("meshes", traffic_cars.all(traffic.call("kinds")))
	traffic.set("ground_mesh", traffic_cars.ground())
	traffic.set("person_mesh", people.build())
	var signs := TrafficSigns.new()
	signs.drawn.connect(traffic_cars.set_signs)
	add_child(signs)
	traffic.call("open", world.get("folder"))


func _process(_delta: float) -> void:
	if props != null and bool(traffic.call("is_open")):
		(props.get("lens") as ShaderMaterial).set_shader_parameter("clock_s", traffic.call("clock"))


func _read_arguments() -> void:
	for argument in OS.get_cmdline_user_args():
		var pair := argument.split("=", true, 1)
		if pair.size() < 2:
			continue
		match pair[0]:
			"spawn":
				start_name = pair[1]
			"weather":
				if pair[1] in WEATHERS:
					weather = pair[1]
			"day":
				night = pair[1] != "1"


func _spawn(wanted: String) -> Transform3D:
	var spots: Array = world.call("spawns")
	var chosen: Dictionary = spots[0]
	for spot: Dictionary in spots:
		if spot["name"] == wanted:
			chosen = spot
	return Transform3D(Basis(Vector3.UP, chosen["yaw"]), chosen["position"])


func _physics_process(_delta: float) -> void:
	if car.global_position.y < _floor - FALL_M:
		return_to_road()


func _unhandled_key_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed or key.echo:
		return
	if PlayerCareer.active() != null and key.keycode in [KEY_F1, KEY_F2, KEY_HOME]:
		hud.call("notify", CareerTexts.FIXED_SKY)
		return
	match key.keycode:
		KEY_F1:
			weather = WEATHERS[(WEATHERS.find(weather) + 1) % WEATHERS.size()]
			apply_look()
			hud.call("notify", WEATHER_NAMES[weather])
		KEY_F2:
			night = not night
			apply_look()
			hud.call("notify", "NOITE" if night else "DIA")
		KEY_HOME:
			restart()
		KEY_F11:
			var window := get_window()
			var full := window.mode == Window.MODE_FULLSCREEN
			window.mode = Window.MODE_WINDOWED if full else Window.MODE_FULLSCREEN


## Puts the car standing still at `spot`, which is on the road.
func place_car(spot: Transform3D) -> void:
	_floor = spot.origin.y
	# reset_car lifts it half a metre so that the wheels clear the ground.
	car.global_transform = spot.translated(Vector3.UP * (LIFT_M - 0.5))
	car.call("reset_car")


func return_to_road() -> void:
	place_car(world.call("nearest_road", car.global_position))


func apply_look() -> void:
	var wet := float(WETNESS[weather])
	materials.set_night(night)
	materials.set_wetness(wet)
	world.call("set_weather_grip", GRIP[weather])
	_lights.set("lit", night)
	_lights.call("refresh")
	_beams.set("lit", night)
	traffic.set("lights_on", night)
	traffic_cars.set_look(night, wet)
	people.set_look(night, wet)
	_rain.emitting = weather == "wet"
	_rain.visible = _rain.emitting
	_rain_sound.set("rain", 1.0 if _rain.emitting else 0.0)
	if props != null:
		(props.get("glass") as ShaderMaterial).set_shader_parameter("power", 9.0 if night else 0.0)
	var body := car.get_node("Body")
	body.set("running_lights", night)
	body.call("set_weather", wet, 0.12)
	_sun.light_energy = 0.07 if night else (0.5 if weather == "wet" else 1.25)
	_sun.light_color = Color("a2bcf0") if night else Color("fff1de")
	var sky := _environment.sky.sky_material as ShaderMaterial
	sky.set_shader_parameter("night", 1.0 if night else 0.0)
	sky.set_shader_parameter("overcast", {"wet": 1.0, "damp": 0.8, "dry": 0.35}[weather])
	_apply_air(wet)


# The air of art/lab/night.gd, thinned out because here one sees much further.
func _apply_air(wet: float) -> void:
	var air := _environment
	air.ambient_light_color = Color("8c9bbd") if night else Color("dce7f2")
	air.ambient_light_energy = 0.58 if night else 0.68
	air.tonemap_exposure = 1.08 if night else 0.86
	air.glow_intensity = 0.51 if night else 0.44
	air.adjustment_contrast = 1.045 if night else 1.0
	air.adjustment_saturation = 1.09 if night else 1.0
	air.fog_light_color = Color("2b3850") if night else Color("aabccc")
	air.fog_density = lerpf(0.0008, 0.0024, wet)
	air.volumetric_fog_density = lerpf(0.002, 0.0105, wet) if night else 0.0014
	air.volumetric_fog_albedo = Color("91a7c4") if night else Color("8595ac")
	air.volumetric_fog_ambient_inject = 0.095
