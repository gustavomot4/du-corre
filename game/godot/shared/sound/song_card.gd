# The name of the song that has just come in, at the bottom of the screen for a
# few seconds. It never takes a click nor covers the gauges.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")

const LABEL := "TOCANDO"
const SHOWN_S := 5.0
const SLIDE_S := 0.45
const HEIGHT := 92.0
## Bottom edge of the card on the design frame, and its centre: clear of the
## gauges on the road and of the panel on the menus.
const FOOT := 1036.0
const CENTRE := 960.0
const CENTRE_ON_MENU := 1420.0
const TITLE_SIZE := 34
const ARTIST_SIZE := 22
const BARS := 4
const BARS_W := 58.0

var _song := {}
var _age := INF
var _centre := CENTRE
var _panel: Control


func _ready() -> void:
	layer = 40
	process_mode = Node.PROCESS_MODE_ALWAYS
	_panel = Vao.layer(self, _paint)
	get_viewport().size_changed.connect(_fit)
	_fit()
	visible = false


func show_song(song: Dictionary, on_menu: bool) -> void:
	_song = song
	_centre = CENTRE_ON_MENU if on_menu else CENTRE
	_age = 0.0


## Whether the name is on the screen now.
func is_showing() -> bool:
	return _age < SHOWN_S


func _process(delta: float) -> void:
	_age += delta
	visible = is_showing()
	if visible:
		_panel.modulate.a = _presence()
		_panel.queue_redraw()


func _presence() -> float:
	return smoothstep(0.0, SLIDE_S, _age) * smoothstep(SHOWN_S, SHOWN_S - SLIDE_S, _age)


func _fit() -> void:
	var size := get_viewport().get_visible_rect().size
	var share := minf(size.x / Vao.FRAME.x, size.y / Vao.FRAME.y)
	_panel.scale = Vector2.ONE * share
	_panel.size = Vao.FRAME
	_panel.position = (size - Vao.FRAME * share) * Vector2(0.5, 1.0)


func _paint(on: CanvasItem) -> void:
	if _song.is_empty():
		return
	var title: String = str(_song["title"]).to_upper()
	var artist: String = "%s   %s" % [LABEL, str(_song["artist"]).to_upper()]
	var words := maxf(Vao.width(title, TITLE_SIZE), Vao.width(artist, ARTIST_SIZE))
	var wide := words + BARS_W + 86.0
	var rise := (1.0 - _presence()) * 26.0
	var left := _centre - wide * 0.5
	var top := FOOT - HEIGHT + rise
	var lean := HEIGHT * Vao.SLANT
	(
		on
		. draw_colored_polygon(
			PackedVector2Array(
				[
					Vector2(left + lean, top),
					Vector2(left + wide + lean, top),
					Vector2(left + wide, top + HEIGHT),
					Vector2(left, top + HEIGHT),
				]
			),
			Color(Vao.SHADE, 0.78)
		)
	)
	_paint_bars(on, Vector2(left + 38.0, top + HEIGHT - 24.0))
	var x := left + 38.0 + BARS_W + 22.0
	Vao.text(on, artist, Vector2(x + 6.0, top + 34.0), ARTIST_SIZE, Vao.MUTED)
	Vao.text(on, title, Vector2(x, top + 74.0), TITLE_SIZE, Vao.INK)


## Four slanted bars that jump, as on the front of a car stereo.
func _paint_bars(on: CanvasItem, base: Vector2) -> void:
	var step := BARS_W / BARS
	for i in BARS:
		var beat := absf(sin(_age * (5.2 + 1.7 * i) + i * 1.9))
		var tall := 10.0 + 34.0 * beat
		var from := base + Vector2(i * step, 0.0)
		var to := from + Vector2(tall * Vao.SLANT, -tall)
		on.draw_line(from, to, Vao.PRIMARY, step * 0.55, true)
