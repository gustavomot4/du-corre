# The big map, over the whole window, with the game stopped behind it. Shows the
# city and what is marked on it, and lets the player go around, trace a way to
# somewhere and keep points of their own. It says what was picked; the way
# itself is traced by city_map.gd.
extends CanvasLayer

## Trace a way to there. `exact` when it is one of the points.
signal aimed(at: Vector2, name: String, exact: bool)
signal dropped
signal closed

const Vao := preload("res://shared/ui/vao.gd")
const Kinds := preload("res://hud/map/map_kinds.gd")
const MapView := preload("res://city_map/map_view.gd")
const PlayerPoints := preload("res://city_map/player_points.gd")
const Texts := preload("res://city_map/map_texts.gd")

## Everything below is in frame pixels: speed of the pan and of the zoom, how
## far a wheel notch goes and the closest look, pixels per metre.
const PAN := 1100.0
const ZOOM_RATE := 1.7
const NOTCH := 1.25
const CLOSEST := 2.6
const FIRST_ZOOM := 0.42
const SMOOTH := 14.0
const DEAD := 0.2
## How fast the keys and the stick get the map going and stop it, and how fast
## it comes to rest after a throw, 1/s.
const PUSH := 11.0
const REST := 6.5
## A throw slower than this is a stop, frame pixels per second.
const STILL := 25.0
const FASTEST := 5200.0
## The mouse has to move this much before a press is a drag, window pixels.
const DRAG := 6.0
## The panel on the left, and the middle of what is left beside it.
const PANEL := 690.0
const MIDDLE := Vector2(1255, 520)
const LEFT := 124.0
const STRIP_Y := 1010.0
const LEGEND_Y := 492.0
const ROW := 50.0
## Under the cursor, a street this close gives its name, m.
const NAME_REACH_M := 45.0
## The street under the cursor and the drive to there are asked for this often, s.
const ASK_S := 0.08
const UNKNOWN := -1.0
const NO_WAY := -2.0
## Closer than this is where the car already is, m.
const HERE_M := 15.0
const CHOICE := Vector2(172, 132)
const CHOICE_Y := 812.0

## Gives the points to show, `{kind, at, name, about}`.
var gather := Callable()

var _world: Node3D
var _car: Node3D
var _view: MapView
## The panel in layers, so that only what changed is painted again: what stays,
## the place under the cursor, the commands and the kinds of a new point.
var _panel: Control
var _card: Control
var _hints: Control
var _choices: Control
var _card_said := ""
var _hints_said := ""
var _bounds := Rect2()
var _credit := ""
var _zoom := 0.0
var _want := 0.0
## Where the wheel or the keys zoom into, window pixels.
var _anchor := Vector2.ZERO
var _glide := Vector2.INF
## Window pixels per second the map still goes after it was let go, and what the
## hand did since the last frame.
var _speed := Vector2.ZERO
var _pulled := Vector2.ZERO
var _stirred := false
var _steered := false
var _by_mouse := true
var _by_pad := false
var _mouse := Vector2.ZERO
var _pressed_at := Vector2.INF
var _dragging := false
var _target_name := ""
var _due := false
var _asked := 0.0
## Metres to there by car; one of the two below before that is known.
var _far := UNKNOWN
var _street := ""
var _legend: Array[Dictionary] = []
var _legend_row := -1
var _tour := -1
## The place of a new point while the player says what it is, and which one is on.
var _placing := Vector2.INF
var _choice := 0
var _warning := ""


func _ready() -> void:
	# Over the name of the song, under the curtain.
	layer = 45
	process_mode = Node.PROCESS_MODE_ALWAYS
	visible = false
	_view = MapView.new()
	_view.closest = CLOSEST
	add_child(_view)
	_panel = Vao.layer(self, _paint)
	_card = Vao.layer(self, _paint_place)
	_hints = Vao.layer(self, _paint_hints)
	_choices = Vao.layer(self, _paint_choices)
	_choices.visible = false
	get_viewport().size_changed.connect(_fit)


