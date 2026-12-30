# Vão drawing kit for screens drawn by code: the night tokens of
# art/brand/DESIGN.md, the display font and a few antialiased helpers.
extends RefCounted

const INK := Color("e4e8ef")
const MUTED := Color("9da5b1")
## Names beside the open one, over a scene: MUTED is for plates.
const BESIDE := Color("b9c1cd")
const NIGHT := Color("111419")
const PRIMARY := Color("6298ee")
const ON_PRIMARY := Color("0c121a")
const SOFT := Color("b1cfff")
const DANGER := Color("f49287")
const HOT := Color("ff3852")
## Only for what lets the player go: art/brand/DESIGN.md calls it success.
const FREE := Color("76c788")
## What the player put on the map: art/brand/DESIGN.md calls it warning.
const OWN := Color("e2a355")
## A dark plate over a dark ground.
const CARD := Color("1a1e25")
const SHADE := Color(0.031, 0.039, 0.055)
## Design frame every code-drawn screen uses; the owner scales it to the window.
const FRAME := Vector2(1920, 1080)
## Lean of the brand's selection band, as a horizontal shear.
const SLANT := 0.2

## The font is generated (art/brand/gerar.py) and lives outside git, next to
## the game or to the temporary avenue project. CI runs without it.
const FONT_PATHS := [
	"res://../../generated/fonts/dc-vao.ttf",
	"res://../../fonts/dc-vao.ttf",
]

## Running text (SIL OFL, art/brand/fonts), never the display font.
const BODY_PATHS := [
	"res://../../art/brand/fonts/archivo-latin-standard-normal.woff2",
	"res://../../../art/brand/fonts/archivo-latin-standard-normal.woff2",
]

static var _font: Font
static var _body: Font
static var _glow: GradientTexture2D
# The fonts of the other threads, by thread and by where they come from.
static var _theirs := {}
static var _lock := Mutex.new()


static func font() -> Font:
	if OS.get_thread_caller_id() != OS.get_main_thread_id():
		return _own(FONT_PATHS)
	if _font == null:
		_font = _first_font(FONT_PATHS)
	return _font


static func body() -> Font:
	if OS.get_thread_caller_id() != OS.get_main_thread_id():
		return _own(BODY_PATHS)
	if _body == null:
		_body = _first_font(BODY_PATHS)
	return _body


# A font remembers what it measured, and two threads measuring with the same one bring the
# game down: each of them gets its own.
static func _own(paths: Array) -> Font:
	var key := "%d %s" % [OS.get_thread_caller_id(), paths[0]]
	_lock.lock()
	var mine: Font = _theirs.get(key)
	_lock.unlock()
	if mine == null:
		mine = _first_font(paths)
		if mine == ThemeDB.fallback_font:
			mine = mine.duplicate()
		_lock.lock()
		_theirs[key] = mine
		_lock.unlock()
	return mine


static func _first_font(paths: Array) -> Font:
	for path: String in paths:
		var file := FontFile.new()
		var full := ProjectSettings.globalize_path(path)
		if FileAccess.file_exists(full) and file.load_dynamic_font(full) == OK:
			return file
	return ThemeDB.fallback_font


