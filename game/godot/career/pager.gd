# The pager: who is calling, for what and for how much. The game stops while it
# is open. It only shows what DcCareer (Rust) offers and says what was picked.
extends CanvasLayer

signal delivery_picked(index: int)
signal race_picked(index: int)
signal track_picked
signal wait_picked
signal drop_picked

const Vao := preload("res://shared/ui/vao.gd")
const MenuList := preload("res://shared/ui/menu_list.gd")
const Texts := preload("res://career/career_texts.gd")
const WaySheet := preload("res://career/way_sheet.gd")
const LIST_AT := Vector2(96, 250)
const WIDE := 980.0

var _life: RefCounted
var _world: Node3D
var _car: Node3D
## What the driver sees on the glass, out of the way while the pager is open.
## The first is the HUD, which has the map.
var _glass: Array[CanvasLayer] = []
var _shade: ColorRect
var _panel: Control
var _list: MenuList
var _sheet: WaySheet
var _status := {}
## Under the list: a heading, a line in the customer's words and pairs of label
## and value.
var _head := ""
var _about := ""
var _facts: Array = []
var _warning := ""


func _ready() -> void:
	layer = 20
	process_mode = Node.PROCESS_MODE_ALWAYS
	_shade = ColorRect.new()
	_shade.color = Color(Vao.SHADE, 0.55)
	_shade.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(_shade)
	_panel = Vao.layer(self, _paint)
	_sheet = WaySheet.new()
	_panel.add_child(_sheet)
	_list = MenuList.new()
	_list.position = LIST_AT
	_panel.add_child(_list)
	get_viewport().size_changed.connect(_fit)
	_fit()
	visible = false


func setup(life: RefCounted, world: Node3D, car: Node3D, glass: Array[CanvasLayer]) -> void:
	_life = life
	_world = world
	_car = car
	_glass = glass


func open() -> void:
	var map: Variant = _glass[0].get("map")
	if map != null:
		_sheet.set_streets(map.streets_mesh())
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	get_tree().paused = true
	_show_glass(false)
	visible = true
	_fill()


func close() -> void:
	visible = false
	_show_glass(true)
	get_tree().paused = false


func _show_glass(on: bool) -> void:
	for sheet in _glass:
		sheet.visible = on


func _input(event: InputEvent) -> void:
	if not visible:
		return
	if (
		event.is_action_pressed("ui_cancel")
		or event.is_action_pressed("dc_pause")
		or (event is InputEventKey and event.is_action_pressed("dc_pager"))
	):
		close()
		get_viewport().set_input_as_handled()


func _fill() -> void:
	_status = _life.call("status")
	_warning = ""
	_list.clear()
	var job: Dictionary = _life.call("delivery")
	if job.is_empty():
		_fill_offers()
	else:
		var drop := _list.add_action(Texts.DROP, _pick.bind(drop_picked))
		drop.focus_entered.connect(_describe_running.bind(job))
	var leave := _list.add_action(Texts.CLOSE, close)
	leave.focus_entered.connect(_describe_rest)
	_list.focus_first()
	_panel.queue_redraw()


func _fill_offers() -> void:
	var at := _car.global_position
	var ahead := -_car.global_basis.z
	var jobs: Array = _life.call("deliveries", _world, at, ahead)
	for i in jobs.size():
		var job: Dictionary = jobs[i]
		var row := _list.add_entry(
			(job["cargo"] as String).to_upper(),
			_money.bind(job["pay_cents"]),
			_pick.bind(delivery_picked, i)
		)
		row.focus_entered.connect(_describe_delivery.bind(job, i))
	var races: Array = _life.call("races", _world, at, ahead)
	for i in races.size():
		var race: Dictionary = races[i]
		var title: String = Texts.AGAIN if race["again"] else Texts.RACE
		var row := _list.add_entry(
			title % (race["name"] as String).to_upper(),
			_money.bind(race["stake_cents"]),
			_pick_race.bind(race, i)
		)
		row.set_meta("tone", Vao.DANGER)
		row.focus_entered.connect(_describe_race.bind(race, i))
	if bool(_status["track_open"]):
		var cost: int = _life.call("track_cents")
		var track := _list.add_entry(Texts.TRACK_DAY, _money.bind(cost), _pick_track.bind(cost))
		track.focus_entered.connect(_describe_track)
	var night: bool = _status["night"]
	var sleep := _list.add_action(
		Texts.WAIT_MORNING if night else Texts.WAIT_NIGHT, _pick.bind(wait_picked)
	)
	sleep.focus_entered.connect(_describe_wait)