func setup(world: Node3D, car: Node3D) -> void:
	_world = world
	_car = car
	_view.setup(world)
	var credits: PackedStringArray = world.call("attribution")
	_credit = credits[0] if not credits.is_empty() else ""
	for square: Rect2 in world.call("map_squares"):
		_bounds = square if _bounds.size == Vector2.ZERO else _bounds.merge(square)


func open(target: Vector2, target_name: String) -> void:
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	get_tree().paused = true
	visible = true
	# The map covers the whole window: the city behind it need not be drawn.
	get_viewport().disable_3d = true
	_warning = ""
	_placing = Vector2.INF
	_pressed_at = Vector2.INF
	_dragging = false
	_tour = -1
	_glide = Vector2.INF
	_speed = Vector2.ZERO
	_pulled = Vector2.ZERO
	_by_pad = not Input.get_connected_joypads().is_empty()
	_by_mouse = not _by_pad
	_mouse = get_viewport().get_mouse_position()
	_view.wake()
	_view.set_car(_car)
	_view.middle = Vector2(_car.global_position.x, _car.global_position.z)
	_view.target = target
	_target_name = target_name
	_fit()
	if _zoom <= 0.0:
		_zoom = FIRST_ZOOM * _view.ui
	_want = _zoom
	_view.zoom = _zoom
	reload()
	_view.refresh(true)
	_look()


func close() -> void:
	if not visible:
		return
	visible = false
	get_viewport().disable_3d = false
	get_tree().paused = false
	closed.emit()


func show_way(which: String, line: PackedVector2Array, tone: Color) -> void:
	_view.show_way(which, line, tone)
	if visible:
		_view.refresh()


func set_target(at: Vector2, name: String) -> void:
	_view.target = at
	_target_name = name
	if visible:
		reload()


## Nothing drives there.
func refuse() -> void:
	_say(Texts.NO_WAY)


## Reads the points again, after one came or went.
func reload() -> void:
	var points: Array[Dictionary] = []
	points.assign(gather.call())
	var on_a_point := false
	_legend.clear()
	var counts := {}
	for point in points:
		var row := Kinds.row_of(point["kind"])
		counts[row] = int(counts.get(row, 0)) + 1
		on_a_point = on_a_point or (point["at"] as Vector2).distance_to(_view.target) < 1.0
	if _view.target.is_finite() and not on_a_point:
		points.append({"kind": "target", "at": _view.target, "name": _target_name, "about": ""})
	for kind: String in Kinds.KINDS:
		var row := Kinds.row_of(kind)
		if counts.has(row) and not _legend.any(func(r: Dictionary) -> bool: return r["row"] == row):
			_legend.append({"row": row, "kind": kind, "count": counts[row]})
	_legend_row = mini(_legend_row, _legend.size() - 1)
	_view.show_points(points)
	_view.refresh()
	_panel.queue_redraw()


## What the cursor is on: a point, or an empty dictionary.
func under_cursor() -> Dictionary:
	return _view.points[_view.hover] if _view.hover >= 0 else {}


func _process(delta: float) -> void:
	if not visible:
		return
	var moved := _steer(delta) or _stirred
	_stirred = false
	moved = _coast(delta) or moved
	if _glide.is_finite():
		_view.middle = _view.middle.lerp(_glide, 1.0 - exp(-delta * SMOOTH * 0.7))
		moved = true
		if _view.middle.distance_to(_glide) * _zoom < 0.5:
			_glide = Vector2.INF
	if absf(_want / _zoom - 1.0) > 0.001:
		var held := _view.to_world(_anchor)
		_zoom *= pow(_want / _zoom, 1.0 - exp(-delta * SMOOTH))
		_view.zoom = _zoom
		_view.middle += held - _view.to_world(_anchor)
		moved = true
	if moved:
		_look(false)
	_asked += delta
	if _due and _asked > ASK_S and not _placing.is_finite():
		_ask()


