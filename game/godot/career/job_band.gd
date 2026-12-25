# The strip at the top of the screen: where to go, how far and how long, who is
# ahead in a race or how the police is doing. Also the countdown in the middle.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://career/career_texts.gd")
const AT := Vector2(500, 40)
const SIZE := Vector2(920, 100)
const COUNT_S := 0.95
## What a crash just took from the cargo stays on the bar this long, s, and then
## drains at this rate.
const LOSS_S := 0.7
const LOSS_DRAIN := 0.5
const LOSS_FROM := 0.03

## Frame pixels to come down, to leave the top edge to another strip.
var drop := 0.0:
	set(value):
		drop = value
		if _strip != null:
			_fit()

## What is shown: {verb, place, big, small, tone, big_tone, condition, alert}.
## `condition` fills the bar and is negative for none; the bar is about the cargo
## unless `bar_label` and `bar_tone` say something else.
var _shown := {}
var _count := ""
var _count_left := 0.0
# The bar as it was before the last crash.
var _before := -1.0
var _loss_left := 0.0

var _strip: Control
var _middle: Control


func _ready() -> void:
	# Out of sight while a menu is open (menu/pause_menu.gd).
	add_to_group(&"glass")
	layer = 2
	_strip = Vao.layer(self, _paint)
	_middle = Vao.layer(self, _paint_count)
	get_viewport().size_changed.connect(_fit)
	_fit()
	clear()


func clear() -> void:
	_shown = {}
	_strip.visible = false


## Repaints only when something in `content` changed.
func present(content: Dictionary) -> void:
	_strip.visible = true
	if content == _shown:
		return
	if not content.has("bar_label"):
		_watch_cargo(_shown.get("condition", -1.0), content.get("condition", -1.0))
	_shown = content
	_strip.queue_redraw()


func _watch_cargo(was: float, now: float) -> void:
	if now < 0.0:
		_before = -1.0
		return
	# A sturdy load has no bar until its first crash, and then it was whole.
	var whole := was if was >= 0.0 else 1.0
	if whole - now >= LOSS_FROM:
		_before = maxf(_before, whole)
		_loss_left = LOSS_S


## A number or a word in the middle of the screen, for a second.
func count(text: String) -> void:
	_count = text
	_count_left = COUNT_S
	_middle.queue_redraw()


func _process(delta: float) -> void:
	_drain_loss(delta)
	if _count_left <= 0.0:
		return
	_count_left -= delta
	_middle.modulate.a = clampf(_count_left / 0.3, 0.0, 1.0)


func _drain_loss(delta: float) -> void:
	if _before < 0.0:
		return
	_loss_left -= delta
	if _loss_left > 0.0:
		return
	_before -= LOSS_DRAIN * delta
	if _before <= float(_shown.get("condition", -1.0)):
		_before = -1.0
	_strip.queue_redraw()


func _fit() -> void:
	Vao.fit(_strip)
	Vao.fit(_middle)
	# The strip hangs from the top edge at any window shape.
	_strip.position.y = drop * _strip.scale.y


func _paint(on: Control) -> void:
	if _shown.is_empty():
		return
	var tone: Color = _shown.get("tone", Vao.PRIMARY)
	Vao.plate(on, AT, SIZE, Color(Vao.NIGHT, 0.86))
	Vao.plate(on, AT + Vector2(0, SIZE.y), Vector2(SIZE.x - SIZE.y * Vao.SLANT, 4), tone)
	var left := AT.x + 48.0
	Vao.text(on, _shown["verb"], Vector2(left, AT.y + 36), 26, tone)
	var place: String = _shown["place"]
	var size := 42
	while size > 24 and Vao.width(place, size) > 560.0:
		size -= 2
	Vao.text(on, place, Vector2(left - 6, AT.y + 82), size, Vao.INK)
	var right := AT.x + SIZE.x - 46.0
	var align := HORIZONTAL_ALIGNMENT_RIGHT
	Vao.text(
		on, _shown["big"], Vector2(right, AT.y + 56), 54, _shown.get("big_tone", Vao.INK), align
	)
	Vao.text(on, _shown["small"], Vector2(right - 8, AT.y + 86), 26, Vao.MUTED, align)
	var alert: String = _shown.get("alert", "")
	if not alert.is_empty():
		# Below the bar, when there is one.
		var under := 66.0 if float(_shown.get("condition", -1.0)) < 0.0 else 98.0
		var middle := AT + Vector2(SIZE.x * 0.5, SIZE.y + under)
		Vao.text(on, alert, middle, 36, Vao.INK, HORIZONTAL_ALIGNMENT_CENTER, 0.9)
	var condition: float = _shown.get("condition", -1.0)
	if condition >= 0.0:
		_paint_condition(on, condition)


func _paint_condition(on: Control, condition: float) -> void:
	var at := AT + Vector2(-20, SIZE.y + 14)
	const LONG := 300.0
	Vao.plate(on, at, Vector2(LONG + 130.0, 38), Color(Vao.NIGHT, 0.86))
	Vao.text(on, _shown.get("bar_label", Texts.CARGO), at + Vector2(24, 28), 24, Vao.MUTED)
	var from := at + Vector2(112, 12)
	Vao.plate(on, from, Vector2(LONG, 14), Color(Vao.INK, 0.16))
	var tone: Color = _shown.get("bar_tone", Vao.PRIMARY if condition > 0.5 else Vao.DANGER)
	if _before > condition:
		Vao.plate(on, from, Vector2(LONG * _before, 14), Vao.INK)
	if condition > 0.02:
		Vao.plate(on, from, Vector2(LONG * condition, 14), tone)


func _paint_count(on: Control) -> void:
	if _count_left <= 0.0:
		return
	var tone := Vao.PRIMARY if _count == Texts.GO else Vao.INK
	Vao.text(on, _count, Vector2(960, 480), 260, tone, HORIZONTAL_ALIGNMENT_CENTER, 1.0)