func _money(cents: int) -> String:
	return _life.call("money", cents)


func _pick(choice: Signal, index := -1) -> void:
	close()
	if index < 0:
		choice.emit()
	else:
		choice.emit(index)


func _pick_race(race: Dictionary, index: int) -> void:
	if _affords(race["stake_cents"]):
		_pick(race_picked, index)


func _pick_track(cost: int) -> void:
	if _affords(cost):
		_pick(track_picked)


func _affords(cents: int) -> bool:
	var short: int = cents - int(_status["balance_cents"])
	if short <= 0:
		return true
	_warning = Texts.SHORT % _money(short)
	_panel.queue_redraw()
	return false


func _describe_delivery(job: Dictionary, index: int) -> void:
	var kind: String = Texts.KINDS[job["kind"]]
	if "%d" in kind:
		kind = kind % int(job["kg"])
	_say(
		kind,
		job["about"],
		[
			[Texts.PICK_UP, (job["pickup"] as String).to_upper()],
			[Texts.TAKE, (job["drop"] as String).to_upper()],
			["", "%s   %s" % [_far(job["length_m"]), clock(job["deadline_s"])]],
			[Texts.TIP, Texts.UP_TO % _money(job["tip_cents"])],
		]
	)
	_show_ways(false, index, Vao.PRIMARY)


func _describe_running(job: Dictionary) -> void:
	_say(Texts.DROP_ABOUT, "", [[Texts.TAKE, (job["drop"] as String).to_upper()]])
	var way: PackedVector3Array = _life.call(
		"way", _world, _car.global_position, -_car.global_basis.z
	)
	_sheet.present(PackedVector3Array(), way, _car, Vao.PRIMARY)


func _describe_race(race: Dictionary, index: int) -> void:
	_say(
		"",
		"“%s”" % race["talk"],
		[
			[Texts.START, (race["street"] as String).to_upper()],
			[Texts.FINISH, (race["finish"] as String).to_upper()],
			["", _far(race["length_m"])],
			[Texts.STAKE, _money(race["stake_cents"])],
		]
	)
	_show_ways(true, index, Vao.DANGER)


func _describe_track() -> void:
	var facts := []
	for medal: Dictionary in _life.call("medals"):
		facts.append(
			[
				Texts.MEDALS[medal["key"]],
				"%s   %s" % [clock(medal["time_s"], true), _money(medal["prize_cents"])]
			]
		)
	var best: float = _status["best_lap_s"]
	if best > 0.0:
		facts.append([Texts.BEST, clock(best, true)])
	_say("", Texts.TRACK_ABOUT, facts)
	_show_nothing()


func _describe_wait() -> void:
	var night: bool = _status["night"]
	_say("", Texts.WAIT_MORNING_ABOUT if night else Texts.WAIT_NIGHT_ABOUT, _rival_facts())
	_show_nothing()


func _describe_rest() -> void:
	_say("", "", _rival_facts())
	_show_nothing()


func _rival_facts() -> Array:
	var next: Dictionary = _life.call("out_of_reach")
	if next.is_empty():
		return []
	return [["", Texts.NEXT_RIVAL % [next["name"], next["respect"], _status["respect"]]]]


func _show_ways(is_race: bool, index: int, tone: Color) -> void:
	var ways: Dictionary = _life.call(
		"preview", _world, _car.global_position, -_car.global_basis.z, is_race, index
	)
	var none := PackedVector3Array()
	_sheet.present(ways.get("approach", none), ways.get("way", none), _car, tone)