# The stick, the keys and the triggers, held down.
func _steer(delta: float) -> bool:
	if _placing.is_finite():
		return false
	var push := Vector2(
		_held([KEY_D, KEY_RIGHT]) - _held([KEY_A, KEY_LEFT]),
		_held([KEY_S, KEY_DOWN]) - _held([KEY_W, KEY_UP])
	)
	var closer := _held([KEY_Z, KEY_EQUAL, KEY_KP_ADD]) - _held([KEY_X, KEY_MINUS, KEY_KP_SUBTRACT])
	var keys := push != Vector2.ZERO
	for pad in Input.get_connected_joypads():
		var stick := Vector2(
			Input.get_joy_axis(pad, JOY_AXIS_LEFT_X), Input.get_joy_axis(pad, JOY_AXIS_LEFT_Y)
		)
		if stick.length() > DEAD:
			push += stick
			_use_pad(true)
		var pull := Input.get_joy_axis(pad, JOY_AXIS_TRIGGER_RIGHT)
		pull -= Input.get_joy_axis(pad, JOY_AXIS_TRIGGER_LEFT)
		if absf(pull) > DEAD:
			closer += pull
			_use_pad(true)
	if keys:
		_use_pad(false)
	if closer != 0.0:
		_zoom_by(exp(closer * ZOOM_RATE * delta), _pointer())
	if push != Vector2.ZERO:
		_by_mouse = false
		_glide = Vector2.INF
		_tour = -1
		_view.focus = -1
		var full := push.limit_length(1.0) * PAN * _view.ui
		_speed = _speed.lerp(full, 1.0 - exp(-delta * PUSH))
		_steered = true
	else:
		_steered = false
	return closer != 0.0


# Goes on by itself: under the keys, or after the hand let go.
func _coast(delta: float) -> bool:
	if _dragging:
		# What the hand is doing now, not how it began.
		var now := -_pulled / maxf(delta, 0.001)
		_speed = _speed.lerp(now, 1.0 - exp(-delta * 24.0)).limit_length(FASTEST * _view.ui)
		_pulled = Vector2.ZERO
		return false
	if _speed == Vector2.ZERO:
		return false
	if not _steered:
		_speed *= exp(-delta * REST)
		if _speed.length() < STILL * _view.ui or _glide.is_finite() or _placing.is_finite():
			_speed = Vector2.ZERO
	_view.middle += _speed / _zoom * delta
	return true


static func _held(keys: Array) -> float:
	for key: Key in keys:
		if Input.is_physical_key_pressed(key):
			return 1.0
	return 0.0


func _input(event: InputEvent) -> void:
	if not visible:
		return
	if event is InputEventMouse:
		_on_mouse(event as InputEventMouse)
	elif event is InputEventKey or event is InputEventJoypadButton:
		if event.is_pressed() and not event.is_echo():
			_on_press(event)
	get_viewport().set_input_as_handled()


func _on_press(event: InputEvent) -> void:
	var button := event as InputEventJoypadButton
	var key := KEY_NONE
	if button == null:
		key = (event as InputEventKey).physical_keycode
		if key == KEY_NONE:
			key = (event as InputEventKey).keycode
	_use_pad(button != null)
	_warning = ""
	_panel.queue_redraw()
	_tell()
	if _placing.is_finite():
		_on_choice(event, key)
		return
	if button != null:
		match button.button_index:
			JOY_BUTTON_X:
				_by_mouse = false
				_mark()
			JOY_BUTTON_Y:
				_center_on_car()
			JOY_BUTTON_LEFT_SHOULDER:
				_visit(-1)
			JOY_BUTTON_RIGHT_SHOULDER:
				_visit(1)
			JOY_BUTTON_DPAD_UP:
				_legend_row = posmod(maxi(_legend_row, 0) - 1, maxi(_legend.size(), 1))
			JOY_BUTTON_DPAD_DOWN:
				_legend_row = posmod(_legend_row + 1, maxi(_legend.size(), 1))
			JOY_BUTTON_DPAD_LEFT, JOY_BUTTON_DPAD_RIGHT:
				_toggle(_legend_row)
			JOY_BUTTON_A:
				_by_mouse = false
				_aim()
			JOY_BUTTON_B, JOY_BUTTON_START:
				close()
		return
	match key:
		KEY_SPACE:
			_center_on_car()
		KEY_P:
			_mark()
		KEY_Q:
			_visit(-1)
		KEY_E:
			_visit(1)
		KEY_ENTER, KEY_KP_ENTER:
			_aim()
		KEY_ESCAPE, KEY_M:
			close()


