# What one person reads on their piece of the window: their own round map at the bottom
# left, their own dial at the bottom right, and place, lap and time at the top right. The
# same corners on every screen, however many there are, as in the street racing games of
# the early 2000s. The dial is the one of the game played alone (hud/gauges/cup_gauge.gd).
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://party/party_texts.gd")
const DriveState := preload("res://hud/drive_state.gd")
const CupGauge := preload("res://hud/gauges/cup_gauge.gd")
const RaceMap := preload("res://party/race_map.gd")
## Everything is measured on a piece of the window this tall: more makes it all smaller. The
## owner asked for a little less than 540, which was the first size.
const TALL := 616.0
const EDGE := 24.0
const COUNT_S := 0.95
const NOTE_S := 2.6
## The dial on the sheet, and where its lower right end is on its own frame.
const DIAL_SCALE := 0.44
const DIAL_END := Vector2(1824, 1024)
const PANEL := Vector2(292, 104)

var tint := Color.WHITE
var number := 1
var map := RaceMap.new()

var _car: Node
var _state := DriveState.new()
var _dial := CupGauge.new()
var _sheet: Control
var _middle: Control
## `DcCircuitRace.standing`, empty outside a race.
var _standing := {}
var _people := 1
var _shown := []
var _big := ""
var _small := ""
var _big_tone := Color.WHITE
var _left := 0.0
var _wide := 960.0


func _ready() -> void:
	_sheet = Vao.layer(self, _paint)
	_dial.compact = true
	for piece: Control in [_dial, map]:
		piece.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_sheet.add_child(piece)
	_dial.size = Vao.FRAME
	_middle = Vao.layer(self, _paint_middle)
	_sheet.visible = false
	get_viewport().size_changed.connect(_fit)
	_fit()


## Reads this car from now on; `racers` is everybody, for the map, and `own` its place there.
func watch(car: Node, racers: Array[Dictionary], own: int) -> void:
	_car = car
	map.racers = racers
	map.own = own


func present(standing: Dictionary, people: int) -> void:
	_standing = standing
	_people = people


## A number or a word in the middle, for a moment; for ever with `stays`.
func say(big: String, small := "", tone := Vao.INK, stays := false) -> void:
	_big = big
	_small = small
	_big_tone = tone
	_left = INF if stays else (COUNT_S if small.is_empty() else NOTE_S)
	_middle.queue_redraw()


func hush() -> void:
	_left = 0.0
	_big = ""
	_small = ""
	_middle.queue_redraw()


## What is being said now.
func saying() -> String:
	return _big if _left > 0.0 else ""


func _process(delta: float) -> void:
	if _left > 0.0:
		_left -= delta
		_middle.modulate.a = clampf(_left / 0.3, 0.0, 1.0)
		if _left <= 0.0:
			hush()
	if _car == null or _standing.is_empty():
		_sheet.visible = false
		return
	_sheet.visible = true
	_state.read(_car, delta)
	_dial.show_state(_state)
	var now := [_standing["place"], _standing["lap"], _people, _time()]
	if now != _shown:
		_shown = now
		_sheet.queue_redraw()


func _fit() -> void:
	var piece := get_viewport().get_visible_rect().size
	var share := piece.y / TALL
	_wide = piece.x / share
	for sheet: Control in [_sheet, _middle]:
		sheet.size = Vector2(_wide, TALL)
		sheet.scale = Vector2.ONE * share
		sheet.queue_redraw()
	_dial.scale = Vector2.ONE * DIAL_SCALE
	_dial.position = Vector2(_wide, TALL) - Vector2.ONE * EDGE - DIAL_END * DIAL_SCALE
	map.position = Vector2(EDGE, TALL - EDGE - map.size.y)


func _time() -> String:
	var home: float = _standing["home_s"]
	return clock(home) if home >= 0.0 else clock(_standing["lap_s"], 1)


func _paint(on: Control) -> void:
	if _standing.is_empty():
		return
	# On its own dark plate: by day there is only bright sky up there.
	var at := Vector2(_wide - EDGE - PANEL.x, EDGE)
	Vao.plate(on, at, PANEL, Color(Vao.NIGHT, 0.86))
	Vao.plate(on, at + Vector2(0, PANEL.y - 6.0), Vector2(PANEL.x - 19.0, 6), tint)
	var place := str(_standing["place"])
	var digit := Vao.width(place, 88)
	var foot := at + Vector2(32, 82)
	Vao.text(on, place, foot, 88, Vao.INK)
	Vao.text(on, "º", foot + Vector2(digit - 2.0, -34), 40, Vao.INK)
	Vao.text(on, "/%d" % _people, foot + Vector2(digit + 6.0, 0), 34, Vao.BESIDE)
	var right := HORIZONTAL_ALIGNMENT_RIGHT
	var end := at.x + PANEL.x - 24.0
	Vao.text(on, Texts.LAP_SHORT, Vector2(end - 66.0, at.y + 40), 22, Vao.BESIDE, right)
	var lap := "%d/%d" % [_standing["lap"], _standing["laps"]]
	Vao.text(on, lap, Vector2(end, at.y + 42), 34, Vao.INK, right)
	Vao.text(on, _time(), Vector2(end - 6.0, at.y + 82), 32, Vao.INK, right)
	# Who this screen belongs to.
	var tag := Vector2(66, 42)
	Vao.plate(on, Vector2(EDGE, EDGE), tag, tint)
	var name_at := Vector2(EDGE + tag.x * 0.5, EDGE + 33)
	Vao.text(on, "J%d" % number, name_at, 32, Vao.ON_PRIMARY, HORIZONTAL_ALIGNMENT_CENTER)


func _paint_middle(on: Control) -> void:
	if _left <= 0.0:
		return
	var middle := HORIZONTAL_ALIGNMENT_CENTER
	var size := 150 if _small.is_empty() else 54
	while size > 24 and Vao.width(_big, size) > _wide * 0.8:
		size -= 2
	Vao.text(on, _big, Vector2(_wide * 0.5, TALL * 0.44), size, _big_tone, middle, 1.0)
	Vao.text(on, _small, Vector2(_wide * 0.5, TALL * 0.44 + 40.0), 27, Vao.INK, middle, 1.0)


## 1:02,3 with one decimal, 1:02,345 with three.
static func clock(seconds: float, decimals := 3) -> String:
	var unit := 10 ** decimals
	var ticks := int(floorf(maxf(seconds, 0.0) * unit + 0.0005))
	var whole := ticks / unit
	var minutes := whole / 60
	var rest := str(ticks % unit).pad_zeros(decimals)
	return "%d:%02d,%s" % [minutes, whole % 60, rest]
