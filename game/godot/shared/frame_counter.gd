# The frames per second in the top corner of the screen, for the player who turned it on in
# the settings. Lives over every scene, like the window. The detailed one also says how long
# the graphics card takes with each frame and the longest frame of the last moments: with
# the card close to the whole frame it is the picture that weighs, and with the card at ease
# it is the game.
extends CanvasLayer

const GameSettings := preload("res://shared/settings/game_settings.gd")
const Vao := preload("res://shared/ui/vao.gd")
## How often the numbers change, s. Faster than this nobody reads them.
const PACE_S := 0.5
const LETTERS := 24
const PAD := 16.0
## The plate ends here, in the design frame: in the corner, off the instruments.
const CORNER := Vector2(1896, 20)
const TALL := 44.0

## What the plate says, empty while it is off.
var words := ""

var _settings: RefCounted
var _sheet := Control.new()
var _style := ""
var _frames := 0
var _worst := 0.0
var _card := 0.0
## When the last frame and the count began, us.
var _last := 0
var _since := 0


func _ready() -> void:
	# Over the menus and the curtain, and under the notice of F9 (frame_log.gd).
	layer = 99
	process_mode = Node.PROCESS_MODE_ALWAYS
	_sheet.size = Vao.FRAME
	_sheet.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_sheet.draw.connect(_paint)
	add_child(_sheet)
	get_viewport().size_changed.connect(_fit)
	_fit()
	_settings = GameSettings.shared()
	_settings.connect("changed", _on_setting_changed)
	_follow()


func _exit_tree() -> void:
	_settings.disconnect("changed", _on_setting_changed)


func _process(_delta: float) -> void:
	# The clock of the computer: `delta` is held back when the game runs late.
	var now := Time.get_ticks_usec()
	_frames += 1
	_worst = maxf(_worst, (now - _last) / 1000.0)
	_last = now
	if _style == "full":
		_card += RenderingServer.viewport_get_measured_render_time_gpu(_view())
	var took := (now - _since) / 1e6
	if took < PACE_S:
		return
	words = "%d FPS" % roundi(_frames / took)
	if _style == "full":
		words += "   PLACA %.1f MS   PIOR %.0f MS" % [_card / _frames, _worst]
	_start()
	_sheet.queue_redraw()


func _on_setting_changed(key: String) -> void:
	if key == GameSettings.FRAMES:
		_follow()


func _follow() -> void:
	_style = _settings.call("value", GameSettings.FRAMES)
	visible = _style != "off"
	set_process(visible)
	words = ""
	if _style == "full":
		RenderingServer.viewport_set_measure_render_time(_view(), true)
	_last = Time.get_ticks_usec()
	_start()
	_sheet.queue_redraw()


func _start() -> void:
	_since = _last
	_frames = 0
	_worst = 0.0
	_card = 0.0


func _view() -> RID:
	return get_tree().root.get_viewport_rid()


func _fit() -> void:
	Vao.fit(_sheet)
	# In the corner of the screen, and not of the frame, on a screen that is not 16:9.
	_sheet.position = Vector2(_sheet.position.x * 2.0, 0.0)


func _paint() -> void:
	if not words.is_empty():
		paint(_sheet, words, CORNER, 1.0)


## The plate with its text, ending at `corner`. The card of the settings draws it too.
static func paint(on: CanvasItem, said: String, corner: Vector2, size: float) -> void:
	var letters := roundi(LETTERS * size)
	var tall := TALL * size
	var wide := Vao.width(said, letters) + (2.0 * PAD) * size + tall * Vao.SLANT
	Vao.plate(on, corner - Vector2(wide, 0), Vector2(wide, tall), Color(Vao.NIGHT, 0.86))
	var at := corner + Vector2(-PAD * size - tall * Vao.SLANT, tall * 0.5 + letters * 0.36)
	Vao.text(on, said, at, letters, Vao.INK, HORIZONTAL_ALIGNMENT_RIGHT)
