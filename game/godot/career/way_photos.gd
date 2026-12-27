# The maps on the cards of the pager: the streets north up, the drive to where the offer
# starts and the one it pays for. Each one is drawn once, a few frames apart, so that
# opening the pager never stutters.
extends Node

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://career/career_texts.gd")
const StreetMesh := preload("res://hud/map/street_mesh.gd")
const STREETS := preload("res://hud/map/streets.gdshader")
const SIZE := Vector2i(720, 454)
## Where both ways fit: the name of the card covers the foot of the picture, and a card at
## rest shows only the middle of it.
const ROOM := Rect2(200, 44, 320, 172)
## Frame pixels per metre: never closer than this.
const CLOSEST := 0.9
const WAY_PIXELS := 9.0
const APART := 2
const GROUND := Color("12161c")
const MAIN_STREET := Color("4a586b")
const SIDE_STREET := Color("313c4a")
const BLOCK := Color("1a1e25")

var _streets: Mesh
var _views: Array[SubViewport] = []
## What is still to be drawn: `[view, read, car, tone]`.
var _waiting: Array[Array] = []
var _used := 0
var _count := 0


## `streets` is the mesh of the driving map.
func set_streets(streets: Mesh) -> void:
	_streets = streets


## Every picture goes back to be drawn again.
func clear() -> void:
	_waiting.clear()
	_used = 0


## A picture that fills in by itself. `read` returns `{approach, way}` in world metres,
## either of them empty; it runs right before the drawing, because finding a way takes a
## while.
func shoot(read: Callable, car: Node3D, tone: Color) -> Texture2D:
	if _used == _views.size():
		_views.append(_new_view())
	var view := _views[_used]
	_used += 1
	_waiting.append([view, read, car, tone])
	return view.get_texture()


## Pictures still to be drawn.
func waiting() -> int:
	return _waiting.size()


func _process(_delta: float) -> void:
	_count += 1
	if _waiting.is_empty() or _count % APART != 0:
		return
	var next: Array = _waiting.pop_front()
	var view: SubViewport = next[0]
	for old in view.get_children():
		view.remove_child(old)
		old.queue_free()
	_draw(view, (next[1] as Callable).call(), next[2], next[3])
	view.render_target_update_mode = SubViewport.UPDATE_ONCE


func _new_view() -> SubViewport:
	var view := SubViewport.new()
	view.size = SIZE
	view.disable_3d = true
	view.gui_disable_input = true
	view.msaa_2d = Viewport.MSAA_4X
	view.render_target_update_mode = SubViewport.UPDATE_DISABLED
	add_child(view)
	return view


func _draw(view: SubViewport, ways: Dictionary, car: Node3D, tone: Color) -> void:
	var ground := ColorRect.new()
	ground.color = GROUND
	ground.size = SIZE
	view.add_child(ground)
	var none := PackedVector3Array()
	var approach := _flat(ways.get("approach", none))
	var way := _flat(ways.get("way", none))
	var at := Vector2(car.global_position.x, car.global_position.z)
	var box := Rect2(at, Vector2.ZERO)
	for point in approach + way:
		box = box.expand(point)
	var fit := minf(ROOM.size.x / maxf(box.size.x, 1.0), ROOM.size.y / maxf(box.size.y, 1.0))
	fit = minf(fit, CLOSEST)
	var middle := box.get_center()
	_add_mesh(view, _streets, middle, fit)
	for line: Array in [[approach, Vao.SOFT, 0.6], [way, tone, 1.0]]:
		if (line[0] as PackedVector2Array).size() < 2:
			continue
		var share: float = line[2] / fit
		var mesh := StreetMesh.build_way(line[0], WAY_PIXELS * share, 14.0 * share)
		_add_mesh(view, mesh, middle, fit, line[1])
	var ahead := -car.global_basis.z
	var place := ROOM.get_center() + (at - middle) * fit
	var heading := Vector2(ahead.x, ahead.z).normalized()
	Vao.layer(view, _paint_car.bind(place, heading))


static func _flat(line: PackedVector3Array) -> PackedVector2Array:
	var flat := PackedVector2Array()
	for point in line:
		flat.append(Vector2(point.x, point.z))
	return flat


func _add_mesh(
	view: SubViewport, mesh: Mesh, middle: Vector2, fit: float, tone := MAIN_STREET
) -> void:
	var material := ShaderMaterial.new()
	material.shader = STREETS
	material.set_shader_parameter("style", 1)
	material.set_shader_parameter("center", ROOM.get_center())
	# The whole picture and more: the card does the cropping.
	material.set_shader_parameter("box", Vector4(-200, -10, SIZE.x + 400, SIZE.y + 20))
	material.set_shader_parameter("car", middle)
	material.set_shader_parameter("scale", fit)
	material.set_shader_parameter("main_color", tone)
	material.set_shader_parameter("side_color", SIDE_STREET)
	material.set_shader_parameter("block_color", BLOCK)
	var piece := MeshInstance2D.new()
	piece.mesh = mesh
	piece.material = material
	view.add_child(piece)
	RenderingServer.canvas_item_set_custom_rect(
		piece.get_canvas_item(), true, Rect2(Vector2.ZERO, SIZE)
	)


func _paint_car(on: Control, at: Vector2, heading: Vector2) -> void:
	var side := heading.orthogonal()
	var arrow := PackedVector2Array(
		[at + heading * 22.0, at - heading * 15.0 + side * 14.0, at - heading * 15.0 - side * 14.0]
	)
	var outline := arrow.duplicate()
	outline.append(arrow[0])
	outline.append(arrow[1])
	on.draw_polyline(outline, Vao.NIGHT, 7.0, true)
	Vao.fill(on, arrow, Vao.INK)
	# On the side where the ways do not go.
	var is_left := at.x <= ROOM.get_center().x
	var beside := at + Vector2(-26.0 if is_left else 26.0, 9.0)
	var align := HORIZONTAL_ALIGNMENT_RIGHT if is_left else HORIZONTAL_ALIGNMENT_LEFT
	Vao.text(on, Texts.YOU, beside, 24, Vao.INK, align, 1.0)
