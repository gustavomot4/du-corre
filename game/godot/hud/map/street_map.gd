# Minimap in three looks: a cup pod, the slanted Lâmina box, or streets laid
# on the ground. Shows only streets the current track really has.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const StreetMesh := preload("res://hud/map/street_mesh.gd")
const STREETS := preload("res://hud/map/streets.gdshader")
const POD := preload("res://hud/gauges/pod.gdshader")
const POD_CENTER := Vector2(264, 858)
const POD_RADIUS := 168.0
const POD_RIM := 14.0
const BOX_ORIGIN := Vector2(146, 996)
const BOX_SIZE := Vector2(330, 236)
const WAY_WIDTH_M := 9.0
const WAY_END_M := 11.0
const GROUND_CAR := Vector2(296, 912)
## Police cars: size on the map, m, and how far from the player one can be drawn;
## further away it waits at the edge.
const DOT_M := 10.0
const DOT_REACH_M := 92.0
const RING_M := 7.0
const RING_STEPS := 40
## The name shows while the car is on the street or just beside it.
const NAME_REACH_M := 5.0

var style := "cup"
## Frame pixels to rise so the gauge below stays clear.
var lift := 0.0

## Finds the street's name when the map is too big to search from here.
var finder := Callable()

var _streets: Array = []
var _roads: MeshInstance2D
var _material: ShaderMaterial
var _way: MeshInstance2D
var _way_material: ShaderMaterial
var _overlay: Control
var _name := ""
var _police: Array[Node3D] = []
var _dots: Array[MeshInstance2D] = []
var _ring: MeshInstance2D
var _ring_radius := 0.0


func setup(id: String, streets: Array, blocks: Array, raise: float) -> void:
	style = id
	lift = raise
	_streets = streets
	for child in get_children():
		child.queue_free()
	if style == "cup":
		_add_pod(false)
	else:
		Vao.layer(self, _paint_back)
	_material = ShaderMaterial.new()
	_material.shader = STREETS
	_apply_look()
	_roads = MeshInstance2D.new()
	_roads.mesh = StreetMesh.build(streets, blocks)
	_roads.material = _material
	add_child(_roads)
	_way_material = _material.duplicate()
	_way = MeshInstance2D.new()
	_way.material = _way_material
	add_child(_way)
	_dots.clear()
	_police.clear()
	_ring_radius = 0.0
	_ring = _add_mark(Color(Vao.PRIMARY, 0.75))
	# The meshes are placed by their shader, so their own bounds say nothing.
	for piece: MeshInstance2D in [_roads, _way, _ring]:
		_never_cull(piece)
	_overlay = Vao.layer(self, _paint_overlay)
	if style == "cup":
		_add_pod(true)


## Draws a way over the streets, in world metres, or none without points.
func show_way(points: PackedVector2Array, color: Color) -> void:
	_way.visible = points.size() > 1
	if _way.visible:
		_way.mesh = StreetMesh.build_way(points, WAY_WIDTH_M, WAY_END_M)
		_way_material.set_shader_parameter("main_color", color)


## Police cars, and the circle where they are looking, in world metres; no
## circle without a radius.
func show_police(cars: Array, center: Vector2, radius: float) -> void:
	_police.assign(cars)
	while _dots.size() < cars.size():
		var dot := _add_mark(Vao.DANGER)
		dot.mesh = StreetMesh.build_way([Vector2.ZERO, Vector2(0.1, 0)], 0.1, DOT_M)
		_never_cull(dot)
		_dots.append(dot)
	_ring.visible = radius > 0.0
	if not _ring.visible or absf(radius - _ring_radius) < 1.0:
		return
	_ring_radius = radius
	var line := PackedVector2Array()
	for i in RING_STEPS + 1:
		line.append(center + Vector2.from_angle(TAU * i / RING_STEPS) * radius)
	_ring.mesh = StreetMesh.build_way(line, RING_M, RING_M * 0.5)


func _add_mark(color: Color) -> MeshInstance2D:
	var mark := MeshInstance2D.new()
	mark.material = _material.duplicate()
	(mark.material as ShaderMaterial).set_shader_parameter("main_color", color)
	mark.visible = false
	add_child(mark)
	# Under the arrow of the player and the glass.
	move_child(mark, _way.get_index() + 1)
	return mark


func _never_cull(piece: MeshInstance2D) -> void:
	RenderingServer.canvas_item_set_custom_rect(
		piece.get_canvas_item(), true, Rect2(Vector2.ZERO, Vao.FRAME)
	)


## The streets as they are drawn here, for bigger maps.
func streets_mesh() -> Mesh:
	return _roads.mesh


func follow(car: Node3D) -> void:
	if _material == null:
		return
	var pose := car.get_global_transform_interpolated()
	var at := Vector2(pose.origin.x, pose.origin.z)
	var ahead := -pose.basis.z
	var yaw := atan2(-ahead.x, -ahead.z)
	for material: ShaderMaterial in [_material, _way_material, _ring.material]:
		material.set_shader_parameter("car", at)
		material.set_shader_parameter("yaw", yaw)
	for i in _dots.size():
		_dots[i].visible = i < _police.size() and is_instance_valid(_police[i])
		if _dots[i].visible:
			var place := _police[i].get_global_transform_interpolated().origin
			var gap := (Vector2(place.x, place.z) - at).limit_length(DOT_REACH_M)
			var material := _dots[i].material as ShaderMaterial
			material.set_shader_parameter("car", -gap)
			material.set_shader_parameter("yaw", yaw)
	var street := street_at(at)
	if street != _name:
		_name = street
		_overlay.queue_redraw()