func _on_mouse(event: InputEventMouse) -> void:
	_mouse = event.position
	var motion := event as InputEventMouseMotion
	if motion != null:
		_by_mouse = true
		if _pressed_at.is_finite() and _mouse.distance_to(_pressed_at) > DRAG:
			_dragging = true
		if _dragging:
			_glide = Vector2.INF
			_view.focus = -1
			_view.middle -= motion.relative / _zoom
			_pulled += motion.relative
		if _placing.is_finite():
			var over := _choice_at(_mouse)
			if over >= 0 and over != _choice:
				_choice = over
				_choices.queue_redraw()
			return
		# A mouse tells more often than the screen shows.
		_stirred = true
		return
	var click := event as InputEventMouseButton
	if click == null:
		return
	_by_mouse = true
	_use_pad(false)
	match click.button_index:
		MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN:
			if click.pressed and not _placing.is_finite():
				var into := click.button_index == MOUSE_BUTTON_WHEEL_UP
				_zoom_by(NOTCH if into else 1.0 / NOTCH, _mouse)
		MOUSE_BUTTON_RIGHT:
			if click.pressed:
				if _placing.is_finite():
					_stop_placing()
				elif not _on_panel(_mouse):
					_mark()
		MOUSE_BUTTON_LEFT:
			if click.pressed:
				_speed = Vector2.ZERO
				_pulled = Vector2.ZERO
				_pressed_at = (
					_mouse if not _on_panel(_mouse) and not _placing.is_finite() else Vector2.INF
				)
				return
			var still := not _dragging
			_dragging = false
			_pressed_at = Vector2.INF
			if still:
				_on_click()


func _on_click() -> void:
	_warning = ""
	_panel.queue_redraw()
	_tell()
	if _placing.is_finite():
		var over := _choice_at(_mouse)
		if over >= 0:
			_choice = over
			_place()
		else:
			_stop_placing()
	elif _on_panel(_mouse):
		_toggle(_legend_at(_mouse))
	else:
		_aim()


# --- What the player does


func _aim() -> void:
	_look()
	var point := under_cursor()
	if point.is_empty():
		aimed.emit(_view.to_world(_pointer()), _street, false)
	elif _is_target(point):
		dropped.emit()
		_say(Texts.DROPPED)
	else:
		aimed.emit(point["at"], point["name"], true)
	_due = true


# Takes the player's own point away, or asks what the new one is.
func _mark() -> void:
	_look()
	var point := under_cursor()
	var at := _view.to_world(_pointer())
	if not point.is_empty():
		at = point["at"]
		if Kinds.row_of(point["kind"]) == "own":
			PlayerPoints.shared().call("remove", at)
			_say(Texts.REMOVED)
			reload()
			_look()
			return
	_placing = at
	_street = str(point.get("name", _name_at(at)))
	_glide = at
	_view.placing = at
	_view.refresh()
	_choices.visible = true
	_choices.queue_redraw()
	_tell()


func _on_choice(event: InputEvent, key: Key) -> void:
	var own := Kinds.own()
	var button := event as InputEventJoypadButton
	var pad := button.button_index if button != null else JOY_BUTTON_INVALID
	if key in [KEY_A, KEY_LEFT, KEY_Q] or pad in [JOY_BUTTON_DPAD_LEFT, JOY_BUTTON_LEFT_SHOULDER]:
		_choice = posmod(_choice - 1, own.size())
	elif (
		key in [KEY_D, KEY_RIGHT, KEY_E]
		or pad in [JOY_BUTTON_DPAD_RIGHT, JOY_BUTTON_RIGHT_SHOULDER]
	):
		_choice = posmod(_choice + 1, own.size())
	elif key in [KEY_ENTER, KEY_KP_ENTER, KEY_SPACE, KEY_P] or pad in [JOY_BUTTON_A, JOY_BUTTON_X]:
		_place()
	elif key in [KEY_ESCAPE, KEY_M] or pad in [JOY_BUTTON_B, JOY_BUTTON_START]:
		_stop_placing()
	_choices.queue_redraw()


