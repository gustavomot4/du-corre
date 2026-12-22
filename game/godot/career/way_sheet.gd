# The map of an offer: the streets north up, the drive to where it starts and
# the one it pays for, framed to show both.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://career/career_texts.gd")
const StreetMesh := preload("res://hud/map/street_mesh.gd")
const STREETS := preload("res://hud/map/streets.gdshader")
const AT := Vector2(1010, 236)
const SIZE := Vector2(814, 560)
## Room around the ways, in frame pixels.
const EDGE := 90.0
const CLOSEST := 0.9
const WAY_PIXELS := 7.0

var _back: Control
var _front: Control
var _roads: MeshInstance2D
var _approach: MeshInstance2D
var _way: MeshInstance2D
var _middle := Vector2.ZERO
var _scale := 0.5
var _car := Vector2.ZERO
var _heading := Vector2.UP


func _ready() -> void:
	size = Vao.FRAME
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_back = Vao.layer(self, _paint_back)
	_roads = _layer(Color("4a586b"), Color("313c4a"))
	_approach = _layer(Vao.SOFT, Vao.SOFT)
	_way = _layer(Vao.PRIMARY, Vao.PRIMARY)
	_front = Vao.layer(self, _paint_front)


## `streets` is the mesh of the driving map.
func set_streets(streets: Mesh) -> void:
	_roads.mesh = streets


## Both lines in world metres; either may be empty.
func present(
	approach: PackedVector3Array, way: PackedVector3Array, car: Node3D, tone: Color
) -> void:
	_car = Vector2(car.global_position.x, car.global_position.z)
	var ahead := -car.global_basis.z
	_heading = Vector2(ahead.x, ahead.z).normalized()
	var box := Rect2(_car, Vector2.ZERO)
	for line: PackedVector3Array in [approach, way]:
		for p in line:
			box = box.expand(Vector2(p.x, p.z))
	_middle = box.get_center()
	var room := SIZE - Vector2(EDGE, EDGE) * 2.0 - Vector2(SIZE.y * Vao.SLANT, 0)
	_scale = minf(room.x / maxf(box.size.x, 1.0), room.y / maxf(box.size.y, 1.0))
	_scale = minf(_scale, CLOSEST)
	_draw_way(_approach, approach, Color(Vao.INK, 0.62), 0.6)
	_draw_way(_way, way, tone, 1.0)
	for piece: MeshInstance2D in [_roads, _approach, _way]:
		var material := piece.material as ShaderMaterial
		material.set_shader_parameter("car", _middle)
		material.set_shader_parameter("scale", _scale)
	_front.queue_redraw()


func _draw_way(piece: MeshInstance2D, line: PackedVector3Array, tone: Color, share: float) -> void:
	piece.visible = line.size() > 1
	if not piece.visible:
		return
	var flat := PackedVector2Array()
	for p in line:
		flat.append(Vector2(p.x, p.z))
	var wide := WAY_PIXELS * share / _scale
	piece.mesh = StreetMesh.build_way(flat, wide, 11.0 * share / _scale)
	(piece.material as ShaderMaterial).set_shader_parameter("main_color", tone)


func _layer(main: Color, side: Color) -> MeshInstance2D:
	var material := ShaderMaterial.new()
	material.shader = STREETS
	material.set_shader_parameter("style", 1)
	material.set_shader_parameter("center", AT + SIZE * 0.5)
	# The box leans, so its top edge starts further right.
	material.set_shader_parameter(
		"box", Vector4(AT.x + SIZE.y * Vao.SLANT, AT.y, SIZE.x - SIZE.y * Vao.SLANT, SIZE.y)
	)
	material.set_shader_parameter("main_color", main)
	material.set_shader_parameter("side_color", side)
	material.set_shader_parameter("block_color", Color("1a1e25"))
	var piece := MeshInstance2D.new()
	piece.material = material
	add_child(piece)
	RenderingServer.canvas_item_set_custom_rect(
		piece.get_canvas_item(), true, Rect2(Vector2.ZERO, Vao.FRAME)
	)
	return piece


func _paint_back(on: Control) -> void:
	Vao.plate(on, AT, SIZE, Color("12161c", 0.96))


func _paint_front(on: Control) -> void:
	var at := AT + SIZE * 0.5 + (_car - _middle) * _scale
	var side := _heading.orthogonal()
	var arrow := PackedVector2Array(
		[
			at + _heading * 20.0,
			at - _heading * 14.0 + side * 13.0,
			at - _heading * 14.0 - side * 13.0
		]
	)
	var outline := arrow.duplicate()
	outline.append(arrow[0])
	outline.append(arrow[1])
	on.draw_polyline(outline, Vao.NIGHT, 6.0, true)
	Vao.fill(on, arrow, Vao.INK)
	var under := at + Vector2(0, 44)
	Vao.text(on, Texts.YOU, under, 24, Vao.INK, HORIZONTAL_ALIGNMENT_CENTER, 1.0)
