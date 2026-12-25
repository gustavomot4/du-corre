# The strip of pictures along the bottom of every menu: left and right walk along it,
# the one in turn stands out, up and down turn its value when it has one, and confirming
# opens or takes it. Keyboard, controller and mouse do the same things. Coordinates are
# those of the design frame; the owner scales the layer it is on.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const Card := preload("res://shared/ui/photo_card.gd")
## The bottom edge of the cards, and how far one leans over the next.
const FLOOR := 984.0
const LAP := 38.0
const CHIP_LAP := 31.0
## The most a card at rest gives up for one more to fit without the strip sliding.
const MOST_NARROWER := 28.0
## Where a strip that starts on the left begins.
const LEFT := 62.0
const SIDE := 70.0
const RATE := 17.0
## Holding a stick or a directional button walks on after a while, s.
const HOLD_S := 0.42
const STEP_S := 0.12
const STEPS := {"ui_left": -1, "ui_right": 1, "ui_up": 1, "ui_down": -1}

## Centred, or starting on the left like the title screen.
var centered := true
## Cards of a colour chart instead of pictures.
var chips := false
## A few words beside the card in turn, and whether they are bad news.
var remark := "":
	set(value):
		remark = value
		queue_redraw()
var alarm := false:
	set(value):
		alarm = value
		queue_redraw()

var _refreshers: Array[Callable] = []
var _slide := 0.0
var _settled := false
## The action being held on a controller, and for how long more it waits.
var _held := ""
var _wait := 0.0


func _init() -> void:
	size = Vao.FRAME
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## Card that runs `action` when confirmed.
func add_action(title: String, action: Callable) -> Card:
	var card := Card.new()
	card.name = title.to_pascal_case().validate_node_name()
	card.title = title
	card.text = title
	card.chip = chips
	card.pressed.connect(action)
	card.gui_input.connect(_on_card_input.bind(card))
	card.focus_entered.connect(_on_turn)
	add_child(card)
	_settled = false
	return card


## Card with a short note. `read` returns a String or `{text, tone, on}`.
func add_entry(title: String, read: Callable, action: Callable) -> Card:
	var card := add_action(title, action)
	var reread := func() -> void:
		var said: Variant = read.call()
		card.note = said if said is Dictionary else {"text": said}
		card.text = ("%s: %s" % [title, card.note.get("text", "")]).trim_suffix(": ")
		card.queue_redraw()
	reread.call()
	_refreshers.append(reread)
	return card


## Card with a value that up and down turn, and confirming too. `read` returns its name;
## `step` receives -1 or 1.
func add_choice(title: String, read: Callable, step: Callable) -> Card:
	var change := func(way: int) -> void:
		step.call(way)
		refresh()
	var card := add_entry(title, read, change.bind(1))
	card.turn = change
	return card


## Reads every note again.
func refresh() -> void:
	for reread in _refreshers:
		reread.call()


## Takes every card away, to fill the strip again.
func clear() -> void:
	_refreshers.clear()
	remark = ""
	alarm = false
	_held = ""
	for child in get_children():
		remove_child(child)
		child.queue_free()


func focus_row(index: int) -> void:
	if get_child_count() > 0:
		(get_child(clampi(index, 0, get_child_count() - 1)) as Button).grab_focus()


func focus_title(title: String) -> void:
	for card: Card in get_children():
		if card.title == title:
			card.grab_focus()
			return


func focus_first() -> void:
	focus_row(0)


## Place of the card in turn; -1 for none.
func at_row() -> int:
	for card: Card in get_children():
		if card.has_focus():
			return card.get_index()
	return -1


## Arrives at once where it was sliding to, for a page that just opened.
func settle() -> void:
	_arrange(1.0)


func _process(delta: float) -> void:
	if not is_visible_in_tree():
		_held = ""
		return
	_repeat(delta)
	if not _settled:
		_arrange(1.0 - exp(-RATE * delta))