func _place() -> void:
	var kind := Kinds.own()[_choice]
	var kept: bool = PlayerPoints.shared().call("add", kind, _placing, _street)
	_stop_placing()
	reload()
	_look()
	_say(Texts.SAVED if kept else Texts.FULL)


func _stop_placing() -> void:
	_placing = Vector2.INF
	_view.placing = Vector2.INF
	_glide = Vector2.INF
	_choices.visible = false
	_look()


func _toggle(row: int) -> void:
	if row < 0 or row >= _legend.size():
		return
	var id: String = _legend[row]["row"]
	if _view.muted.has(id):
		_view.muted.erase(id)
	else:
		_view.muted[id] = true
	_view.refresh()
	_panel.queue_redraw()


# Goes from one point to the next, what matters most and is nearest first.
func _visit(way: int) -> void:
	var order: Array[int] = []
	for i in _view.points.size():
		if not _view.muted.has(Kinds.row_of(_view.points[i]["kind"])):
			order.append(i)
	if order.is_empty():
		return
	var here := Vector2(_car.global_position.x, _car.global_position.z)
	var worth := func(i: int) -> float:
		var point: Dictionary = _view.points[i]
		return int(Kinds.KINDS[point["kind"]]["rank"]) * 1e5 - here.distance_to(point["at"])
	order.sort_custom(func(a: int, b: int) -> bool: return worth.call(a) > worth.call(b))
	_tour = posmod(_tour + way if _tour >= 0 else (0 if way > 0 else -1), order.size())
	_by_mouse = false
	_view.focus = order[_tour]
	_glide = _view.points[order[_tour]]["at"]


func _center_on_car() -> void:
	_glide = Vector2(_car.global_position.x, _car.global_position.z)
	_tour = -1


func _zoom_by(times: float, at: Vector2) -> void:
	_want = clampf(_want * times, _farthest(), CLOSEST * _view.ui)
	_anchor = at
	# From afar, the whole city in the middle.
	if times < 1.0 and is_equal_approx(_want, _farthest()):
		_glide = _bounds.get_center()


## The whole city fits beside the panel.
func _farthest() -> float:
	var room := Vector2((Vao.FRAME.x - PANEL) * 1.08, Vao.FRAME.y * 0.94) * _view.ui
	return minf(room.x / maxf(_bounds.size.x, 1.0), room.y / maxf(_bounds.size.y, 1.0))


func _use_pad(on: bool) -> void:
	if on != _by_pad:
		_by_pad = on
		_panel.queue_redraw()
		_tell()


# --- What is under the cursor


func _pointer() -> Vector2:
	return _mouse if _by_mouse else _view.center


# After the view or the cursor moved: draws again and finds out what is there.
# While it moves, what is written on the panel follows a few times per second.
func _look(at_once := true) -> void:
	_view.middle = _view.middle.clamp(_bounds.position, _bounds.end)
	_view.zoom = _zoom
	var over := -1
	if not _placing.is_finite() and not (_by_mouse and _on_panel(_mouse)):
		over = _view.point_near(_pointer())
	_view.hover = over
	_view.aim = Vector2.INF if _by_mouse or over >= 0 else _view.center
	_view.refresh()
	_due = true
	if at_once and not _placing.is_finite():
		_street = _name_at(_view.to_world(_pointer()))
	_tell()


# The street under the cursor and the drive to there.
func _ask() -> void:
	_due = false
	_asked = 0.0
	_street = _name_at(_view.to_world(_pointer()))
	_measure()


func _name_at(at: Vector2) -> String:
	return _world.call("street_near", at, NAME_REACH_M)


