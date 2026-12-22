# Covers the city until the graphics card has built what it needs to draw it:
# the first time, the ground would stay black for a moment. Shows where the car
# is and the credits the map's licences ask for.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
## Long enough to read the credits; and never longer than this, come what may.
const LEAST_S := 1.8
const MOST_S := 9.0
const QUIET_FRAMES := 12
const FADE_S := 0.7
const COUNTERS := [
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SURFACE,
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_DRAW,
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SPECIALIZATION,
]

var title := ""
var credits := PackedStringArray()

var _panel := Control.new()
var _built := -1
var _quiet := 0
var _age_s := 0.0


func _ready() -> void:
	layer = 50
	_panel.set_anchors_preset(Control.PRESET_FULL_RECT)
	_panel.draw.connect(_paint)
	add_child(_panel)


func _process(delta: float) -> void:
	_age_s += delta
	var built := 0
	for counter: RenderingServer.RenderingInfo in COUNTERS:
		built += RenderingServer.get_rendering_info(counter)
	_quiet = _quiet + 1 if built == _built else 0
	_built = built
	if (_age_s < LEAST_S or _quiet < QUIET_FRAMES) and _age_s < MOST_S:
		return
	set_process(false)
	var fade := create_tween()
	fade.tween_property(_panel, "modulate:a", 0.0, FADE_S)
	fade.tween_callback(queue_free)


func _paint() -> void:
	var full := _panel.size
	var unit := full.y / Vao.FRAME.y
	_panel.draw_rect(Rect2(Vector2.ZERO, full), Vao.SHADE)
	Vao.text(_panel, title.to_upper(), Vector2(96, 560) * unit, int(92 * unit), Vao.INK)
	_panel.draw_rect(Rect2(Vector2(98, 596) * unit, Vector2(180, 6) * unit), Vao.PRIMARY)
	var font := ThemeDB.fallback_font
	var points := maxi(int(19 * unit), 11)
	var y := full.y - 64.0 * unit
	for i in range(credits.size() - 1, -1, -1):
		var room := full.x - 192.0 * unit
		var tall := (
			font.get_multiline_string_size(credits[i], HORIZONTAL_ALIGNMENT_LEFT, room, points).y
		)
		y -= tall
		_panel.draw_multiline_string(
			font,
			Vector2(96.0 * unit, y + font.get_ascent(points)),
			credits[i],
			HORIZONTAL_ALIGNMENT_LEFT,
			room,
			points,
			-1,
			Vao.MUTED
		)