# Walks each card and the whole strip this share of the way to where they belong.
func _arrange(k: float) -> void:
	var turn_now := at_row()
	var moving := false
	var wide := 0.0
	var goal_wide := 0.0
	var goal_at := 0.0
	var narrower := _narrower()
	for card: Card in get_children():
		card.narrower = narrower
		var goal := 1.0 if card.get_index() == turn_now else 0.0
		card.grown = lerpf(card.grown, goal, k)
		if absf(card.grown - goal) < 0.004:
			card.grown = goal
		else:
			moving = true
		card.size = card.rest_size().lerp(card.full_size(), card.grown)
		card.z_index = 1 if card.get_index() == turn_now else 0
		var rest := card.rest_size().x - (CHIP_LAP if card.chip else LAP)
		if card.get_index() < turn_now:
			goal_at += rest
		goal_wide += card.full_size().x - LAP if goal > 0.0 else rest
		wide += card.size.x - _lap(card)
	var slide := _goal(goal_wide, goal_at, turn_now)
	_slide = lerpf(_slide, slide, k)
	if absf(_slide - slide) < 0.5:
		_slide = slide
	else:
		moving = true
	var x := _slide
	for card: Card in get_children():
		card.position = Vector2(x - _lap(card) * 0.5, FLOOR - card.size.y)
		x += card.size.x - _lap(card)
	_settled = not moving
	queue_redraw()


func _narrower() -> float:
	var resting := get_child_count() - 1
	if resting < 1 or chips:
		return 0.0
	var wide := Card.BIG.x - LAP + resting * (Card.SMALL.x - LAP)
	var each := (wide - Vao.FRAME.x + SIDE * 2.0) / resting
	return each if each > 0.0 and each <= MOST_NARROWER else 0.0


# A chip leans less, because it is not as tall.
func _lap(card: Card) -> float:
	return lerpf(CHIP_LAP, LAP, card.grown) if card.chip else LAP


# Where the strip begins: all of it in sight if it fits, or else the card in turn with
# its neighbours.
func _goal(wide: float, before: float, turn_now: int) -> float:
	var window := Vao.FRAME.x
	if wide <= window - SIDE * 2.0 or turn_now < 0:
		return (window - wide) * 0.5 if centered else LEFT + LAP * 0.5
	var in_turn := get_child(turn_now) as Card
	var middle := window * 0.5 - before - (in_turn.full_size().x - LAP) * 0.5
	return clampf(middle, window - SIDE - wide, SIDE)


func _on_turn() -> void:
	_settled = false


func _on_card_input(event: InputEvent, card: Card) -> void:
	var motion := event as InputEventMouseMotion
	if motion != null:
		# Only a hand moves the choice, never a card sliding under a mouse at rest.
		if _settled and motion.relative != Vector2.ZERO and motion.button_mask == 0:
			if not card.has_focus():
				card.grab_focus()
		return
	var click := event as InputEventMouseButton
	if click != null:
		var way := (
			int(click.button_index == MOUSE_BUTTON_WHEEL_DOWN)
			- int(click.button_index == MOUSE_BUTTON_WHEEL_UP)
		)
		if way != 0:
			if click.pressed:
				focus_row(at_row() + way)
			accept_event()
		return
	for action: String in STEPS:
		if _is_step(event, action):
			_step(action)
			get_viewport().set_input_as_handled()
			if event is InputEventJoypadMotion or event is InputEventJoypadButton:
				_held = action
				_wait = HOLD_S
			return


# A stick sends an event for every bit it moves; only the first one past the middle counts.
func _is_step(event: InputEvent, action: String) -> bool:
	if not event.is_action_pressed(action, true):
		return false
	return not event is InputEventJoypadMotion or Input.is_action_just_pressed(action)


func _step(action: String) -> void:
	var way: int = STEPS[action]
	var here := at_row()
	if action in ["ui_left", "ui_right"]:
		focus_row(here + way)
	elif here >= 0 and (get_child(here) as Card).turn.is_valid():
		(get_child(here) as Card).turn.call(way)


func _repeat(delta: float) -> void:
	if _held.is_empty():
		return
	if not Input.is_action_pressed(_held):
		_held = ""
		return
	_wait -= delta
	if _wait <= 0.0:
		_wait += STEP_S
		_step(_held)


func _draw() -> void:
	var here := at_row()
	if remark.is_empty() or here < 0:
		return
	var card := get_child(here) as Card
	var wide := Vao.width(remark, 30) + 56.0
	var at := card.position + Vector2(card.size.x - 24.0, 20.0)
	if at.x + wide > Vao.FRAME.x - 40.0:
		at.x = card.position.x + 58.0 - wide
	Vao.plate(self, at, Vector2(wide, 52), Color(Vao.NIGHT, 0.88))
	var tone := Vao.DANGER if alarm else Vao.SOFT
	Vao.text(self, remark, at + Vector2(30, 37), 30, tone)