## Name of the street under a point, or empty when there is none.
func street_at(at: Vector2) -> String:
	if finder.is_valid():
		return finder.call(at)
	var best := ""
	var closest := INF
	for street: Dictionary in _streets:
		var title := String(street.get("name", ""))
		if title.is_empty():
			continue
		var points: PackedVector2Array = street["points"]
		var reach := float(street["width"]) * 0.5 + NAME_REACH_M
		for i in points.size() - 1:
			var near := Geometry2D.get_closest_point_to_segment(at, points[i], points[i + 1])
			var away := near.distance_to(at)
			if away <= reach and away < closest:
				closest = away
				best = title
	return best


func _car_at() -> Vector2:
	match style:
		"cup":
			return POD_CENTER + Vector2(0, 42 - lift)
		"blade":
			return BOX_ORIGIN + Vector2(BOX_SIZE.x * 0.5 + 17, -BOX_SIZE.y * 0.36 - lift)
	return GROUND_CAR + Vector2(0, 0.0 if lift > 0.0 else 44.0)


func _apply_look() -> void:
	_material.set_shader_parameter("center", _car_at())
	match style:
		"cup":
			_material.set_shader_parameter("style", 0)
			_material.set_shader_parameter("radius", POD_RADIUS - POD_RIM - 1.0)
			var at := POD_CENTER - Vector2(0, lift)
			_material.set_shader_parameter("box", Vector4(at.x, at.y, 0, 0))
			_look("7a899e", "4d5a6b", "2a3441")
		"blade":
			_material.set_shader_parameter("style", 1)
			var at := BOX_ORIGIN - Vector2(0, BOX_SIZE.y + lift)
			# The box leans, so its top edge starts further right.
			var top := Vector2(at.x + BOX_SIZE.y * Vao.SLANT, at.y)
			_material.set_shader_parameter("box", Vector4(top.x, top.y, BOX_SIZE.x, BOX_SIZE.y))
			_look("8492a6", "5a6779", "323d4b")
		_:
			_material.set_shader_parameter("style", 2)
			_look("c3cddb", "8996a8", "3a4452", 0.55)


func _look(main: String, side: String, block: String, block_alpha := 1.0) -> void:
	_material.set_shader_parameter("main_color", Color(main))
	_material.set_shader_parameter("side_color", Color(side))
	_material.set_shader_parameter("block_color", Color(block, block_alpha))


func _add_pod(glass: bool) -> void:
	var at := POD_CENTER - Vector2(0, lift)
	var material := Vao.disc(self, POD, at, POD_RADIUS if glass else POD_RADIUS + 64.0)
	material.set_shader_parameter("radius", POD_RADIUS)
	material.set_shader_parameter("rim", POD_RIM)
	material.set_shader_parameter("glass", glass)


func _paint_back(on: Control) -> void:
	if style == "blade":
		Vao.glow(on, Rect2(-210, 640 - lift, 1040, 800), Color(Vao.SHADE, 0.6))
		var origin := BOX_ORIGIN - Vector2(0, lift)
		on.draw_set_transform_matrix(Transform2D(Vector2(1, 0), Vector2(-Vao.SLANT, 1), origin))
		var shape := PackedVector2Array(
			[
				Vector2.ZERO,
				Vector2(0, -BOX_SIZE.y),
				Vector2(BOX_SIZE.x, -BOX_SIZE.y),
				Vector2(BOX_SIZE.x, 0)
			]
		)
		Vao.fill(on, shape, Color("151b23", 0.94))
	else:
		var at := _car_at()
		Vao.glow(on, Rect2(at.x - 330, at.y - 290, 660, 470), Color(Vao.SHADE, 0.85))


func _paint_overlay(on: Control) -> void:
	var at := _car_at()
	var center := HORIZONTAL_ALIGNMENT_CENTER
	var size := 23.0
	var arrow := PackedVector2Array(
		[
			at + Vector2(0, -size),
			at + Vector2(size * 0.72, size * 0.8),
			at + Vector2(0, size * 0.42),
			at + Vector2(-size * 0.72, size * 0.8)
		]
	)
	var outline := arrow.duplicate()
	outline.append(arrow[0])
	outline.append(arrow[1])
	on.draw_polyline(outline, Vao.NIGHT, 7.0, true)
	# Concave, so it is painted as its two halves.
	for half: Array in [[0, 1, 2], [0, 2, 3]]:
		Vao.fill(on, PackedVector2Array([arrow[half[0]], arrow[half[1]], arrow[half[2]]]), Vao.INK)
	if _name.is_empty():
		return
	match style:
		"cup":
			var pod := POD_CENTER - Vector2(0, lift)
			_paint_name_strip(on, pod)
			Vao.text(on, _name, pod + Vector2(0, 120), 33, Vao.INK, center)
		"blade":
			var under := BOX_ORIGIN + Vector2(-6, 30 - lift)
			Vao.text(on, _name, under, 33, Vao.INK, HORIZONTAL_ALIGNMENT_LEFT, 0.9)
		_:
			var below := Vector2(96, 1046) if lift > 0.0 else Vector2(at.x, at.y + 82)
			var side := HORIZONTAL_ALIGNMENT_LEFT if lift > 0.0 else center
			Vao.text(on, _name, below, 33, Vao.INK, side, 0.9)


## Dark lower segment of the pod, behind the street name.
func _paint_name_strip(on: Control, pod: Vector2) -> void:
	var inner := POD_RADIUS - POD_RIM - 1.0
	var from := asin(88.0 / inner)
	var shape := PackedVector2Array()
	for i in 33:
		shape.append(pod + Vector2.from_angle(lerpf(from, PI - from, i / 32.0)) * inner)
	on.draw_colored_polygon(shape, Color("06080b", 0.92))