func _measure() -> void:
	var point := under_cursor()
	var to: Vector2 = point.get("at", _view.to_world(_pointer()))
	var way: PackedVector3Array = _world.call(
		"way_to", _car.global_position, -_car.global_basis.z, to
	)
	_far = NO_WAY if way.is_empty() else 0.0
	for i in way.size() - 1:
		_far += way[i].distance_to(way[i + 1])
	_tell()


func _say(what: String) -> void:
	_warning = what
	_tell()


# Paints the card and the commands again when they have something new to say.
func _tell() -> void:
	var point := under_cursor()
	var card := "%s %s %s %d" % [point, _street, _warning, roundi(_far)]
	if card != _card_said:
		_card_said = card
		_card.queue_redraw()
	var hints := "%s %s %s" % [point.get("kind", ""), _by_pad, _is_target(point)]
	if hints != _hints_said:
		_hints_said = hints
		_hints.queue_redraw()


func _is_target(point: Dictionary) -> bool:
	return not point.is_empty() and (point["at"] as Vector2).distance_to(_view.target) < 1.0


# --- Painting


func _fit() -> void:
	for sheet: Control in [_panel, _card, _hints, _choices]:
		Vao.fit(sheet)
	var before := _view.ui
	_view.ui = _panel.scale.y
	_view.center = _to_window(MIDDLE)
	_zoom *= _view.ui / before
	_want *= _view.ui / before
	_anchor = _view.center
	if visible:
		_look()


func _to_window(at: Vector2) -> Vector2:
	return _panel.position + at * _panel.scale


func _to_frame(at: Vector2) -> Vector2:
	return (at - _panel.position) / _panel.scale


func _on_panel(at: Vector2) -> bool:
	var place := _to_frame(at)
	return place.x < PANEL - place.y * Vao.SLANT


func _legend_at(at: Vector2) -> int:
	var place := _to_frame(at)
	return floori((place.y - LEGEND_Y - 18.0) / ROW)


func _choice_box(index: int) -> Rect2:
	var wide := CHOICE.x * Kinds.own().size()
	return Rect2(Vector2(MIDDLE.x - wide * 0.5 + CHOICE.x * index, CHOICE_Y), CHOICE)


func _choice_at(at: Vector2) -> int:
	for i in Kinds.own().size():
		if _choice_box(i).has_point(_to_frame(at)):
			return i
	return -1


func _paint(on: Control) -> void:
	var over := absf(on.position.y / maxf(on.scale.y, 0.01))
	var far_left := -absf(on.position.x / maxf(on.scale.x, 0.01))
	var tall := Vao.FRAME.y + over
	var shape := PackedVector2Array(
		[
			Vector2(far_left, -over),
			Vector2(PANEL + over * Vao.SLANT, -over),
			Vector2(PANEL - tall * Vao.SLANT, tall),
			Vector2(far_left, tall)
		]
	)
	Vao.fill(on, shape, Vao.NIGHT)
	Vao.text(on, Texts.TITLE, Vector2(LEFT, 142), 76, Vao.INK)
	_paint_legend(on)
	# The streets are drawn from other people's data.
	if not _credit.is_empty():
		Vao.paragraph(on, _credit, Vector2(LEFT, 1006), 340, 18, Vao.MUTED)


# The card of whatever the cursor is on.
func _paint_place(on: Control) -> void:
	var point := under_cursor()
	var head := ""
	var tone := Vao.MUTED
	var title := _street
	var about := ""
	if not point.is_empty():
		var look: Dictionary = Kinds.KINDS[point["kind"]]
		head = look["title"]
		tone = look["tone"]
		title = point["name"]
		about = point.get("about", "")
	if title.is_empty():
		title = Texts.NOTHING
	Vao.text(on, head if not head.is_empty() else Texts.STREET, Vector2(LEFT, 210), 26, tone)
	var size := 46
	while size > 26 and Vao.width(title.to_upper(), size) > PANEL - 64.0 - LEFT:
		size -= 2
	Vao.text(on, title.to_upper(), Vector2(LEFT, 260), size, Vao.INK)
	var y := 304.0
	if not about.is_empty():
		Vao.text(on, about, Vector2(LEFT, y), 25, Vao.SOFT)
		y += 38.0
	if not _warning.is_empty():
		Vao.text(on, _warning, Vector2(LEFT, y), 28, Vao.OWN)
	elif _far != UNKNOWN:
		var words := Texts.BY_CAR % Texts.far(_far)
		if _far < HERE_M:
			words = Texts.NO_WAY if _far == NO_WAY else Texts.HERE
		Vao.text(on, words, Vector2(LEFT, y), 28, Vao.MUTED)


