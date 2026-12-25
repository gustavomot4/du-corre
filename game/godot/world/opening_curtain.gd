# Covers the city until the graphics card has built what it needs to draw it:
# the first time, the ground would stay black for a moment. Shows where the car
# is and the credits the map's licences ask for.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const ShaderQueue := preload("res://shared/graphics/shader_queue.gd")
## Long enough to read the credits; and never longer than this, come what may.
const LEAST_S := 1.8
const MOST_S := 75.0
const FADE_S := 0.7
## From here on it says what it is waiting for, s.
const SAY_S := 4.0
const WAITING := "PREPARANDO OS GRÁFICOS. SÓ NA PRIMEIRA VEZ"

var title := ""
## How long it stays at least, s.
var least_s := LEAST_S
var credits := PackedStringArray()
## It stays up while this one is in the tree.
var rehearsal: Node

var _panel := Control.new()
var _shaders := ShaderQueue.new()
var _ready_to_draw := false
var _said := false
var _age_s := 0.0


func _ready() -> void:
	layer = 50
	# The settings change the graphics with the game paused.
	process_mode = Node.PROCESS_MODE_ALWAYS
	_panel.set_anchors_preset(Control.PRESET_FULL_RECT)
	_panel.draw.connect(_paint)
	add_child(_panel)


func _process(delta: float) -> void:
	_age_s += delta
	var rehearsed := not is_instance_valid(rehearsal)
	_ready_to_draw = _ready_to_draw or (rehearsed and _shaders.is_empty())
	if not _said and _age_s > SAY_S:
		_said = true
		_panel.queue_redraw()
	if (_age_s < least_s or not _ready_to_draw) and _age_s < MOST_S:
		return
	set_process(false)
	var fade := create_tween()
	fade.tween_property(_panel, "modulate:a", 0.0, FADE_S)
	fade.tween_callback(queue_free)


func _exit_tree() -> void:
	_shaders.leave()


func _paint() -> void:
	var full := _panel.size
	var unit := full.y / Vao.FRAME.y
	_panel.draw_rect(Rect2(Vector2.ZERO, full), Vao.SHADE)
	Vao.text(_panel, title.to_upper(), Vector2(96, 560) * unit, int(92 * unit), Vao.INK)
	_panel.draw_rect(Rect2(Vector2(98, 596) * unit, Vector2(180, 6) * unit), Vao.PRIMARY)
	if _said:
		Vao.text(_panel, WAITING, Vector2(98, 648) * unit, int(24 * unit), Vao.MUTED)
	var font := Vao.body()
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
