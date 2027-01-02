# One city for the whole field. Only DcWorld comes to the race: no civilian
# traffic, parked cars, career, police or second set of driving controls.
extends Node3D

const City := preload("res://world/city.gd")
const CityMaterials := preload("res://world/city_materials.gd")
const CityStock := preload("res://world/city_stock.gd")
const PropMeshes := preload("res://world/prop_meshes.gd")
const Daylight := preload("res://world/daylight.gd")
const Debris := preload("res://world/debris.gd")
const CarBeams := preload("res://world/car_beams.gd")

const HOURS := {
	"se": 18.65,
	"paulista": 21.5,
	"brasilandia": 17.5,
	"itaquera": 20.0,
	"liberdade": 19.5,
	"luz": 5.75,
}

var _world: Node3D
var _materials: CityMaterials
var _stock: CityStock
var _grid: Vector3
var _lit := false
var _wet := 0.0


func _begin(folder: String, points: PackedVector3Array) -> void:
	# Centre the first blocks on the front car, not the line. In Itaquera the
	# next row is on the other side of a block seam just behind this car.
	_grid = points[0]
	for i in range(points.size() - 1, -1, -1):
		if points[i].distance_to(points[0]) >= 6.0:
			_grid = points[0].move_toward(points[i], 6.0)
			break
	_world = ClassDB.instantiate(&"DcWorld") as Node3D
	_world.name = "World"
	_world.set("folder", folder)
	_world.call("begin")
	CityStock.begin()
	_materials = CityMaterials.new()
	add_child(_world)


## Called outside the tree by SceneOpening, so the film can keep playing.
func warm_up(course: Dictionary, budget_ms: float) -> bool:
	if _world == null:
		_begin(course.folder, course.points)
	if _stock == null:
		if not _materials.make_next() or not CityStock.is_ready() or not _world.call("is_read"):
			return false
		if not _world.call("is_open"):
			return true
		_furnish(course.id)
		return false
	return bool(_world.call("load_some", _grid, budget_ms)) and _stock.has_sheets()


func build(folder: String, points: PackedVector3Array, id := "") -> bool:
	if points.is_empty() or not FileAccess.file_exists(folder.path_join("world.toml")):
		return false
	if _world == null:
		_begin(folder, points)
	if not _world.call("is_open"):
		return false
	if _stock == null:
		_furnish(id)
	_world.call("load_around", _grid)
	return bool(_world.call("has_ground", _grid))


func _furnish(id: String) -> void:
	while not _materials.make_next():
		pass
	_stock = CityStock.take() as CityStock
	for key in City.STREET_MATERIALS:
		_materials.adopt(_stock.props.get(key))
	_materials.finish()
	_materials.put(&"shop_table", ImageTexture.create_from_image(DcShops.table()))
	_stock.draw_sheets(Engine.get_main_loop(), _world.call("sign_texts"))
	for uniform in _stock.sheets:
		_materials.put(uniform, _stock.sheets[uniform])
	_stock.sheet_drawn.connect(_materials.put)
	_world.set("materials", _materials.all)
	_world.set("prop_meshes", _stock.things)
	_world.set("prop_variants", PropMeshes.VARIANTS)
	_light(_stock.props, id)
	var debris := Debris.new()
	debris.world_path = ^"../World"
	add_child(debris)


func _light(props: PropMeshes, id: String) -> void:
	var sun := DirectionalLight3D.new()
	sun.name = "Sun"
	sun.shadow_enabled = true
	add_child(sun)
	var sky_material := ShaderMaterial.new()
	sky_material.shader = preload("res://world/sky.gdshader")
	var air := Environment.new()
	air.sky = Sky.new()
	air.sky.sky_material = sky_material
	air.background_mode = Environment.BG_SKY
	air.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	air.tonemap_mode = Environment.TONE_MAPPER_ACES
	air.fog_enabled = true
	air.glow_enabled = true
	air.glow_hdr_threshold = 1.14
	air.adjustment_enabled = true
	var environment := WorldEnvironment.new()
	environment.name = "WorldEnvironment"
	environment.environment = air
	add_child(environment)
	var hour: float = HOURS.get(id, 18.65)
	var weather := "dry" if id == "brasilandia" else "damp"
	var clouds: float = City.CLOUDS[weather]
	_wet = City.WETNESS[weather]
	var dark := Daylight.darkness(hour, clouds)
	_lit = dark > City.LAMPS_ON.x
	var lamps := smoothstep(City.LAMPS_ON.x, City.LAMPS_ON.y, dark)
	Daylight.paint(air, sun, hour, clouds, _wet)
	_materials.set_darkness(dark, lamps)
	_materials.set_wetness(_wet)
	_materials.put(&"hour", hour)
	# Each view needs light right up to its camera. There is no single
	# StreetLights pool taking over from the lamp map in a shared world.
	_materials.put_road(&"lamp_fade", Vector2(-1.0, 0.0))
	props.glass.set_shader_parameter("power", 9.0 * lamps)
	props.paper.set_shader_parameter("power", 3.2 * lamps)
	_world.set("grip", City.GRIP[weather])


## Race restart and recovery can both jump past the streaming radius.
func ensure_ground(at: Vector3) -> void:
	if not bool(_world.call("has_ground", at)):
		_world.call("load_around", at)


## Give the bridge the new field when somebody joins, leaves or changes car.
## It streams around all the cars together, even when a rival is a lap behind.
func set_cars(cars: Array) -> void:
	_world.call("follow", null)
	ensure_ground(_grid)
	for car: RigidBody3D in cars:
		_world.call("follow_too", car)
		if car.has_meta(&"urban_racer"):
			continue
		car.set_meta(&"urban_racer", true)
		_world.call("strikes", car)
		var body := car.get_node("Body")
		body.set("running_lights", _lit)
		body.call("set_weather", _wet, 0.12)
		if _lit:
			# The projected lights belong to this car. The single-beam road
			# uniform of free roam would make all the cars overwrite each other.
			var beams := CarBeams.new()
			beams.car_path = ^".."
			beams.top_level = true
			car.add_child(beams)
