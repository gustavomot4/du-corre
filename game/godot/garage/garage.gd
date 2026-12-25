# The garage: pick a car, a part, a colour or a regulation and see it, next to what
# it changes. The view model is DcGarage (Rust): this screen only shows it and sends back
# what the player picks.
extends Node3D

const Vao := preload("res://shared/ui/vao.gd")
const MenuList := preload("res://shared/ui/menu_list.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Trip := preload("res://shared/trip.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const Pager := preload("res://career/pager.gd")
const CareerTexts := preload("res://career/career_texts.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")
const Guide := preload("res://garage/garage_guide.gd")
const Card := preload("res://garage/garage_card.gd")
const ColorChart := preload("res://garage/color_chart.gd")
const Tabs := preload("res://garage/garage_tabs.gd")
const Models := preload("res://cars/models.gd")

## Before the name of what takes a colour, in the name of its page.
const TINT := "tint:"
const TABS_AT := Vector2(118, 40)
const LIST_AT := Vector2(64, 196)
const CHIPS_AT := Vector2(88, 206)
const ROW := Vector2(510, 48)
const ROW_TEXT := 31
const ROW_NOTE := 23
const COVERED := Vector2(0.33, 0.16)
## Top edge of the slanted panel under the menu.
const WIDE := 800.0
const FADE_S := 0.28
const BATTERED := 0.4
## The engine answers the pedal like one with a flywheel, not at once.
const REV_UP := 3.4
const REV_DOWN := 2.2

var _store: RefCounted
var _garage: RefCounted
## The DcCareer that pays for the parts; null in the free mode, where they are
## all the player's.
var _life: RefCounted
var _tab := "mechanics"
## Page that is open: empty for the first one of the tab, a slot, or a colour.
var _slot := ""
## Pages behind each row of the first page.
var _keys: Array[String] = []
var _slots_of := {}
var _tried := false
var _rev := 0.0
var _shot := ""
var _cutting := false
## The car on the page of cars that is in sight; empty for the one being driven.
var _looking_at := ""
var _panel: Control
var _plate: Control
var _card := Card.new()
var _tabs: Tabs
var _list: MenuList
var _chips: ColorChart
var _shade: ColorRect

@onready var _car: RigidBody3D = $Car
@onready var _camera: Camera3D = $Camera


func _ready() -> void:
	Soundtrack.of(get_tree()).call("arrive", "garage")
	_store = PlayerGarage.shared()
	_garage = _store.get("garage")
	if _garage == null:
		push_error("garage: DcGarage is missing; was the extension built?")
		return
	for group: Dictionary in _garage.call("groups"):
		_slots_of[group["key"]] = group["slots"]
	var career := PlayerCareer.active()
	_life = career.get("life") if career != null else null
	_store.call("dress", _car)
	_car.call("park")
	# The probe draws the room without the car, so the paint reflects the room.
	for part: Node in _car.find_children("*", "GeometryInstance3D", true, false):
		(part as GeometryInstance3D).layers = 2
	for model: Dictionary in _garage.call("cars"):
		Models.warm(model["id"])
	_build_screen()
	_camera.call("set_covered", COVERED)
	if _is_choosing():
		_tab = Guide.CARS
	# A battered car goes straight to the workshop.
	if _harm("mechanical") + _harm("bodywork") > BATTERED:
		_tab = Guide.REPAIR
	open_page("")
	_camera.call("jump")


func _build_screen() -> void:
	_shade = ColorRect.new()
	_shade.color = Color(0, 0, 0, 0)
	_shade.set_anchors_preset(Control.PRESET_FULL_RECT)
	_shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	$Screen.add_child(_shade)
	_panel = Vao.layer($Screen, _paint_panel)
	_plate = Vao.layer(_panel, _card.paint)
	_tabs = Tabs.new()
	_tabs.position = TABS_AT
	_tabs.fill(Guide.TABS)
	_tabs.picked.connect(open_tab)
	_panel.add_child(_tabs)
	_list = MenuList.new()
	_list.position = LIST_AT
	_list.row_size = ROW
	_list.text_size = ROW_TEXT
	_list.note_size = ROW_NOTE
	_list.add_theme_constant_override("separation", 0)
	_panel.add_child(_list)
	_chips = ColorChart.new()
	_chips.position = CHIPS_AT
	_panel.add_child(_chips)
	get_viewport().size_changed.connect(_fit)
	_fit()


func _physics_process(delta: float) -> void:
	if _garage == null:
		return
	var pedal := Input.get_joy_axis(0, JOY_AXIS_TRIGGER_RIGHT)
	if Input.is_physical_key_pressed(KEY_W):
		pedal = 1.0
	_rev = move_toward(_rev, pedal, (REV_UP if pedal > _rev else REV_DOWN) * delta)
	_car.call("set_controls", _rev, 0.0, 0.0, 1.0)


func _input(event: InputEvent) -> void:
	if _garage == null:
		return
	var aside := _side_of(event)
	if aside != 0:
		get_viewport().set_input_as_handled()
		open_tab(_tabs.beside(aside))
	elif event.is_action_pressed("ui_cancel"):
		get_viewport().set_input_as_handled()
		if _slot.is_empty():
			leave()
		else:
			open_page("")


func _side_of(event: InputEvent) -> int:
	if not event.is_pressed() or event.is_echo():
		return 0
	var key := event as InputEventKey
	if key != null:
		return int(key.physical_keycode == KEY_E) - int(key.physical_keycode == KEY_Q)
	var button := event as InputEventJoypadButton
	if button == null:
		return 0
	var index := button.button_index
	return int(index == JOY_BUTTON_RIGHT_SHOULDER) - int(index == JOY_BUTTON_LEFT_SHOULDER)


func leave() -> void:
	Trip.back(get_tree())


func open_tab(tab: String) -> void:
	_tab = tab
	_slot = ""
	_keys.clear()
	open_page("")


## Shows what fits a slot, the colours of something (`tint:` and its name) or, for an
## empty name, the first page of the tab.
func open_page(page: String) -> void:
	var came_from := _slot
	_slot = page
	if not page.is_empty():
		_tab = _tab_of(page)
	_list.clear()
	_chips.clear()
	_put_back()
	_card.now = _garage.call("figures")
	_card.then = _card.now
	_card.chart = ""
	_card.with_figures = _tab != Guide.PAINT and _tab != "cabin"
	_tabs.show_tab(_tab, _alarms())
	if page.begins_with(TINT):
		_fill_chart(page.trim_prefix(TINT))
	elif not page.is_empty():
		_fill_shelf(page)
	elif _tab == Guide.CARS:
		_fill_cars()
	elif _tab == Guide.TUNE:
		_fill_knobs()
	elif _tab == Guide.REPAIR:
		_fill_repairs()
	else:
		_fill_slots(came_from)
	_panel.queue_redraw()


func _tab_of(page: String) -> String:
	if page.begins_with(TINT):
		return Guide.TINTS[page.trim_prefix(TINT)][0]
	for tab: String in _slots_of:
		if page in _slots_of[tab]:
			return tab
	return _tab


func _alarms() -> Dictionary:
	return {Guide.REPAIR: true} if _harm("mechanical") + _harm("bodywork") > 0.0 else {}


func _fill_slots(came_from: String) -> void:
	_keys.clear()
	var tints: Array[String] = []
	for tint: String in Guide.TINTS:
		var needs: String = Guide.TINT_NEEDS.get(tint, "")
		var useful := needs.is_empty() or not str(_garage.call("installed", needs)).is_empty()
		if Guide.TINTS[tint][0] == _tab and useful:
			tints.append(TINT + tint)
	# Paint starts with the colour; elsewhere the colours come after the parts.
	if _tab == Guide.PAINT:
		_keys.append(tints.pop_front())
	_keys.append_array(Array(_slots_of[_tab] as PackedStringArray))
	_keys.append_array(tints)
	for key in _keys:
		var row := _list.add_entry(_title_of(key), _note_of.bind(key), open_page.bind(key))
		row.focus_entered.connect(_show_row.bind(key))
	_list.add_action(Guide.LEAVE, leave).focus_entered.connect(_show_row.bind(""))
	_list.focus_row(maxi(_keys.find(came_from), 0))


func _title_of(page: String) -> String:
	if page.begins_with(TINT):
		return Guide.TINTS[page.trim_prefix(TINT)][1]
	return Guide.SLOTS[page]


# A career that did not start yet: the first car is still to be picked.
func _is_choosing() -> bool:
	if _life == null:
		return false
	var others := func(model: Dictionary) -> bool:
		return PlayerCareer.stand_with(_garage, model["id"])["swap"]
	return (_garage.call("cars") as Array).any(others)


func _fill_cars() -> void:
	var here := 0
	for model: Dictionary in _garage.call("cars"):
		var id: String = model["id"]
		var title := (model["name"] as String).to_upper()
		var row := _list.add_entry(title, _note_of_car.bind(id), _take_car.bind(model))
		row.focus_entered.connect(_show_car.bind(model))
		if id == str(_garage.call("driving")):
			here = row.get_index()
	_list.add_action(Guide.LEAVE, leave).focus_entered.connect(_show_car.bind({}))
	_list.focus_row(here)


func _note_of_car(id: String) -> String:
	if str(_garage.call("driving")) == id:
		return Guide.DRIVING
	var stand := PlayerCareer.stand_with(_garage, id)
	if int(stand["yard_cents"]) > 0:
		return Guide.IN_YARD % _life.call("money", stand["yard_cents"])
	if stand["owned"]:
		return Guide.YOURS
	return Guide.SWAP if stand["swap"] else str(_life.call("money", stand["cents"]))


# The car itself comes through the dark, in _cut: nobody sees it being put together.
func _show_car(model: Dictionary) -> void:
	var driven := str(_garage.call("driving"))
	_looking_at = model.get("id", driven)
	_tried = _tried or _looking_at != driven
	_card.then = _garage.call("figures_of", _looking_at)
	_aim(Guide.CARS)
	if model.is_empty():
		_say("", "")
		return
	var stand := PlayerCareer.stand_with(_garage, _looking_at)
	var about: String = model["about"]
	if int(stand["yard_cents"]) > 0:
		about = Guide.YARD_ABOUT
	elif _is_choosing():
		about += "\n" + Guide.SWAP_ABOUT
	_say(Guide.MADE_IN % [model["brand"], model["year"]], about)


func _take_car(model: Dictionary) -> void:
	var id: String = model["id"]
	if id == str(_garage.call("driving")) or not _pays(PlayerCareer.take_car(_garage, id)):
		return
	_card.now = _garage.call("figures")
	_show_car(model)
	_list.refresh()
	_tabs.show_tab(_tab, _alarms())


# Whether the car in the room is not the one to be seen.
func _is_another() -> bool:
	return not _looking_at.is_empty() and str(_shown_look().get("car", "")) != _looking_at


func _shown_look() -> Dictionary:
	var body := _car.get_node("Body")
	return body.get("look") if "look" in body else {}


func _bring_car() -> void:
	if _looking_at == str(_garage.call("driving")):
		_store.call("dress", _car)
	else:
		_car.call("try_car", _garage, _looking_at)
		_dress(_garage.call("look_of", _looking_at))
	_car.call("park")


func _fill_shelf(slot: String) -> void:
	var here := str(_garage.call("installed", slot))
	var stock := {"id": "", "name": "Original", "brand": "", "about": Guide.STOCK_ABOUT[slot]}
	var picked := 0
	for part: Dictionary in [stock] + Array(_garage.call("shelf", slot)):
		var id: String = part["id"]
		var note := _note_of_part.bind(slot, part)
		var title := (part["name"] as String).to_upper()
		var row := _list.add_entry(title, note, _install.bind(slot, id))
		row.focus_entered.connect(_try.bind(slot, part))
		if id == here:
			picked = row.get_index()
	_list.focus_row(picked)


func _fill_chart(tint: String) -> void:
	var here := str(_garage.call("tint", tint))
	var picked := 0
	var chart: Array = _garage.call("chart", tint)
	if tint != "body":
		chart = [{"id": "", "name": "ORIGINAL", "color": null}] + chart
	for paint: Dictionary in chart:
		var id: String = paint["id"]
		var is_on := func() -> bool: return str(_garage.call("tint", tint)) == id
		var pick := _paint_it.bind(tint, paint)
		var chip := _chips.add_chip(paint["name"], paint["color"], is_on, pick)
		chip.focus_entered.connect(_try_color.bind(tint, paint))
		if id == here:
			picked = chip.get_index()
	_chips.focus_chip(picked)


func _fill_repairs() -> void:
	for what: String in Guide.REPAIRS:
		var title: String = Guide.REPAIRS[what]
		var row := _list.add_entry(title, _note_of_repair.bind(what), _mend.bind(what))
		row.focus_entered.connect(_show_repair.bind(what))
	_list.focus_row(0 if _harm("mechanical") > 0.0 or _harm("bodywork") <= 0.0 else 1)


func _fill_knobs() -> void:
	_card.chart_now = null
	var measured := {"dyno": _garage.call("dyno"), "gears": _garage.call("gears")}
	for i in (_garage.call("knobs") as Array).size():
		var knob: Dictionary = _garage.call("knobs")[i]
		var key: String = knob["key"]
		var read := func() -> Dictionary: return _dial_of(_garage.call("knobs")[i])
		var row := _list.add_dial(Guide.KNOBS[key][0], read, _turn.bind(i))
		row.focus_entered.connect(_show_knob.bind(i, measured))
		row.pressed.connect(_open_part_of.bind(i))
	_list.add_action(Guide.UNTUNE, _untune).focus_entered.connect(
		func() -> void:
			_aim(Guide.TUNE)
			_card.chart = ""
			_say(Guide.UNTUNE, Guide.UNTUNE_ABOUT)
	)
	_list.focus_first()


func _dial_of(knob: Dictionary) -> Dictionary:
	var about: Array = Guide.KNOBS[knob["key"]]
	if not bool(knob["ready"]):
		return {"text": Guide.LOCKED, "ready": false}
	var reach := float(knob["most"]) - float(knob["least"])
	var text := "%s %s" % [Card.number(knob["reading"], about[2]), about[1]]
	return {
		"text": text.strip_edges(),
		"at": (float(knob["step"]) - float(knob["least"])) / reach,
		"home": -float(knob["least"]) / reach,
		"ready": true,
	}


func _show_knob(index: int, measured: Dictionary) -> void:
	var knob: Dictionary = _garage.call("knobs")[index]
	var key: String = knob["key"]
	var slot: String = knob["slot"]
	var shot := slot if slot in ["wing", "brakes", "turbo"] else Guide.TUNE
	_aim("tires" if key == "pressure" else shot)
	var ready: bool = knob["ready"]
	_card.chart = Guide.CHARTS.get(key, "") if ready else ""
	if not _card.chart.is_empty():
		_card.chart_now = measured[_card.chart]
		_card.chart_then = _garage.call(_card.chart)
	var title: String = Guide.KNOBS[key][0]
	_say(title, Guide.KNOBS[key][3] if ready else Guide.LOCKED_ABOUT % Guide.SLOTS[slot])


func _turn(side: int, index: int) -> void:
	var knob: Dictionary = _garage.call("knobs")[index]
	var step := clampi(int(knob["step"]) + side, knob["least"], knob["most"])
	if not bool(knob["ready"]) or step == int(knob["step"]):
		return
	_garage.call("turn", knob["key"], step)
	_after_tuning()


func _open_part_of(index: int) -> void:
	var knob: Dictionary = _garage.call("knobs")[index]
	if not bool(knob["ready"]):
		open_page(knob["slot"])


func _untune() -> void:
	_garage.call("untune")
	_after_tuning()


func _after_tuning() -> void:
	_car.call("wear", _garage)
	_car.call("park")
	_dress(_garage.call("look"))
	_card.then = _garage.call("figures")
	if not _card.chart.is_empty():
		_card.chart_then = _garage.call(_card.chart)
	_list.refresh()
	_plate.queue_redraw()


# How bad it is, 0..1.
func _harm(what: String) -> float:
	return (_garage.call("harm") as Dictionary)[what]


func _note_of_repair(what: String) -> String:
	if _harm(what) <= 0.0:
		return "EM ORDEM"
	if _life == null:
		return "DE GRAÇA"
	return _life.call("money", _life.call("repair_cents", _garage, what))


func _show_repair(what: String) -> void:
	_aim(Guide.REPAIR)
	for verdict: Array in Guide.VERDICTS[what]:
		if _harm(what) >= verdict[0]:
			_say("", verdict[1])
			break


func _mend(what: String) -> void:
	if _harm(what) <= 0.0:
		return
	if _life != null and not _pays(_life.call("pay_repair", _garage, what)):
		return
	_garage.call("repair", what)
	_store.call("dress", _car)
	_car.call("park")
	_card.now = _garage.call("figures")
	_card.then = _card.now
	_list.refresh()
	_tabs.show_tab(_tab, _alarms())
	_show_repair(what)


func _note_of(page: String) -> Variant:
	if page.begins_with(TINT):
		var id := str(_garage.call("tint", page.trim_prefix(TINT)))
		for paint: Dictionary in _garage.call("chart", page.trim_prefix(TINT)):
			if paint["id"] == id:
				return paint["color"]
		return "ORIGINAL"
	var part := _part_on(page)
	return "ORIGINAL" if part.is_empty() else (part["name"] as String).to_upper()


# The part in a slot; empty for the original one.
func _part_on(slot: String) -> Dictionary:
	var id := str(_garage.call("installed", slot))
	for part: Dictionary in _garage.call("shelf", slot):
		if part["id"] == id:
			return part
	return {}


func _note_of_part(slot: String, part: Dictionary) -> String:
	if str(_garage.call("installed", slot)) == part["id"]:
		return CareerTexts.ON_CAR
	if _life == null or (part["id"] as String).is_empty():
		return ""
	if bool(_life.call("owns_part", part["id"])):
		return CareerTexts.OWNED
	return _life.call("money", int(part["price"]) * 100)


# Whether the player walks out with it. `missing` is in cents.
func _pays(missing: int) -> bool:
	if missing > 0:
		_say(CareerTexts.BROKE, CareerTexts.SHORT % _life.call("money", missing), true)
	else:
		_panel.queue_redraw()
	return missing <= 0


func _show_row(page: String) -> void:
	_aim(page)
	if page.is_empty():
		_say("", "")
	elif page.begins_with(TINT):
		var tint := page.trim_prefix(TINT)
		_say(_name_of_color(tint), "")
	else:
		var part := _part_on(page)
		_say(part.get("brand", ""), part.get("about", Guide.STOCK_ABOUT[page]))


func _name_of_color(tint: String) -> String:
	var id := str(_garage.call("tint", tint))
	for paint: Dictionary in _garage.call("chart", tint):
		if paint["id"] == id:
			return paint["name"]
	return "ORIGINAL"


func _try(slot: String, part: Dictionary) -> void:
	var id: String = part["id"]
	_tried = true
	_aim(slot)
	_card.then = _garage.call("figures_if", slot, id)
	_card.chart = Guide.CHARTS.get(slot, "")
	if not _card.chart.is_empty():
		_card.chart_now = _garage.call(_card.chart)
		_card.chart_then = _garage.call(_card.chart + "_if", slot, id)
	_car.call("try_on", _garage, slot, id)
	_car.call("park")
	_dress(_garage.call("look_if", slot, id))
	_say(part["brand"], part["about"])


func _install(slot: String, id: String) -> void:
	if _life != null and not _pays(_life.call("buy_part", _garage, id)):
		return
	if not bool(_garage.call("install", slot, id)):
		return
	_car.call("wear", _garage)
	_car.call("park")
	_card.now = _garage.call("figures")
	_card.then = _card.now
	if not _card.chart.is_empty():
		_card.chart_now = _card.chart_then
	_list.refresh()
	_plate.queue_redraw()


func _try_color(tint: String, paint: Dictionary) -> void:
	_tried = true
	_aim(TINT + tint)
	_dress(_garage.call("look_tinted", tint, paint["id"]))
	_say(paint["name"], _price_of_color(tint, paint["id"]))


func _price_of_color(tint: String, id: String) -> String:
	if id.is_empty():
		return Guide.TINTS[tint][2]
	if str(_garage.call("tint", tint)) == id:
		return "É a que está no carro."
	if bool(_garage.call("is_light", tint)):
		return "Trocar a luz é de graça."
	if _life == null:
		return ""
	if bool(_life.call("owns_paint", id)):
		return "Essa lata já é sua. Pinta o que quiser."
	return (
		"A lata sai por %s e pinta o carro todo." % _life.call("money", _life.call("paint_cents"))
	)


func _paint_it(tint: String, paint: Dictionary) -> void:
	var id: String = paint["id"]
	var is_free := id.is_empty() or bool(_garage.call("is_light", tint))
	if _life != null and not is_free and not _pays(_life.call("buy_paint", id)):
		return
	_garage.call("set_tint", tint, id)
	_chips.refresh()
	_say(paint["name"], _price_of_color(tint, id))


# Undoes what was only being tried.
func _put_back() -> void:
	if not _tried:
		return
	_tried = false
	_looking_at = str(_garage.call("driving"))
	if _is_another():
		# Whatever the page aims at next cuts to the player's car.
		return
	_store.call("dress", _car)
	_car.call("park")
	_dress(_garage.call("look"))


func _dress(look: Dictionary) -> void:
	var body := _car.get_node("Body")
	if body.has_method("dress"):
		body.call("dress", look)


# Takes the camera to a row, with the lamps and the light of the room that suit it.
func _aim(page: String) -> void:
	_shot = page
	($Workshop as Node).call("dim", Guide.LIT.get(page, 1.0))
	_car.get_node("Body").set("running_lights", Guide.LIT.has(page))
	if Guide.INSIDE.has(page) == bool(_camera.call("is_inside")) and not _is_another():
		_point()
	elif not _cutting:
		_cut()


# In and out of the car, or to another one, through the dark. The first time in, the
# cabin is still to be put together, and that is hidden here too.
func _cut() -> void:
	_cutting = true
	_shade.color.a = 1.0
	await get_tree().process_frame
	await get_tree().process_frame
	_cutting = false
	if not is_inside_tree():
		return
	if _is_another():
		_bring_car()
	_point()
	create_tween().tween_property(_shade, "color:a", 0.0, FADE_S).set_ease(Tween.EASE_IN)


func _point() -> void:
	var inside := Guide.INSIDE.has(_shot)
	var cabin := _car.get_node_or_null("Cabin")
	if cabin != null and cabin.has_method("visit") and inside != bool(_camera.call("is_inside")):
		cabin.call("visit", inside)
	if inside:
		var seat: Array = Guide.INSIDE[_shot]
		# Springs lift and drop the car, and the head goes with it. Each car seats its
		# driver somewhere else.
		var car := (_car as Node3D).global_transform
		if cabin != null and cabin.has_method("seat_offset"):
			car = car.translated_local(cabin.call("seat_offset"))
		_camera.call("look_inside", car * (seat[0] as Vector3), car * (seat[1] as Vector3))
		return
	var shot: Array = Guide.SHOTS.get(_shot, Guide.SHOTS[""])
	_camera.call("look", shot[0], shot[1], shot[2], shot[3])


func _say(head: String, about: String, alarm := false) -> void:
	_card.head = head
	_card.about = about
	_card.alarm = alarm
	_plate.queue_redraw()
	_panel.queue_redraw()


func _fit() -> void:
	var window := get_viewport().get_visible_rect().size
	var fit := minf(window.x / Vao.FRAME.x, window.y / Vao.FRAME.y)
	_panel.scale = Vector2(fit, fit)
	# A window that is not 16:9 keeps the menu on the left and centred in height.
	_panel.position.y = (window.y - Vao.FRAME.y * fit) * 0.5
	_panel.queue_redraw()


func _paint_panel(on: Control) -> void:
	var tall := Vao.FRAME.y
	var over := absf(on.position.y / maxf(on.scale.y, 0.01))
	var shape := PackedVector2Array(
		[
			Vector2(0, -over),
			Vector2(WIDE + over * Vao.SLANT, -over),
			Vector2(WIDE - (tall + over) * Vao.SLANT, tall + over),
			Vector2(0, tall + over)
		]
	)
	Vao.fill(on, shape, Color(Vao.NIGHT, 0.9))
	var title: String = "GARAGEM" if _slot.is_empty() else _title_of(_slot)
	Vao.text(on, title, Vector2(92, 172), 54, Vao.INK)
	Vao.text(on, _hint(), Vector2(92, 1050), 20, Vao.MUTED)
	if _life != null:
		var status: Dictionary = _life.call("status")
		Pager.paint_wallet(on, status, _life.call("money", status["balance_cents"]))


func _hint() -> String:
	if _tab == Guide.TUNE and _slot.is_empty():
		return "SETAS: REGULAR     ESC / B: SAIR"
	var verb := "INSTALAR" if _life == null else "COMPRAR"
	var back := "VOLTAR"
	if _tab == Guide.REPAIR:
		verb = "CONSERTAR"
	elif _tab == Guide.CARS:
		verb = "PEGAR"
	elif _slot.is_empty():
		verb = "ABRIR"
	if _slot.is_empty():
		back = "SAIR"
	return "ENTER / A: %s     ESC / B: %s     W / RT: ACELERAR" % [verb, back]