func _show_nothing() -> void:
	_sheet.present(PackedVector3Array(), PackedVector3Array(), _car, Vao.PRIMARY)


func _say(head: String, about: String, facts: Array) -> void:
	_head = head
	_about = about
	_facts = facts
	_warning = ""
	_panel.queue_redraw()


func _far(metres: float) -> String:
	return "%s KM" % String.num(metres / 1000.0, 1).pad_decimals(1).replace(".", ",")


## Minutes and seconds, with hundredths for lap times.
static func clock(seconds: float, fine := false) -> String:
	var whole := maxf(seconds, 0.0)
	var minutes := int(whole / 60.0)
	if not fine:
		var left := ceili(whole)
		return "%d:%02d" % [left / 60, left % 60]
	return ("%d:%05.2f" % [minutes, whole - minutes * 60.0]).replace(".", ",")


func _fit() -> void:
	Vao.fit(_panel)


func _paint(on: Control) -> void:
	var over := absf(on.position.y / maxf(on.scale.y, 0.01))
	var tall := Vao.FRAME.y
	var far_left := -absf(on.position.x / maxf(on.scale.x, 0.01))
	var shape := PackedVector2Array(
		[
			Vector2(far_left, -over),
			Vector2(WIDE + over * Vao.SLANT, -over),
			Vector2(WIDE - (tall + over) * Vao.SLANT, tall + over),
			Vector2(far_left, tall + over)
		]
	)
	Vao.fill(on, shape, Color(Vao.NIGHT, 0.95))
	Vao.text(on, Texts.PAGER, Vector2(124, 142), 76, Vao.INK)
	if _status.is_empty():
		return
	var now := (
		"%s   %s   %s   %s"
		% [
			Texts.DAY % _status["day"],
			_status["clock"],
			Texts.NIGHT if _status["night"] else Texts.MORNING,
			Texts.WEATHERS[_status["weather"]]
		]
	)
	Vao.text(on, now, Vector2(126, 196), 27, Vao.MUTED)
	paint_wallet(on, _status, _money(_status["balance_cents"]))
	_paint_details(on)


func _paint_details(on: Control) -> void:
	var y := LIST_AT.y + _list.get_child_count() * (MenuList.ROW.y + 4.0) + 44.0
	if not _warning.is_empty():
		Vao.text(on, _warning.to_upper(), Vector2(124, y), 30, Vao.DANGER)
		return
	if not _head.is_empty():
		Vao.text(on, _head, Vector2(124, y), 27, Vao.SOFT)
		y += 38.0
	if not _about.is_empty():
		y += Vao.paragraph(on, _about, Vector2(124, y - 24), 600, 26, Vao.INK) + 22.0
	for fact: Array in _facts:
		if (fact[0] as String).is_empty() and (fact[1] as String).length() > 32:
			Vao.paragraph(on, fact[1], Vector2(124, y - 24), 600, 24, Vao.MUTED)
			y += 70.0
			continue
		Vao.text(on, fact[0], Vector2(124, y), 24, Vao.MUTED)
		Vao.text(on, fact[1], Vector2(276, y), 29, Vao.INK)
		y += 41.0


## Balance, respect and points on the licence in the top right corner, the same on every screen.
static func paint_wallet(on: Control, status: Dictionary, money: String) -> void:
	var right := HORIZONTAL_ALIGNMENT_RIGHT
	var respect := "%s %d" % [Texts.RESPECT, status["respect"]]
	var wide := maxf(Vao.width(money, 68), Vao.width(respect, 28)) + 116.0
	var points: int = status["licence"]
	var tall := 178.0 if points > 0 else 136.0
	Vao.plate(on, Vector2(1872.0 - wide, 50), Vector2(wide, tall), Color(Vao.NIGHT, 0.86))
	Vao.text(on, money, Vector2(1824, 124), 68, Vao.INK, right)
	Vao.text(on, respect, Vector2(1814, 166), 28, Vao.SOFT, right)
	if points > 0:
		var licence := Texts.LICENCE % [points, status["licence_limit"]]
		Vao.text(on, licence, Vector2(1804, 208), 28, Vao.DANGER, right)
