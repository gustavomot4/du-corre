# Lettering and pictures that the game draws itself, once, into one big texture. The sheet
# is painted a strip per frame and comes back from the graphics card without anybody
# waiting for it, so that the loading film never stops. It leaves the tree when done.
# Whoever extends it calls `_set_up` in `_init` and paints a strip in `_paint`.
extends SubViewport

signal drawn(texture: Texture2D)

const SideWork := preload("res://shared/side_work.gd")

## What `_paint` draws on, in the pixels of the whole sheet.
var _canvas: Node2D
## Pixels of the whole sheet.
var _whole := Vector2i.ZERO
var _format := Image.FORMAT_RGBA8
var _ground := Color.BLACK
var _strip := 0
# What came back so far, by the row where it starts.
var _strips: Dictionary[int, PackedByteArray] = {}
var _made: ImageTexture


## `strip` is how many rows of pixels are painted per frame: a divisor of the height, and
## no picture may cross from one to the next. A clear `ground` leaves holes in the sheet.
func _set_up(whole: Vector2i, format: Image.Format, strip := 0, ground := Color.BLACK) -> void:
	_whole = whole
	_format = format
	_ground = ground
	_strip = strip if strip > 0 else whole.y
	size = Vector2i(whole.x, _strip)
	transparent_bg = ground.a < 1.0
	disable_3d = true
	render_target_update_mode = SubViewport.UPDATE_DISABLED


func _ready() -> void:
	if DisplayServer.get_name() == "headless" or _whole.y == 0:
		queue_free()
		return
	for top in range(0, _whole.y, _strip):
		await _print_strip(top)
	while _strips.size() < ceili(_whole.y / float(_strip)):
		await get_tree().process_frame
	var work := SideWork.begin(_put_together)
	while not work.is_done():
		await get_tree().process_frame
	drawn.emit(_made)
	queue_free()


## Draws on `_canvas` everything that starts between these two rows of pixels.
func _paint(_from: int, _to: int) -> void:
	pass


func _print_strip(top: int) -> void:
	_canvas = Node2D.new()
	_canvas.position.y = -top
	_canvas.draw.connect(
		func() -> void:
			if _ground.a > 0.0:
				_canvas.draw_rect(Rect2(0, top, _whole.x, _strip), _ground)
			_paint(top, top + _strip)
	)
	add_child(_canvas)
	render_target_update_mode = SubViewport.UPDATE_ONCE
	await RenderingServer.frame_post_draw
	_canvas.queue_free()
	var device := RenderingServer.get_rendering_device()
	if device == null:
		_strips[top] = get_texture().get_image().get_data()
		return
	var seen := RenderingServer.texture_get_rd_texture(get_texture().get_rid())
	device.texture_get_data_async(
		seen, 0, func(bytes: PackedByteArray) -> void: _strips[top] = bytes
	)


# On another thread.
func _put_together() -> void:
	var sheet := Image.create_empty(_whole.x, _whole.y, false, _format)
	for top in _strips:
		var strip := Image.create_from_data(
			_whole.x, _strip, false, Image.FORMAT_RGBA8, _strips[top]
		)
		strip.convert(_format)
		sheet.blit_rect(strip, Rect2i(0, 0, _whole.x, _strip), Vector2i(0, top))
	_strips.clear()
	sheet.generate_mipmaps()
	_made = ImageTexture.create_from_image(sheet)
