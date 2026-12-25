# What flies off the car in a crash: sparks from metal that scrapes and chips of
# paint, plastic and glass, which bounce and lie on the road for a while. The
# script only writes where and how each one leaves; debris.gdshader works out the
# whole flight, so a hundred of them cost nothing between one blow and the next.
extends Node3D

const SHADER := preload("res://feedback/debris.gdshader")
## The oldest gives its place to the next.
const ROOM := 768
const SPARK := 0.0
const PAINT := 1.0
const PLASTIC := 2.0
const GLASS := 3.0
const LENS := 4.0
## Speed a blow has to take from the car to break something off, m/s.
const CHIPS_FROM := 1.6
const MOST_CHIPS := 56
## Metal starts to spark when it slides by this fast, m/s.
const SPARKS_FROM := 3.0
const MOST_SPARKS := 110
## Steps without touching anything that end a scrape.
const FRESH_STEPS := 20
## The whole life of each, s.
const SPARK_LIFE := Vector2(0.22, 0.95)
const CHIP_LIFE := Vector2(9.0, 16.0)
## From here to the ends of the car there are lamps to break, m.
const LAMPS := 1.55

@export var car_path: NodePath

var _car: RigidBody3D
var _pieces := MultiMesh.new()
var _skin := ShaderMaterial.new()
var _next := 0
var _now := 0.0
var _until := 0.0
var _scraped := -1000
var _thrown := {"sparks": 0, "chips": 0}


func _ready() -> void:
	set_process(false)
	_car = get_node_or_null(car_path) as RigidBody3D
	if _car == null or not _car.has_signal("struck"):
		return
	_car.connect("struck", _on_struck)
	_skin.shader = SHADER
	_pieces.transform_format = MultiMesh.TRANSFORM_3D
	_pieces.use_colors = true
	_pieces.use_custom_data = true
	_pieces.mesh = _sheet()
	_pieces.instance_count = ROOM
	_forget()
	var node := MultiMeshInstance3D.new()
	node.multimesh = _pieces
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	# The places are of the world, and the shader moves them.
	node.top_level = true
	node.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	node.custom_aabb = AABB(Vector3.ONE * -1e5, Vector3.ONE * 2e5)
	add_child(node)


func _process(delta: float) -> void:
	_now += delta
	if _now > _until:
		# Small numbers keep the clock of the shader sharp.
		_now = 0.0
		_until = 0.0
		_forget()
		set_process(false)
	_skin.set_shader_parameter("now", _now)


## How many flew so far, for tests.
func thrown() -> Dictionary:
	return _thrown


func _on_struck(at: Vector3, push: Vector3, speed: float, slide: float) -> void:
	var sparks := minf(speed * 9.0, MOST_SPARKS) if speed > CHIPS_FROM else 0.0
	if slide > SPARKS_FROM:
		# A shower at the first touch, then a trickle for as long as it scrapes.
		var fresh := Engine.get_physics_frames() - _scraped > FRESH_STEPS
		sparks += minf((slide - SPARKS_FROM) * (4.5 if fresh else 0.5), MOST_SPARKS)
		_scraped = Engine.get_physics_frames()
	var chips := clampf((speed - CHIPS_FROM) * 6.0, 0.0, MOST_CHIPS)
	var count := int(sparks + randf())
	if count + int(chips) == 0:
		return
	var road := _road_under(at)
	# What breaks off still has the speed the car just lost.
	var going := _car.linear_velocity - push * speed * 0.7
	for _i in count:
		# They leave from between two bodies: the only way out is up and along.
		var way := going * randf_range(0.35, 1.05) + push * randf_range(0.3, 3.0)
		way += _any_way() * randf_range(0.5, 4.5) + Vector3.UP * randf_range(0.4, 6.0)
		way = _off(way, push, 0.75)
		var life := lerpf(SPARK_LIFE.x, SPARK_LIFE.y, pow(randf(), 2.0))
		_throw(
			at + Vector3.UP * randf_range(0.0, 0.35),
			way,
			road,
			life,
			randf_range(0.6, 1.3),
			SPARK,
			Color.WHITE
		)
	_thrown["sparks"] += count
	var by_lamps := absf(_car.to_local(at).z) > LAMPS
	for _i in int(chips):
		var way := going * randf_range(0.1, 0.55) + push * randf_range(0.5, 3.5)
		way += _any_way() * randf_range(0.3, 2.4) + Vector3.UP * randf_range(0.5, 3.4)
		way = _off(way, push, 0.42)
		var kind := _pick(by_lamps)
		var size := randf_range(0.012, 0.03) if kind == GLASS else randf_range(0.015, 0.06)
		var life := randf_range(CHIP_LIFE.x, CHIP_LIFE.y)
		_throw(at + _any_way() * 0.35 + Vector3.UP * 0.25, way, road, life, size, kind, _tint(kind))
	_thrown["chips"] += int(chips)


