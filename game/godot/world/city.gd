# The real Paulista: the generated map around the car, with the light of each
# hour, rain and street lights. The map is made by tools/osm-import and is not in the
# repository; without it the game goes back to the circuit.
extends Node3D

const CityMaterials := preload("res://world/city_materials.gd")
const PropMeshes := preload("res://world/prop_meshes.gd")
const OpeningCurtain := preload("res://world/opening_curtain.gd")
const LoadingFilm := preload("res://loading/loading_film.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const LightRehearsal := preload("res://world/light_rehearsal.gd")
const RoadPlane := preload("res://world/road_plane.gd")
const CityStock := preload("res://world/city_stock.gd")
const Daylight := preload("res://world/daylight.gd")
const CarMirror := preload("res://cars/finish/car_mirror.gd")
const Trip := preload("res://shared/trip.gd")
const CarPrep := preload("res://cars/car_prep.gd")
const Fittings := preload("res://cars/cabin/fittings.gd")
const Models := preload("res://cars/models.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const CareerTexts := preload("res://career/career_texts.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")
## Those of prop_meshes.gd that follow the hour, the rain and the lamps.
const STREET_MATERIALS := [
	"leaves", "bark", "stop", "pole", "lamp_post", "road_sign", "name_post", "column"
]
const FALLBACK := "res://tracks/circuit.tscn"
const WEATHERS := ["wet", "damp", "dry"]
const WEATHER_NAMES := {"wet": "CHUVA", "damp": "ASFALTO ÚMIDO", "dry": "SECO"}
const WETNESS := {"wet": 1.0, "damp": 0.55, "dry": 0.0}
const GRIP := {"wet": 0.72, "damp": 0.84, "dry": 1.0}
const CLOUDS := {"wet": 1.0, "damp": 0.72, "dry": 0.32}
## The hours F2 goes through.
const HOURS := [7.2, 12.5, 17.5, 18.75, 21.5]
const HOUR_NAMES := ["MANHÃ", "MEIO-DIA", "FIM DE TARDE", "LUSCO-FUSCO", "NOITE"]
const DAY_H := 12.5
const NIGHT_H := 21.5
## Time the sky takes to reach a new hour while one drives.
const DRIFT_S := 26.0
## The lamps of the street come on at this darkness, and are full at the other.
const LAMPS_ON := Vector2(0.3, 0.85)
const LIFT_M := 0.15
## Main thread time for new blocks per frame, on the road and behind the curtain, ms.
const BUDGET_MS := 1.5
const HIDDEN_BUDGET_MS := 6.0
## Below the last ground its wheels touched by this much, the car fell off the map.
const FALL_M := 25.0

@export var start_name := "Av. Paulista"
@export_range(0.0, 24.0) var hour := NIGHT_H
@export_enum("wet", "damp", "dry") var weather := "damp"

## Whether the hour belongs to the night. Setting it jumps to one or the other.
var night: bool:
	get:
		return Daylight.is_night(hour)
	set(value):
		hour = NIGHT_H if value else DAY_H
## What the opening curtain says; the name of the street when empty.
var curtain_title := ""
var materials := CityMaterials.new()
var props: RefCounted
## The curtain that went up before this was built, if there is one (scene_opening.gd).
var curtain: OpeningCurtain

var _start := Transform3D.IDENTITY
var _floor := 0.0
var _stock: CityStock
var _car_asked := false
var _road := RoadPlane.new()
# What is in the sky now, `{hour, clouds, wet, rain, grip}`, and where it came
# from while it drifts.
var _sky := {}
var _sky_before := {}
var _drift := 1.0

@onready var world: Node3D = $World
@onready var car: RigidBody3D = $Car
@onready var hud: CanvasLayer = $Hud
@onready var traffic: Node3D = $Traffic
@onready var _lights: Node3D = $StreetLights
@onready var _beams: Node3D = $CarBeams
@onready var _patrol: Node3D = $Patrol
@onready var _meet: Node3D = $Meet
@onready var _racers: Node3D = $StreetRacers
@onready var _street_sound: Node3D = $StreetSound
@onready var _rain: GPUParticles3D = $Rain
@onready var _splashes: GPUParticles3D = $Splashes
@onready var _mirror: SubViewport = $StreetMirror
@onready var _rain_sound: Node = $RainSound
@onready var _sun: DirectionalLight3D = $Sun
@onready var _graphics: Node = $Graphics
@onready var _environment: Environment = $WorldEnvironment.environment


func _ready() -> void:
	var cabin := car.get_node("Cabin")
	cabin.connect("occupied", func(inside: bool) -> void: _rain_sound.set("inside", inside))
	cabin.connect("wiped", func() -> void: _rain_sound.call("wipe"))
	if not bool(world.call("is_open")):
		get_tree().change_scene_to_file.call_deferred(FALLBACK)
		return
	Soundtrack.of(get_tree()).call("arrive", "street")
	_splashes.set("road", _road)
	_mirror.set("road", _road)
	_mirror.set("materials", materials)
	_mirror.set("air", _environment)
	if _stock == null:
		_read_arguments()
	cover(curtain_title if not curtain_title.is_empty() else start_name, true)
	if _stock == null:
		_furnish()
	for key in STREET_MATERIALS:
		materials.adopt(props.get(key))
	for runs: Node in [$Trains, $Flights]:
		for material: ShaderMaterial in (runs.get("materials") as Dictionary).values():
			materials.adopt(material)
	materials.put(&"shop_table", ImageTexture.create_from_image(DcShops.table()))
	# The world got a copy before the props came to the list.
	world.set("materials", materials.all)
	_lights.set("materials", materials)
	_beams.set("materials", materials)
	_stock.draw_sheets(get_tree(), world.call("sign_texts"))
	for uniform in _stock.sheets:
		_hang_sheet(uniform, _stock.sheets[uniform])
	_stock.sheet_drawn.connect(_hang_sheet)
	_graphics.connect("applied", _on_new_graphics)
	GameSettings.shared().connect("changed", _on_setting)
	_on_graphics(_graphics.get("look"))
	_start = _spawn(start_name)
	apply_look()
	var left: Variant = Trip.take_spot(scene_file_path)
	var at := _start if left == null else _upright(left)
	world.call("load_around", at.origin)
	place_car(at)
	world.call("follow", car)
	world.call("strikes", car)
	traffic.call("follow", car)
	_patrol.call("open", world, traffic)
	car.connect("damaged", _on_crash)
	materials.finish()
	_rehearse_wires.call_deferred()


## Does ahead what `_ready` would do in one go: call it once per frame, before the city
## enters the tree, until it answers true. Each call takes about `budget_ms`.
func warm_up(budget_ms: float) -> bool:
	var ground := get_node("World")
	if _stock == null:
		CityStock.begin()
		ground.call("begin")
		var driven := _warm_car()
		if not materials.make_next():
			return false
		if not (CityStock.is_ready() and bool(ground.call("is_read")) and driven):
			return false
		if not bool(ground.call("is_open")):
			return true
		_read_arguments()
		_furnish()
		_stock.draw_sheets(Engine.get_main_loop(), ground.call("sign_texts"))
		return false
	var at: Variant = Trip.car_spot if Trip.from_scene == scene_file_path else null
	var from: Transform3D = _spawn(start_name) if at == null else at
	return bool(ground.call("load_some", from.origin, budget_ms)) and _stock.has_sheets()


# The car the player gets in, while the others still have time.
func _warm_car() -> bool:
	var garage: RefCounted = PlayerGarage.shared().get("garage")
	var look: Dictionary = garage.call("look") if garage != null else {}
	var id: String = look.get("car", Models.STOCK)
	if not _car_asked:
		_car_asked = true
		Models.warm(id, "cabin")
		Models.warm(Fittings.ID, "cabin")
	var inside := Models.is_read(id, "cabin") and Models.is_read(Fittings.ID, "cabin")
	return CarPrep.is_ready(look) and inside


# Everything that stands or moves in the streets. The nodes may still be outside the tree.
func _furnish() -> void:
	_stock = CityStock.take()
	props = _stock.props
	var ground := get_node("World")
	while not materials.make_next():
		pass
	ground.set("materials", materials.all)
	ground.set("prop_meshes", _stock.things)
	ground.set("prop_variants", PropMeshes.VARIANTS)
	var streets := get_node("Traffic")
	for meshes: Dictionary in [_stock.traffic_meshes, _stock.crowd_meshes]:
		for key: String in meshes:
			streets.set(key, meshes[key])
	streets.call("open", ground.get("folder"))


func _hang_sheet(uniform: StringName, map: Texture2D) -> void:
	if uniform == &"signs":
		_stock.traffic_cars.set_signs(map)
	else:
		materials.put(uniform, map)


# The traffic and the people are drawn by the bridge, kind by kind.
func _on_graphics(look: Dictionary) -> void:
	_lights.set("shadows_m", look["lamp_shadows_m"])
	_lights.set("shops", look["shop_lights"])
	_mirror.call("refresh")
	var shade := GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	if look["crowd_shadows"]:
		shade = GeometryInstance3D.SHADOW_CASTING_SETTING_ON
	for many: Node in traffic.get_children():
		if many is MultiMeshInstance3D:
			many.cast_shadow = shade
			many.layers = 1 | CarMirror.SHINY_LAYER


# Another level asks the graphics card for shaders of its own.
func _on_new_graphics(look: Dictionary) -> void:
	_on_graphics(look)
	if not is_covered():
		cover("GRÁFICOS").set("least_s", 0.0)


# So does the mirror of the street, when the player turns it on.
func _on_setting(key: String) -> void:
	if key == GameSettings.REFLECTION and bool(_mirror.call("is_chosen")) and not is_covered():
		cover("REFLEXO DA RUA").set("least_s", 0.0)


func _on_crash(crash: bool) -> void:
	if crash:
		traffic.call("startle", car.global_position)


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
	cover(place, true)
	restart()


func restart() -> void:
	world.call("load_around", _start.origin)
	place_car(_start)
	traffic.call("reset")
	_patrol.call("reset")


## Hides the streets for a moment, while something big changes. The curtain
## leaves the tree by itself. With `film`, for whoever is on the way to somewhere, the
## tuned cars play over it, if their film was made.
func cover(title: String, film := false) -> Node:
	var early := is_instance_valid(curtain) and curtain.waiting
	if not early:
		curtain = OpeningCurtain.new()
		if film and LoadingFilm.is_here():
			curtain.film = LoadingFilm.new()
	curtain.title = title
	curtain.credits = world.call("attribution")
	var rehearsal := LightRehearsal.new()
	rehearsal.others = [_lights, _beams]
	var mirror := car.get_node_or_null("Mirror") as CarMirror
	if mirror != null and mirror.visible:
		rehearsal.mirrors = [mirror]
	rehearsal.is_early = func() -> bool:
		return bool(world.call("busy")) or not bool(_patrol.call("is_ready"))
	world.set("budget_ms", HIDDEN_BUDGET_MS)
	add_child(rehearsal)
	curtain.rehearsal = rehearsal
	curtain.waiting = false
	if not early:
		add_child(curtain)
	_mirror.set("rehearsing", true)
	curtain.tree_exited.connect(_on_uncovered)
	return curtain


# The first see-through thing of a kind the graphics card draws tears the picture
# for a frame, and the Paulista has no cables: one is drawn behind the curtain.
func _rehearse_wires() -> void:
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for corner: Vector2 in [
		Vector2(-1, -1),
		Vector2(1, -1),
		Vector2(1, 1),
		Vector2(-1, -1),
		Vector2(1, 1),
		Vector2(-1, 1)
	]:
		tool.set_normal(Vector3.RIGHT)
		tool.set_uv(Vector2(0, corner.y * 0.01))
		tool.add_vertex(Vector3(corner.x, 0, 0))
	var cable := MeshInstance3D.new()
	cable.mesh = tool.commit()
	cable.material_override = materials.all[CityMaterials.WIRES]
	cable.position = Vector3(0, 0, -4)
	camera.add_child(cable)
	var rehearsal: Node = curtain.rehearsal
	if is_instance_valid(rehearsal):
		rehearsal.tree_exited.connect(cable.queue_free)
	else:
		cable.queue_free()


func _on_uncovered() -> void:
	if is_inside_tree() and not is_covered():
		_mirror.set("rehearsing", false)
		world.set("budget_ms", BUDGET_MS)


## Whether a curtain is still up.
func is_covered() -> bool:
	return is_instance_valid(curtain) and curtain.is_inside_tree()


## Hour of the day and weather, at once.
func set_sky(new_hour: float, new_weather: String) -> void:
	hour = new_hour
	weather = new_weather
	if is_node_ready():
		apply_look()
		traffic.call("settle")


## The same, little by little: the sun walks and the rain comes or goes.
func drift_sky(new_hour: float, new_weather: String) -> void:
	hour = new_hour
	weather = new_weather
	_sky_before = _sky.duplicate()
	# Time only goes forward, past midnight too.
	_sky_before["hour"] = hour - fposmod(hour - float(_sky["hour"]), 24.0)
	_drift = 0.0


## Water on the road, 0..1. While the sky drifts, what it is turning into.
func wetness() -> float:
	return WETNESS[weather]


## What the weather leaves of the road's grip, 0..1.
func grip() -> float:
	return GRIP[weather]


func _upright(at: Transform3D) -> Transform3D:
	var back := at.basis.z
	return Transform3D(Basis(Vector3.UP, atan2(back.x, back.z)), at.origin)


func _process(delta: float) -> void:
	_road.follow(car, delta)
	if _drift < 1.0:
		_drift = minf(_drift + delta / DRIFT_S, 1.0)
		_show_sky(_blend(_sky_before, _wanted_sky(), _drift))
	if props != null and bool(traffic.call("is_open")):
		var lens: ShaderMaterial = props.get("lens")
		lens.set_shader_parameter("clock_s", traffic.call("clock"))
		lens.set_shader_parameter("late", traffic.call("is_late"))
		_stock.traffic_cars.pass_player(car.global_transform)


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
			"hour":
				hour = pair[1].to_float()


func _spawn(wanted: String) -> Transform3D:
	var spots: Array = get_node("World").call("spawns")
	var chosen: Dictionary = spots[0]
	for spot: Dictionary in spots:
		if spot["name"] == wanted:
			chosen = spot
	return Transform3D(Basis(Vector3.UP, chosen["yaw"]), chosen["position"])


# Only a car that no wheel holds can be falling: the streets themselves go down
# more than seventy metres from the Paulista.
func _physics_process(_delta: float) -> void:
	var height := car.global_position.y
	if int(car.call("wheels_in_contact")) > 0:
		_floor = height
	elif height < _floor - FALL_M:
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
			var next := 0
			while next < HOURS.size() and HOURS[next] <= hour:
				next += 1
			next %= HOURS.size()
			drift_sky(HOURS[next], weather)
			_drift = 0.9
			hud.call("notify", HOUR_NAMES[next])
		KEY_HOME:
			restart()


## Puts the car standing still at `spot`, which is on the road.
func place_car(spot: Transform3D) -> void:
	_floor = spot.origin.y
	# reset_car lifts it half a metre so that the wheels clear the ground.
	car.global_transform = spot.translated(Vector3.UP * (LIFT_M - 0.5))
	car.call("reset_car")


func return_to_road() -> void:
	place_car(world.call("nearest_road", car.global_position))


## Shows the hour and the weather as they are set, without any drift.
func apply_look() -> void:
	_drift = 1.0
	_show_sky(_wanted_sky())


func _wanted_sky() -> Dictionary:
	return {
		"hour": hour,
		"clouds": CLOUDS[weather],
		"wet": WETNESS[weather],
		"rain": 1.0 if weather == "wet" else 0.0,
		"grip": GRIP[weather],
	}


func _blend(from: Dictionary, to: Dictionary, share: float) -> Dictionary:
	var out := {}
	for key: String in to:
		out[key] = lerpf(from[key], to[key], share)
	return out


func _show_sky(sky: Dictionary) -> void:
	_sky = sky
	var wet: float = sky["wet"]
	var dark := Daylight.darkness(sky["hour"], sky["clouds"])
	var lamps := smoothstep(LAMPS_ON.x, LAMPS_ON.y, dark)
	Daylight.paint(_environment, _sun, sky["hour"], sky["clouds"], wet)
	materials.set_darkness(dark, lamps)
	materials.put(&"hour", fposmod(sky["hour"], 24.0))
	materials.set_wetness(wet)
	world.call("set_weather_grip", sky["grip"])
	_lights.set("strength", lamps)
	_beams.set("lit", dark > LAMPS_ON.x)
	_patrol.call("set_look", dark > LAMPS_ON.x, wet, sky["grip"])
	traffic.set("lights_on", dark > LAMPS_ON.x)
	traffic.set("hour", fposmod(sky["hour"], 24.0))
	_stock.traffic_cars.set_look(dark, wet)
	_stock.people.set_look(dark, wet)
	_stock.bicycles.set_look(dark)
	_meet.call("set_look", dark > LAMPS_ON.x, wet)
	var late := Daylight.is_night(sky["hour"])
	_meet.set("night", late)
	_racers.call("set_look", dark > LAMPS_ON.x, wet)
	_racers.set("night", late)
	_street_sound.set("night", late)
	Soundtrack.of(get_tree()).set("late", late)
	_rain.emitting = sky["rain"] > 0.02
	_rain.visible = _rain.emitting
	_rain.amount_ratio = sky["rain"]
	_splashes.emitting = _rain.emitting
	_splashes.visible = _rain.emitting
	_splashes.amount_ratio = sky["rain"]
	materials.put_road(&"drops", sky["rain"])
	_mirror.set("wetness", wet)
	_rain_sound.set("rain", sky["rain"])
	if props != null:
		(props.get("glass") as ShaderMaterial).set_shader_parameter("power", 9.0 * lamps)
		(props.get("paper") as ShaderMaterial).set_shader_parameter("power", 3.2 * lamps)
	var body := car.get_node("Body")
	body.set("running_lights", dark > LAMPS_ON.x)
	body.call("set_weather", wet, 0.12)
