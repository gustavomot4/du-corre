# Draws the faces of the traffic signs into one texture, once, in the order of
# dc_world::Face. Each fills its square cell; road_sign.gdshader cuts the plate to
# its outline, so the colour of the rim goes all the way out.
extends SubViewport

signal drawn(texture: Texture2D)

const Vao := preload("res://shared/ui/vao.gd")
const CELL := 256.0
const COLUMNS := 4
const ROWS := 3
const RED := Color("b80d0d")
const WHITE := Color("edede6")
const YELLOW := Color("f2b40f")
const INK := Color("15161a")
const LIMITS := ["30", "40", "50", "60"]

var _canvas := Node2D.new()
var _font := FontVariation.new()
## Of the cell being drawn, in pixels.
var _middle := Vector2.ZERO


func _init() -> void:
	add_child(_canvas)
	size = Vector2i(int(CELL) * COLUMNS, int(CELL) * ROWS)
	transparent_bg = false
	disable_3d = true
	render_target_update_mode = SubViewport.UPDATE_ONCE
	_font.base_font = Vao.body()
	var tags := TextServerManager.get_primary_interface()
	_font.variation_opentype = {tags.name_to_tag("wght"): 800, tags.name_to_tag("wdth"): 80}


func _ready() -> void:
	_canvas.draw.connect(_draw_all)
	if DisplayServer.get_name() == "headless":
		return
	await RenderingServer.frame_post_draw
	var image := get_texture().get_image()
	if image != null:
		image.convert(Image.FORMAT_RGB8)
		image.generate_mipmaps()
		drawn.emit(ImageTexture.create_from_image(image))
	queue_free()


func _draw_all() -> void:
	var faces: Array[Callable] = [_stop, _give_way, _no_entry, _no_parking]
	for limit: String in LIMITS:
		faces.append(_limit.bind(limit))
	faces.append_array([_one_way, _pedestrians, _school])
	for i in faces.size():
		_middle = (Vector2(i % COLUMNS, i / COLUMNS) + Vector2(0.5, 0.5)) * CELL
		faces[i].call()


# Points from -1 to 1 over the cell, y up, as the shader has them.
func _at(x: float, y: float) -> Vector2:
	return _middle + Vector2(x, -y) * CELL * 0.5


func _shape(points: Array[Vector2], color: Color) -> void:
	var placed := PackedVector2Array()
	for p in points:
		placed.append(_at(p.x, p.y))
	_canvas.draw_colored_polygon(placed, color)


func _fill(color: Color) -> void:
	_canvas.draw_rect(Rect2(_at(-1, 1), Vector2(CELL, CELL)), color)


func _line(a: Vector2, b: Vector2, wide: float, color := INK) -> void:
	_canvas.draw_line(_at(a.x, a.y), _at(b.x, b.y), color, wide * CELL * 0.5, true)


func _disc(at: Vector2, radius: float, color: Color) -> void:
	_canvas.draw_circle(_at(at.x, at.y), radius * CELL * 0.5, color, true, -1.0, true)


func _text(value: String, y: float, tall: float, color: Color) -> void:
	# Capitals and digits are about 0.7 of the size.
	var points := int(tall * CELL * 0.5 / 0.7)
	var wide := _font.get_string_size(value, HORIZONTAL_ALIGNMENT_LEFT, -1, points).x
	# Only the font that stands in for Archivo is wider than this.
	if wide > CELL * 0.77:
		points = int(points * CELL * 0.77 / wide)
		wide = _font.get_string_size(value, HORIZONTAL_ALIGNMENT_LEFT, -1, points).x
	var pen := _at(0, y - tall * 0.5) - Vector2(wide * 0.5, 0)
	_canvas.draw_string(_font, pen, value, HORIZONTAL_ALIGNMENT_LEFT, -1, points, color)


func _stop() -> void:
	_fill(WHITE)
	var corners: Array[Vector2] = []
	for i in 8:
		var a := TAU * (i + 0.5) / 8.0
		corners.append(Vector2(cos(a), sin(a)) * 0.89 / cos(PI / 8.0))
	_shape(corners, RED)
	_text("PARE", 0.0, 0.5, WHITE)


func _give_way() -> void:
	_fill(RED)
	_shape([Vector2(-0.56, 0.55), Vector2(0.56, 0.55), Vector2(0, -0.45)], WHITE)


# The white disc with a red rim of every rule of the road.
func _ring() -> void:
	_fill(RED)
	_disc(Vector2.ZERO, 0.78, WHITE)


func _slash() -> void:
	_line(Vector2(-0.6, 0.6), Vector2(0.6, -0.6), 0.17, RED)


func _arrow() -> void:
	_line(Vector2(0, -0.55), Vector2(0, 0.2), 0.2)
	_shape([Vector2(-0.34, 0.1), Vector2(0.34, 0.1), Vector2(0, 0.6)], INK)


func _no_entry() -> void:
	_ring()
	_arrow()
	_slash()


func _no_parking() -> void:
	_ring()
	_text("E", 0.0, 0.9, INK)
	_slash()


func _limit(value: String) -> void:
	_ring()
	_text(value, 0.12, 0.72, INK)
	_text("km/h", -0.46, 0.2, INK)


func _one_way() -> void:
	_ring()
	_arrow()


# A yellow square on its corner with a black line inside the edge.
func _warning() -> void:
	_fill(YELLOW)
	var edge := 0.88
	var corners := [Vector2(0, edge), Vector2(edge, 0), Vector2(0, -edge), Vector2(-edge, 0)]
	for i in 4:
		_line(corners[i], corners[(i + 1) % 4], 0.05)


# Someone in the middle of a step, `tall` from the feet to the top of the head.
func _walker(foot: Vector2, tall: float) -> void:
	var at := func(x: float, y: float) -> Vector2: return foot + Vector2(x, y) * tall
	_disc(at.call(0.02, 0.9), tall * 0.105, INK)
	for limb: Array in [
		[Vector2(0.0, 0.68), Vector2(-0.02, 0.42), 0.2],
		[Vector2(-0.02, 0.45), Vector2(0.18, 0.02), 0.125],
		[Vector2(-0.02, 0.45), Vector2(-0.2, 0.03), 0.125],
		[Vector2(0.0, 0.7), Vector2(0.23, 0.5), 0.1],
		[Vector2(0.0, 0.7), Vector2(-0.22, 0.52), 0.1],
	]:
		var a: Vector2 = at.call(limb[0].x, limb[0].y)
		var b: Vector2 = at.call(limb[1].x, limb[1].y)
		_line(a, b, limb[2] * tall)
		_disc(a, limb[2] * tall * 0.5, INK)
		_disc(b, limb[2] * tall * 0.5, INK)


func _pedestrians() -> void:
	_warning()
	_walker(Vector2(0, -0.38), 1.08)
	for x: float in [-0.3, 0.0, 0.3]:
		_line(Vector2(x - 0.09, -0.52), Vector2(x + 0.09, -0.52), 0.07)


# Two children hand in hand, one with a satchel.
func _school() -> void:
	_warning()
	_walker(Vector2(-0.2, -0.36), 0.9)
	_walker(Vector2(0.2, -0.36), 0.7)
	_line(Vector2(0.37, 0.05), Vector2(0.37, -0.11), 0.16)