func _throw(
	at: Vector3, way: Vector3, road: Plane, life: float, size: float, kind: float, tint: Color
) -> void:
	# The columns are numbers for the shader, not a place: speed, the road below
	# (how high above it, and how it leans) and the hours of birth and death.
	var below := maxf(road.distance_to(at) / maxf(road.normal.y, 0.2), 0.02)
	var lean := Vector2(-road.normal.x, -road.normal.z) / maxf(road.normal.y, 0.2)
	var basis_of := Basis(way, Vector3(below, lean.x, lean.y), Vector3(_now, life, size))
	_pieces.set_instance_transform(_next, Transform3D(basis_of, at))
	_pieces.set_instance_color(_next, tint)
	_pieces.set_instance_custom_data(_next, Color(kind, randf(), randf(), 0.0))
	_next = (_next + 1) % ROOM
	_until = maxf(_until, _now + life)
	set_process(true)


# Nothing goes through what the car hit: it comes back with part of the speed and
# spills to the sides with the rest.
func _off(way: Vector3, push: Vector3, spill: float) -> Vector3:
	var into := -way.dot(push)
	if into <= 0.0:
		return way
	return way + push * into * randf_range(1.05, 1.4) + _any_way() * into * spill


func _pick(by_lamps: bool) -> float:
	var luck := randf()
	if by_lamps:
		return (
			GLASS if luck < 0.5 else (LENS if luck < 0.62 else (PLASTIC if luck < 0.85 else PAINT))
		)
	return PAINT if luck < 0.6 else PLASTIC


func _tint(kind: float) -> Color:
	if kind == PAINT:
		var body := _car.get_node_or_null("Body")
		var paint: Variant = body.get("color") if body != null else null
		return paint if paint is Color else Color("df4225")
	if kind == LENS:
		return Color(0.9, 0.35, 0.03) if randf() < 0.5 else Color(0.8, 0.03, 0.02)
	return Color(0.05, 0.05, 0.055) if kind == PLASTIC else Color(0.75, 0.85, 0.88)


# The ground where the pieces will fall, or the plane the car stands on.
func _road_under(at: Vector3) -> Plane:
	var from := at + Vector3.UP * 0.3
	var query := PhysicsRayQueryParameters3D.create(from, from + Vector3.DOWN * 6.0, 1)
	query.exclude = [_car.get_rid()]
	var hit := _car.get_world_3d().direct_space_state.intersect_ray(query)
	if hit.is_empty() or (hit["normal"] as Vector3).y < 0.5:
		return Plane(_car.global_basis.y, _car.global_position)
	return Plane(hit["normal"], hit["position"])


func _any_way() -> Vector3:
	return Vector3(randfn(0.0, 1.0), randfn(0.0, 1.0), randfn(0.0, 1.0)).normalized()


# Whoever is born long after the end of time is not drawn.
func _forget() -> void:
	for i in ROOM:
		_pieces.set_instance_transform(
			i, Transform3D(Basis(Vector3.ZERO, Vector3.ZERO, Vector3(1e9, 0, 0)), Vector3.ZERO)
		)


func _sheet() -> Mesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		tool.set_normal(Vector3.UP)
		tool.set_uv(corner)
		tool.add_vertex(Vector3(corner.x - 0.5, 0.0, corner.y - 0.5))
	tool.set_material(_skin)
	return tool.commit()
