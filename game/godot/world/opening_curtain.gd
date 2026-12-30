# Covers the city until the graphics card has built what it needs to draw it:
# the first time, the ground would stay black for a moment. Shows where the car
# is and the credits the map's licences ask for, or a film with both over it.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const ShaderQueue := preload("res://shared/graphics/shader_queue.gd")
const LoadingFilm := preload("res://loading/loading_film.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")
## Long enough to read the credits; and never longer than this, come what may.
const LEAST_S := 1.8
const MOST_S := 75.0
const FADE_S := 0.7
const SKIP := "ui_accept"
## From here on it says what it is waiting for, s.
const SAY_S := 4.0
const WAITING := "PREPARANDO OS GRÁFICOS. SÓ NA PRIMEIRA VEZ"

var title := "":
	set(value):
		title = value
		if film != null:
			film.marks.title = title
		_panel.queue_redraw()
## How long it stays at least, s.
var least_s := LEAST_S
var credits := PackedStringArray():
	set(value):
		credits = value
		if film != null:
			film.marks.credits = credits
		_panel.queue_redraw()
## What it covers is still being built, by scene_opening.gd: until then it does not count
## the time.
var waiting := false
## It stays up while this one is in the tree.
var rehearsal: Node
## What plays over it, when something does. Whoever skips it finds the plain curtain.
var film: LoadingFilm

var _panel := Control.new()
var _shaders := ShaderQueue.new()
var _ready_to_draw := false
var _said := false
var _hushed := false
var _age_s := 0.0


func _ready() -> void:
	layer = 50
	# The settings change the graphics with the game paused.
	process_mode = Node.PROCESS_MODE_ALWAYS
	_panel.set_anchors_preset(Control.PRESET_FULL_RECT)
	_panel.draw.connect(_paint)
	add_child(_panel)
	if film != null:
		film.marks.title = title
		film.marks.credits = credits
		add_child(film)
		_hush(true)


func _process(delta: float) -> void:
	if waiting:
		return
	_age_s += delta
	var rehearsed := not is_instance_valid(rehearsal)
	_ready_to_draw = _ready_to_draw or (rehearsed and _shaders.is_empty())
	if not _said and _age_s > SAY_S:
		_said = true
		if film != null:
			film.marks.notice = WAITING
		_panel.queue_redraw()
	if (_age_s < least_s or not _ready_to_draw) and _age_s < MOST_S:
		return
	set_process(false)
	var fade := create_tween()
	if film != null:
		# The film goes straight to the street.
		_panel.visible = false
		fade.tween_interval(film.leave())
	else:
		fade.tween_property(_panel, "modulate:a", 0.0, FADE_S)
	fade.tween_callback(queue_free)


func _input(event: InputEvent) -> void:
	if film == null or not is_processing() or not event.is_action_pressed(SKIP):
		return
	get_viewport().set_input_as_handled()
	film.skip()
	film = null
	_hush(false)


func _exit_tree() -> void:
	_shaders.leave()
	_hush(false)


# The film has a song of its own.
func _hush(on: bool) -> void:
	if _hushed != on:
		_hushed = on
		Soundtrack.of(get_tree()).call("hush", on)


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
