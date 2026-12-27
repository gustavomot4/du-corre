# What a job or a race left: a photo of the car right there, as the card in turn of every
# menu, and the money line by line beside it. It stays for a few seconds, without stopping
# the car. Losing takes as much room as winning.
extends CanvasLayer

signal closed

const Vao := preload("res://shared/ui/vao.gd")
const Card := preload("res://shared/ui/photo_card.gd")
const StagePhotos := preload("res://menu/stage_photos.gd")
## On the design frame: the top edge, the photo, the plate beside it and the gap between
## the two. They stay above the road ahead.
const TOP := 48.0
const PHOTO := 0.8
const WIDE := 480.0
const GAP := 6.0
const ROW := 50.0
## From here on the lines come closer, as in a long ticket.
const MANY := 5
const ROW_OF_MANY := 40.0
const EDGE := 30.0
## Time to read the title, and each line under it.
const LASTS_S := 4.5
const ROW_S := 0.5
const FADE_S := 0.35
const ABOUT_SIZE := 25
const ABOUT_GAP := 16.0
## Point of the car, yaw, pitch, distance and field of view of the photo.
const SHOT := [Vector3(0, 0.5, 0), 214.0, 7.0, 5.4, 42.0]

## Who is in the photo.
var car: Node3D
## Frame pixels to come down, to leave the top edge to another strip.
var drop := 0.0:
	set(value):
		drop = value
		if _panel != null:
			_fit()

var _about := ""
## Pairs of label and value; the last one is the sum.
var _rows: Array = []
var _left := 0.0
var _lasts := 0.0
var _panel: Control
var _card := Card.new()
var _photos := StagePhotos.new()


func _ready() -> void:
	# Out of sight while a menu is open (menu/pause_menu.gd).
	add_to_group(&"glass")
	layer = 60
	add_child(_photos)
	_panel = Vao.layer(self, _paint)
	_card.focus_mode = Control.FOCUS_NONE
	_card.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_card.size = Card.BIG
	_card.scale = Vector2(PHOTO, PHOTO)
	_card.grown = 1.0
	_panel.add_child(_card)
	_panel.visible = false
	get_viewport().size_changed.connect(_fit)
	_fit()


func present(title: String, about: String, rows: Array, tone: Color) -> void:
	_about = about
	_rows = rows
	_card.title = title
	_card.text = title
	_card.band_tone = tone
	_card.picture = _shoot()
	_card.position = Vector2((Vao.FRAME.x - _whole()) * 0.5, TOP)
	_lasts = LASTS_S + rows.size() * ROW_S
	_left = _lasts
	_panel.modulate.a = 0.0
	_panel.visible = true
	_repaint()


## Out of the way of what comes next.
func dismiss() -> void:
	_left = minf(_left, FADE_S)


func is_up() -> bool:
	return _left > 0.0


func _process(delta: float) -> void:
	if _left <= 0.0:
		return
	_left -= delta
	_panel.modulate.a = clampf(minf(_left, _lasts - _left) / FADE_S, 0.0, 1.0)
	if _left <= 0.0:
		_panel.visible = false
		closed.emit()


# The car where it stands now. It comes out while the card fades in.
func _shoot() -> Texture2D:
	if car == null:
		return null
	var at := StagePhotos.around(car, SHOT[0], SHOT[1], SHOT[2], SHOT[3])
	return _photos.shoot("result", at, SHOT[4])


func _fit() -> void:
	Vao.fit(_panel)
	_panel.position.y += drop * _panel.scale.y
	_repaint()


func _repaint() -> void:
	_panel.queue_redraw()
	_card.queue_redraw()


# From the left end of the photo to the right end of the plate, which leans with it.
func _whole() -> float:
	var photo := Card.BIG * PHOTO
	return photo.x - photo.y * Vao.SLANT + GAP + WIDE


func _paint(on: Control) -> void:
	var photo := Card.BIG * PHOTO
	var room := WIDE - photo.y * Vao.SLANT - EDGE * 2.0
	var about := 0.0
	if not _about.is_empty():
		about = Vao.paragraph_height(_about, room, ABOUT_SIZE) + ABOUT_GAP
	var row := ROW if _rows.size() < MANY else ROW_OF_MANY
	var inside := about + _rows.size() * row
	var tall := maxf(photo.y, inside + EDGE * 1.6)
	var lean := tall * Vao.SLANT
	# Its leaning end runs along the one of the photo, however tall it is.
	var at := Vector2(_card.position.x + photo.x + GAP - lean, _card.position.y)
	Vao.plate(on, at, Vector2(WIDE - photo.y * Vao.SLANT + lean, tall), Color(Vao.NIGHT, 0.9))
	# Every line starts and ends where the leaning edges are at its height.
	var left := func(y: float) -> float: return at.x + (tall - y) * Vao.SLANT + EDGE
	var end := WIDE - photo.y * Vao.SLANT - EDGE * 2.0
	var y := (tall - inside) * 0.5
	if not _about.is_empty():
		var words := Vector2(left.call(y), at.y + y)
		Vao.paragraph(on, _about, words, room, ABOUT_SIZE, Vao.INK)
		y += about
	for i in _rows.size():
		var pair: Array = _rows[i]
		var is_sum := i == _rows.size() - 1
		var base := y + row * (i + 0.72)
		var from: float = left.call(base)
		var size := 42 if is_sum else 31
		var value: String = pair[1]
		Vao.text(
			on, value, Vector2(from + end, at.y + base), size, Vao.INK, HORIZONTAL_ALIGNMENT_RIGHT
		)
		var fit := 28
		while fit > 20 and Vao.width(pair[0], fit) + Vao.width(value, size) + 18.0 > end:
			fit -= 1
		Vao.text(on, pair[0], Vector2(from, at.y + base), fit, Vao.BESIDE)