func _paint_legend(on: Control) -> void:
	Vao.text(on, Texts.LEGEND, Vector2(LEFT, LEGEND_Y), 24, Vao.MUTED)
	for i in _legend.size():
		var row: Dictionary = _legend[i]
		var y := LEGEND_Y + 18.0 + ROW * (i + 0.5)
		var off: bool = _view.muted.has(row["row"])
		var alpha := 0.35 if off else 1.0
		if _by_pad and i == _legend_row:
			Vao.plate(on, Vector2(LEFT - 34, y - 23), Vector2(430, 46), Color(Vao.CARD))
		Kinds.paint(on, row["kind"], Vector2(LEFT + 20, y), 17.0, alpha)
		var own: bool = row["row"] == "own"
		var title: String = Texts.YOUR_POINTS if own else Kinds.KINDS[row["kind"]]["title"]
		Vao.text(on, title, Vector2(LEFT + 58, y + 10), 28, Color(Vao.INK, alpha))
		if off:
			var wide := Vao.width(title, 28)
			on.draw_line(
				Vector2(LEFT + 54, y), Vector2(LEFT + 62 + wide, y), Color(Vao.MUTED, 0.8), 3.0
			)


func _paint_hints(on: Control) -> void:
	var from := PANEL - STRIP_Y * Vao.SLANT + 34.0
	var wide := Vao.FRAME.x + 400.0
	# Its leaning end lies on the one of the panel.
	Vao.plate(on, Vector2(from - 36.0 - 400.0 * Vao.SLANT, STRIP_Y), Vector2(wide, 400), Vao.NIGHT)
	var point := under_cursor()
	var x := from + 34.0
	for hint: Array in Texts.HINTS:
		var what: String = hint[0]
		if not point.is_empty():
			if what == Texts.SET_WAY and _is_target(point):
				what = Texts.DROP_WAY
			elif what == Texts.ADD_POINT and Kinds.row_of(point["kind"]) == "own":
				what = Texts.DROP_POINT
		var with: String = hint[2 if _by_pad else 1]
		Vao.text(on, with, Vector2(x, 1053), 21, Vao.SOFT)
		x += Vao.width(with, 21) + 10.0
		Vao.text(on, what, Vector2(x, 1053), 21, Vao.INK)
		x += Vao.width(what, 21) + 28.0


func _paint_choices(on: Control) -> void:
	var own := Kinds.own()
	var first := _choice_box(0)
	var wide := CHOICE.x * own.size()
	Vao.plate(
		on,
		first.position - Vector2(70, 78),
		Vector2(wide + 140, CHOICE.y + 100),
		Color(Vao.NIGHT, 0.97)
	)
	var middle := HORIZONTAL_ALIGNMENT_CENTER
	Vao.text(on, Texts.WHAT_IS_IT, Vector2(MIDDLE.x, CHOICE_Y - 26), 30, Vao.INK, middle)
	for i in own.size():
		var box := _choice_box(i)
		var at := box.get_center()
		if i == _choice:
			Vao.plate(on, box.position + Vector2(-8, 0), box.size + Vector2(16, 0), Vao.CARD)
		Kinds.paint(on, own[i], at - Vector2(0, 20), 34.0 if i == _choice else 26.0)
		var tone := Vao.INK if i == _choice else Vao.MUTED
		Vao.text(on, Kinds.KINDS[own[i]]["title"], at + Vector2(0, 50), 23, tone, middle)