static func width(value: String, size: int) -> float:
	return font().get_string_size(value, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x


## The text itself, or its beginning and dots when it is wider than `room`.
static func shorten(value: String, size: int, room: float) -> String:
	if width(value, size) <= room:
		return value
	var out := value
	while not out.is_empty() and width(out + "...", size) > room:
		out = out.left(-1)
	return out.strip_edges() + "..."


## Draws text with its baseline at `at`. `halo` is the strength of the dark
## edge that keeps it readable over crosswalks, lit signs and daylight.
static func text(
	on: CanvasItem,
	value: String,
	at: Vector2,
	size: int,
	color: Color,
	align := HORIZONTAL_ALIGNMENT_LEFT,
	halo := 0.0,
	halo_color := SHADE
) -> void:
	var start := at
	if align == HORIZONTAL_ALIGNMENT_CENTER:
		start.x -= width(value, size) * 0.5
	elif align == HORIZONTAL_ALIGNMENT_RIGHT:
		start.x -= width(value, size)
	var left := HORIZONTAL_ALIGNMENT_LEFT
	# Glyphs are rasterised at the size they reach on screen, not scaled up.
	var sharp := maxf(on.get_global_transform().get_scale().y, 0.1)
	if halo > 0.0:
		for ring: Vector2 in [
			Vector2(22, 0.10), Vector2(14, 0.16), Vector2(8, 0.3), Vector2(4, 0.5)
		]:
			var tone := Color(halo_color, ring.y * halo)
			on.draw_string_outline(
				font(), start, value, left, -1, size, int(ring.x), tone, 3, 0, 0, sharp
			)
	on.draw_string(font(), start, value, left, -1, size, color, 3, 0, 0, sharp)


## Running text in lines no wider than `wide`. `at` is the top left corner.
static func paragraph(
	on: CanvasItem, value: String, at: Vector2, wide: float, size: int, color: Color
) -> float:
	var start := at + Vector2(0, body().get_ascent(size))
	var left := HORIZONTAL_ALIGNMENT_LEFT
	on.draw_multiline_string(body(), start, value, left, wide, size, -1, color)
	return paragraph_height(value, wide, size)


static func paragraph_height(value: String, wide: float, size: int) -> float:
	return body().get_multiline_string_size(value, HORIZONTAL_ALIGNMENT_LEFT, wide, size).y


## Filled polygon with a soft one-pixel edge.
static func fill(on: CanvasItem, points: PackedVector2Array, color: Color) -> void:
	on.draw_colored_polygon(points, color)
	var edge := points.duplicate()
	edge.append(points[0])
	on.draw_polyline(edge, color, 1.0, true)


## Radial shade or glow, stretched into `area`, fading out before its edge.
static func glow(on: CanvasItem, area: Rect2, color: Color) -> void:
	on.draw_texture_rect(_glow_texture(), area, false, color)


static func _glow_texture() -> GradientTexture2D:
	if _glow == null:
		var ramp := Gradient.new()
		ramp.offsets = PackedFloat32Array([0.0, 0.35, 0.7, 1.0])
		ramp.colors = PackedColorArray(
			[Color.WHITE, Color(1, 1, 1, 0.62), Color(1, 1, 1, 0.16), Color(1, 1, 1, 0)]
		)
		_glow = GradientTexture2D.new()
		_glow.gradient = ramp
		_glow.fill = GradientTexture2D.FILL_RADIAL
		_glow.fill_from = Vector2(0.5, 0.5)
		_glow.fill_to = Vector2(1.0, 0.5)
		_glow.width = 256
		_glow.height = 256
	return _glow


## Scales a layer drawn on the design frame to the window, centred in what is
## left over, and repaints it: glyphs are made for the size on screen.
static func fit(node: Control) -> void:
	var window := node.get_viewport_rect().size
	var share := minf(window.x / FRAME.x, window.y / FRAME.y)
	node.scale = Vector2(share, share)
	node.position = (window - FRAME * share) * 0.5
	node.queue_redraw()


## Plate with leaning ends, the base of every box in the game. `at` is its top
## left corner before leaning.
static func plate(on: CanvasItem, at: Vector2, size: Vector2, color: Color) -> void:
	var lean := size.y * SLANT
	var shape := PackedVector2Array(
		[
			at + Vector2(lean, 0),
			at + Vector2(size.x, 0),
			at + Vector2(size.x - lean, size.y),
			at + Vector2(0, size.y)
		]
	)
	fill(on, shape, color)


## Thin line around the leaning shape of `area`, for what is as dark as the ground.
static func outline(on: CanvasItem, area: Rect2, color: Color) -> void:
	var lean := area.size.y * SLANT
	var at := area.position
	var edge := PackedVector2Array(
		[
			at + Vector2(lean, 0),
			at + Vector2(area.size.x, 0),
			at + Vector2(area.size.x - lean, area.size.y),
			at + Vector2(0, area.size.y),
			at + Vector2(lean, 0)
		]
	)
	on.draw_polyline(edge, color, 1.5, true)


## Dark at the top and at the bottom of a live scene, where the words of a menu go.
## `over` is how much of the window there is around the design frame.
static func shade(on: CanvasItem, over := Vector2.ZERO, strength := 1.0) -> void:
	var from := -over
	var whole := FRAME + over * 2.0
	for band: Array in [[0.0, 0.26, 0.82, 0.0], [0.5, 0.86, 0.0, 0.92], [0.86, 1.0, 0.92, 0.92]]:
		var above := Color(SHADE, float(band[2]) * strength)
		var below := Color(SHADE, float(band[3]) * strength)
		var top := from.y + whole.y * float(band[0])
		var low := from.y + whole.y * float(band[1])
		on.draw_polygon(
			PackedVector2Array(
				[
					Vector2(from.x, top),
					Vector2(from.x + whole.x, top),
					Vector2(from.x + whole.x, low),
					Vector2(from.x, low)
				]
			),
			PackedColorArray([above, above, below, below])
		)


## Two lines in the top right corner of every menu: the balance, and what matters here.
## `change` follows the second one in its own colour.
static func corner(
	on: CanvasItem, big: String, small := "", change := "", change_tone := PRIMARY
) -> void:
	# Whatever is behind, a lit sign or a white wall, the words stay readable.
	for lamp: Array in [[Rect2(1180, -260, 1240, 620), 0.5], [Rect2(1420, -60, 640, 300), 0.45]]:
		glow(on, lamp[0], Color(SHADE, lamp[1]))
	var right := HORIZONTAL_ALIGNMENT_RIGHT
	text(on, big, Vector2(1824, 114), 62, INK, right)
	var end := Vector2(1824, 160)
	if not change.is_empty():
		text(on, change, end, 28, change_tone, right)
		end.x -= width(change, 28) + 10.0
	text(on, small, end, 28, SOFT, right)


static func key_wide(name: String, round := false) -> float:
	return 38.0 if round and name.length() < 2 else maxf(38.0, width(name, 21) + 20.0)


## The cap of a key, or the round button of a controller. `at` is its top left corner.
static func key_cap(on: CanvasItem, name: String, at: Vector2, round := false) -> void:
	var area := Rect2(at, Vector2(key_wide(name, round), 36))
	var middle := area.get_center()
	if round and name.length() < 2:
		on.draw_circle(middle, 18.0, Color(NIGHT, 0.7), true, -1.0, true)
		on.draw_circle(middle, 18.0, BESIDE, false, 2.0, true)
	else:
		on.draw_rect(area, Color(NIGHT, 0.7))
		on.draw_rect(area, BESIDE, false, 2.0)
	text(on, name, middle + Vector2(0, 7.5), 21, INK, HORIZONTAL_ALIGNMENT_CENTER)


## Child control that draws itself through `painter(layer)`. Splitting a gauge
## in layers means only what changed is drawn again. The layer covers the whole
## frame because Godot skips a control whose own rectangle is off screen, even
## when what it draws is not.
static func layer(parent: Node, painter: Callable) -> Control:
	var node := Control.new()
	node.size = FRAME
	node.mouse_filter = Control.MOUSE_FILTER_IGNORE
	node.draw.connect(painter.bind(node))
	parent.add_child(node)
	return node


## Square centred at `at` painted by a shader that reads pixels from the centre.
static func disc(parent: Node, shader: Shader, at: Vector2, extent: float) -> ShaderMaterial:
	var node := ColorRect.new()
	node.mouse_filter = Control.MOUSE_FILTER_IGNORE
	node.position = at - Vector2(extent, extent)
	node.size = Vector2(extent, extent) * 2.0
	var material := ShaderMaterial.new()
	material.shader = shader
	material.set_shader_parameter("extent", extent)
	node.material = material
	parent.add_child(node)
	return material
