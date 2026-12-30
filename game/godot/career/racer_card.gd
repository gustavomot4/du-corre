# Who is that: the name, the car and how much car it is, next to the player's own, of a
# racer nearby (street_race.gd). The level is there before anybody bets anything.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://career/career_texts.gd")
const AT := Vector2(1390, 330)
const SIZE := Vector2(500, 338)
const LEVELS := 5
const MOST_RATING := 999.0
const FADE_S := 0.22
## From easy to not at all.
const TONES: Array[Color] = [Vao.FREE, Color("b7cf6a"), Vao.OWN, Color("f0794f"), Vao.HOT]

var _racer := {}
var _stake := ""
var _theirs := 0
var _mine := 0
var _can := true
var _pad := false
var _said := ""
var _hint := ""
var _up := false
var _panel: Control


func _ready() -> void:
	# Out of sight while a menu is open (menu/pause_menu.gd).
	add_to_group(&"glass")
	layer = 2
	_panel = Vao.layer(self, _paint)
	_panel.modulate.a = 0.0
	get_viewport().size_changed.connect(func() -> void: Vao.fit(_panel))
	Vao.fit(_panel)


## `racer` is one of DcCareer.street_cast(); then what is at stake, the ratings of both
## cars, whether the street is good for a race right here and whether the player holds a
## gamepad.
func present(
	racer: Dictionary, stake: String, theirs: int, mine: int, can: bool, pad: bool
) -> void:
	var same: bool = _up and _racer.get("id") == racer["id"] and _hint.is_empty()
	if same and [_stake, _theirs, _mine, _can, _pad] == [stake, theirs, mine, can, pad]:
		return
	_racer = racer
	_stake = stake
	_theirs = theirs
	_mine = mine
	_can = can
	_pad = pad
	_said = ""
	_hint = ""
	_up = true
	_panel.queue_redraw()


## They were called: what they say, and what to do now.
func answer(said: String, hint: String) -> void:
	_said = said
	_hint = hint
	_panel.queue_redraw()


func dismiss() -> void:
	_up = false


func is_up() -> bool:
	return _up


func _process(delta: float) -> void:
	_panel.modulate.a = move_toward(_panel.modulate.a, 1.0 if _up else 0.0, delta / FADE_S)
	_panel.visible = _panel.modulate.a > 0.0


func _paint(on: Control) -> void:
	if _racer.is_empty():
		return
	var level: int = _racer["level"]
	var tone := TONES[clampi(level, 1, LEVELS) - 1]
	Vao.plate(on, AT, SIZE, Color(Vao.NIGHT, 0.88))
	Vao.plate(on, AT + Vector2(0, SIZE.y), Vector2(SIZE.x - SIZE.y * Vao.SLANT, 5), tone)
	# Every line starts and ends where the leaning edges are at its height.
	var left := func(y: float) -> float: return AT.x + (SIZE.y - y) * Vao.SLANT + 26.0
	var end := func(y: float) -> float: return AT.x + SIZE.x - y * Vao.SLANT - 26.0
	Vao.text(on, Texts.RACER, Vector2(left.call(36.0), AT.y + 36), 23, tone)
	Vao.text(
		on, _stake, Vector2(end.call(38.0), AT.y + 38), 27, Vao.INK, HORIZONTAL_ALIGNMENT_RIGHT
	)
	var room: float = end.call(82.0) - left.call(82.0)
	var name_up := (_racer["name"] as String).to_upper()
	var size := 46
	while size > 26 and Vao.width(name_up, size) > room:
		size -= 2
	Vao.text(on, name_up, Vector2(left.call(82.0), AT.y + 82), size, Vao.INK)
	var look := (_racer["look"] as String).to_upper()
	Vao.text(on, look, Vector2(left.call(112.0), AT.y + 112), 23, Vao.BESIDE)
	_paint_level(on, Vector2(left.call(154.0), AT.y + 154), level, tone)
	_paint_rating(on, left.call(190.0), end.call(190.0), AT.y + 190, Texts.THEIRS, _theirs, tone)
	_paint_rating(
		on, left.call(220.0), end.call(220.0), AT.y + 220, Texts.YOURS, _mine, Vao.PRIMARY
	)
	_paint_hint(on, left.call(284.0), end.call(284.0))


# Five leaning blocks, as many lit as the level.
func _paint_level(on: Control, at: Vector2, level: int, tone: Color) -> void:
	Vao.text(on, Texts.LEVEL % level, at, 27, tone)
	var from := at.x + Vao.width(Texts.LEVEL % LEVELS, 27) + 22.0
	for i in LEVELS:
		var spot := Vector2(from + i * 40.0, at.y - 19.0)
		Vao.plate(on, spot, Vector2(34, 20), tone if i < level else Color(Vao.INK, 0.14))


func _paint_rating(
	on: Control, left: float, end: float, base: float, label: String, rating: int, tone: Color
) -> void:
	Vao.text(on, label, Vector2(left, base), 22, Vao.MUTED)
	Vao.text(on, str(rating), Vector2(end, base + 1), 26, Vao.INK, HORIZONTAL_ALIGNMENT_RIGHT)
	var from := Vector2(left + 104.0, base - 14.0)
	var long := end - 62.0 - from.x
	Vao.plate(on, from, Vector2(long, 12), Color(Vao.INK, 0.14))
	Vao.plate(on, from, Vector2(maxf(long * rating / MOST_RATING, 6.0), 12), tone)


func _paint_hint(on: Control, left: float, end: float) -> void:
	if not _hint.is_empty():
		var said := "“%s”" % _said
		Vao.paragraph(on, said, Vector2(left, AT.y + 236), end - left, 21, Vao.BESIDE)
		Vao.text(on, _hint, Vector2(left - 6.0, AT.y + 320), 27, Vao.INK)
		return
	var base := AT.y + 296.0
	if not _can:
		Vao.text(on, Texts.NOT_HERE, Vector2(left, base), 25, Vao.MUTED)
		return
	if _pad:
		Vao.text(on, Texts.FLASH_PAD, Vector2(left, base), 25, Vao.INK)
		return
	Vao.key_cap(on, "L", Vector2(left, base - 27.0))
	Vao.text(on, Texts.FLASH, Vector2(left + Vao.key_wide("L") + 14.0, base), 27, Vao.INK)
