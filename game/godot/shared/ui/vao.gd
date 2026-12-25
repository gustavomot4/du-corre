# Vão drawing kit for screens drawn by code: the night tokens of
# art/brand/DESIGN.md, the display font and a few antialiased helpers.
extends RefCounted

const INK := Color("e4e8ef")
const MUTED := Color("9da5b1")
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


static func font() -> Font:
	if _font == null:
		_font = _first_font(FONT_PATHS)
	return _font


static func body() -> Font:
	if _body == null:
		_body = _first_font(BODY_PATHS)
	return _body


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
