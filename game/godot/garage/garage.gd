# The garage: a strip of pictures along the bottom and the car above it. Pick a car, a
# part, a colour or a regulation and see it on. The view model is DcGarage (Rust): this
# screen only shows it and sends back what the player picks.
extends Node3D

const Film := preload("res://shared/graphics/film.gd")
const Vao := preload("res://shared/ui/vao.gd")
const StripMenu := preload("res://shared/ui/strip_menu.gd")
const Card := preload("res://shared/ui/photo_card.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const Wallet := preload("res://shared/career/wallet.gd")
const Trip := preload("res://shared/trip.gd")
const CareerTexts := preload("res://career/career_texts.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")
const Guide := preload("res://garage/garage_guide.gd")
const Pictures := preload("res://garage/garage_pictures.gd")
const PhotoBooth := preload("res://garage/photo_booth.gd")
const Models := preload("res://cars/models.gd")

const TITLE := "GARAGEM"
## Share of the height that the strip covers; the car is centred in the rest.
const COVERED := Vector2(0.0, 0.3)
## The shots of the guide were framed for the whole height, and the close ones want more
## room. The far ones have the wall right behind them.
const FURTHER := 1.14
const FAR := 5.6
const FADE_S := 0.28
const BATTERED := 0.4
## Where the lamp of Guide.FILL stands: this far from what is in sight and above it, m.
const FILL_AWAY := 1.5
const FILL_UP := 0.25
## The engine answers the pedal like one with a flywheel, not at once.
const REV_UP := 3.4
const REV_DOWN := 2.2
## Where the words about what is in turn go, under the names of the pages.
const WORDS_AT := Vector2(96, 142)

## How much of the colours of the night the room gets, lit by tubes as it is.
const FILM := 0.6

var _store: RefCounted
var _garage: RefCounted
## The DcCareer that pays for the parts; null in the free mode, where they are
## all the player's.
var _life: RefCounted
## Page that is open: empty for the first one, a slot, `tint:` or `knobs:` and a name,
## Guide.CARS or Guide.REPAIR.
var _page := ""
var _group := Guide.CARS
## The page each group was left on.
var _last := {}
## What the car does, and what it would do with what is in turn.
var _now := {}
var _then := {}
## A few words in the voice of the game about what is in turn, and who made it.
var _brand := ""
var _about := ""
var _tried := false
var _rev := 0.0
var _shot := ""
var _cutting := false
## The car on the page of cars that is in sight; empty for the one being driven.
var _looking_at := ""
var _menu := StripMenu.new()
var _booth := PhotoBooth.new()
var _shade: ColorRect
var _fill := SpotLight3D.new()

@onready var _car: RigidBody3D = $Car
@onready var _camera: Camera3D = $Camera
@onready var _floor: SubViewport = $FloorMirror


func _ready() -> void:
	Soundtrack.of(get_tree()).call("arrive", "garage")
	_store = PlayerGarage.shared()
	_garage = _store.get("garage")
	if _garage == null:
		push_error("garage: DcGarage is missing; was the extension built?")
		return
	var career := PlayerCareer.active()
	_life = career.get("life") if career != null else null
	_store.call("dress", _car)
	_car.call("park")
	# The probe draws the room without the car, so the paint reflects the room.
	for part: Node in _car.find_children("*", "GeometryInstance3D", true, false):
		(part as GeometryInstance3D).layers = 2
	for model: Dictionary in _garage.call("cars"):
		Models.warm(model["id"])
	_fill.light_color = Color(0.92, 0.95, 1.0)
	_fill.spot_range = 4.0
	_fill.spot_angle = 24.0
	_fill.light_specular = 0.0
	add_child(_fill)
	add_child(_booth)
	_booth.setup(_garage)
	var air := ($WorldEnvironment as WorldEnvironment).environment
	air.adjustment_color_correction = Film.table(FILM)
	_floor.call("dress", air)
	$Graphics.connect("applied", _on_graphics)
	_on_graphics($Graphics.get("look"))
	_build_screen()
	_camera.call("set_covered", COVERED)
	# A battered car goes straight to the workshop.
	if _all_harm() > BATTERED:
		_group = Guide.REPAIR
	open_page(Guide.CARS if _is_choosing() else "")
	_camera.call("jump")


func _on_graphics(look: Dictionary) -> void:
	var share: float = look["floor_mirror"]
	_floor.set("share", share)
	($Workshop as Node).call("polish", _floor.get_texture() if share > 0.0 else null)


func _build_screen() -> void:
	_shade = ColorRect.new()
	_shade.color = Color(0, 0, 0, 0)
	_shade.set_anchors_preset(Control.PRESET_FULL_RECT)
	_shade.mouse_filter = Control.MOUSE_FILTER_IGNORE
	$Screen.add_child(_shade)
	_menu.painter = _paint
	_menu.turned.connect(open_page)
	$Screen.add_child(_menu)


func _physics_process(delta: float) -> void:
	if _garage == null:
		return
	var pedal := Input.get_joy_axis(0, JOY_AXIS_TRIGGER_RIGHT)
	if Input.is_physical_key_pressed(KEY_W):
		pedal = 1.0
	_rev = move_toward(_rev, pedal, (REV_UP if pedal > _rev else REV_DOWN) * delta)
	_car.call("set_controls", _rev, 0.0, Guide.TURNED.get(_page, 0.0), 1.0)


func _input(event: InputEvent) -> void:
	if _garage == null:
		return
	if event.is_action_pressed("ui_cancel"):
		if _page.is_empty():
			leave()
		else:
			open_page("")
	elif not _menu.turn_page(event):
		return
	get_viewport().set_input_as_handled()


func leave() -> void:
	Trip.back(get_tree())


## Page in sight, as in `_page`.
func page() -> String:
	return _page


# --- Pages


## Shows what fits a slot, the colours of something, some regulations, the cars, the
## workshop or, for an empty name, the first page.
func open_page(page: String) -> void:
	_page = page
	if not page.is_empty():
		_group = _group_of(page)
		_last[_group] = page
	var strip := _menu.strip
	strip.clear()
	strip.chips = page.begins_with(Guide.TINT)
	_booth.forget()
	_put_back()
	_now = _garage.call("figures")
	_then = _now
	_brand = ""
	_about = ""
	if page.is_empty():
		_menu.tabs.show_tabs({"home": TITLE}, "home")
		_fill_groups()
	else:
		_menu.tabs.show_tabs(_tabs_of(_group), page)
		if page == Guide.CARS:
			_fill_cars()
		elif page == Guide.REPAIR:
			_fill_repairs()
		elif page.begins_with(Guide.TINT):
			_fill_chart(page.trim_prefix(Guide.TINT))
		elif page.begins_with(Guide.KNOB_PAGE):
			_fill_knobs(page)
		else:
			_fill_shelf(page)
	strip.settle()
	_menu.queue_redraw()


func _group_of(page: String) -> String:
	for group: String in Guide.GROUPS:
		if page in Guide.GROUPS[group][1]:
			return group
	return _group


# The pages of a group that have something to do now.
func _tabs_of(group: String) -> Dictionary:
	var tabs := {}
	for page: String in Guide.GROUPS[group][1]:
		if page.begins_with(Guide.TINT):
			var tint := page.trim_prefix(Guide.TINT)
			var needs: String = Guide.TINT_NEEDS.get(tint, "")
			if needs.is_empty() or not str(_garage.call("installed", needs)).is_empty():
				tabs[page] = Guide.TINTS[tint][0]
		elif page.begins_with(Guide.KNOB_PAGE):
			# It waits for a part that can be regulated. The ready ones come first.
			if _knobs_of(page)[0]["ready"]:
				tabs[page] = Guide.TUNE_TITLE
		elif page in [Guide.CARS, Guide.REPAIR]:
			tabs[page] = Guide.GROUPS[group][0]
		elif (_garage.call("shelf", page) as Array).any(_is_offered.bind(page)):
			tabs[page] = Guide.slot_title(page, _garage.call("driving"))
	return tabs


func _show_hints(verb: String) -> void:
	var back := open_page.bind("") if not _page.is_empty() else leave
	var hints := [
		["W", "RT", "ACELERAR", Callable()],
		["ESC", "B", "VOLTAR" if not _page.is_empty() else "SAIR", back],
	]
	if not verb.is_empty():
		hints.insert(1, ["ENTER", "A", verb, Callable()])
	if _page.begins_with(Guide.KNOB_PAGE):
		hints.insert(1, ["SETAS", "DIREC.", "REGULAR", Callable()])
	_menu.hints.show_hints(hints)


func _fill_groups() -> void:
	for group: String in Guide.GROUPS:
		if group == Guide.REPAIR and _all_harm() <= 0.0:
			continue
		var card := _menu.strip.add_action(Guide.GROUPS[group][0], _open_group.bind(group))
		card.picture = _booth.of_group(group)
		card.focus_entered.connect(_show_group.bind(group))
	_menu.strip.focus_title(Guide.GROUPS[_group][0])
	if _menu.strip.at_row() < 0:
		_menu.strip.focus_first()


func _open_group(group: String) -> void:
	var tabs := _tabs_of(group)
	var page: String = _last.get(group, "")
	open_page(page if tabs.has(page) else str(tabs.keys()[0]))


func _show_group(group: String) -> void:
	_group = group
	_aim(Guide.GROUP_SHOTS[group])
	_show_hints("ABRIR")


# --- Cars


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
		var card := _menu.strip.add_entry(title, _note_of_car.bind(id), _take_car.bind(model))
		card.picture = _booth.of_car(id)
		card.focus_entered.connect(_show_car.bind(model))
		if id == str(_garage.call("driving")):
			here = card.get_index()
	_menu.strip.focus_row(here)


func _note_of_car(id: String) -> Dictionary:
	if str(_garage.call("driving")) == id:
		return {"text": Guide.DRIVING, "tone": Vao.SOFT, "on": true}
	var stand := PlayerCareer.stand_with(_garage, id)
	if int(stand["yard_cents"]) > 0:
		return {"text": Guide.IN_YARD % _money(stand["yard_cents"]), "tone": Vao.DANGER}
	if stand["owned"]:
		return {"text": Guide.YOURS if _life != null else "", "tone": Vao.SOFT}
	if stand["swap"]:
		return {"text": Guide.SWAP, "tone": Vao.SOFT}
	return _price(stand["cents"])


# The car itself comes through the dark, in _cut: nobody sees it being put together.
func _show_car(model: Dictionary) -> void:
	_looking_at = model["id"]
	_tried = _tried or _looking_at != str(_garage.call("driving"))
	_now = _garage.call("figures_of", _looking_at)
	_then = _now
	_aim(Guide.CARS)
	var stand := PlayerCareer.stand_with(_garage, _looking_at)
	var about: String = model["about"]
	if int(stand["yard_cents"]) > 0:
		about = Guide.YARD_ABOUT
	var free := Guide.FIRST_CAR if _is_choosing() and stand["swap"] else ""
	_say(Guide.MADE_IN % [model["brand"], model["year"]], about, free)
	_show_hints("PEGAR" if _looking_at != str(_garage.call("driving")) else "MEXER NELE")


func _take_car(model: Dictionary) -> void:
	var id: String = model["id"]
	if id == str(_garage.call("driving")):
		_group = "engine"
		open_page("")
	elif _pays(PlayerCareer.take_car(_garage, id)):
		_menu.strip.refresh()
		_show_car(model)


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


# --- Parts


func _fill_shelf(slot: String) -> void:
	var here := str(_garage.call("installed", slot))
	var stock := {"id": "", "name": "Original", "brand": "", "about": Guide.STOCK_ABOUT[slot]}
	var picked := 0
	var offered := Array(_garage.call("shelf", slot)).filter(_is_offered.bind(slot))
	for part: Dictionary in [stock] + offered:
		var id: String = part["id"]
		var title := (part["name"] as String).to_upper()
		var note := _note_of_part.bind(slot, part)
		var card := _menu.strip.add_entry(title, note, _install.bind(slot, id))
		_picture_part(card, slot, id)
		card.focus_entered.connect(_try.bind(slot, part))
		if id == here:
			picked = card.get_index()
	_menu.strip.focus_row(picked)


# What does not go with this car stays out of sight, unless it is already the player's.
func _is_offered(part: Dictionary, slot: String) -> bool:
	if part["suits"] or part["id"] == str(_garage.call("installed", slot)):
		return true
	return _life != null and bool(_life.call("owns_part", part["id"]))


# A photo of the part where there is one to see, or what it does as a drawing.
func _picture_part(card: Card, slot: String, id: String) -> void:
	if _booth.has_picture(slot):
		card.picture = _booth.of_part(slot, id)
		card.cutout = _booth.is_cut_out(slot, id)
		return
	card.glows = true
	var chart: String = Guide.CHARTS.get(slot, "")
	if chart.is_empty():
		var figures: Dictionary = _garage.call("figures_if", slot, id)
		if slot == "suspension":
			card.picture = Pictures.stance.bind(figures, _garage.call("figures_if", slot, ""))
		elif slot == "differential":
			card.picture = Pictures.lock.bind(figures)
		else:
			card.picture = Pictures.figure.bind(slot, figures)
	else:
		var now: Variant = _garage.call(chart)
		card.picture = Callable(Pictures, chart).bind(now, _garage.call(chart + "_if", slot, id))


func _note_of_part(slot: String, part: Dictionary) -> Dictionary:
	if str(_garage.call("installed", slot)) == part["id"]:
		return {"text": CareerTexts.ON_CAR, "tone": Vao.SOFT, "on": true}
	if _life == null or (part["id"] as String).is_empty():
		return {}
	if bool(_life.call("owns_part", part["id"])):
		return {"text": CareerTexts.OWNED, "tone": Vao.SOFT}
	return _price(int(part["price"]) * 100)


# What something costs, or how much is missing for it.
func _price(cents: int) -> Dictionary:
	var missing := cents - int((_life.call("status") as Dictionary)["balance_cents"])
	if missing > 0:
		return {"text": Guide.MISSING % _money(missing), "tone": Vao.DANGER}
	return {"text": _money(cents), "tone": Vao.BESIDE}


func _money(cents: int) -> String:
	return _life.call("money", cents)


# Whether the player walks out with it. `missing` is in cents.
func _pays(missing: int) -> bool:
	if missing > 0:
		_menu.strip.remark = CareerTexts.SHORT % _money(missing)
		_menu.strip.alarm = true
	return missing <= 0


func _try(slot: String, part: Dictionary) -> void:
	var id: String = part["id"]
	_tried = true
	var styles: Dictionary = _garage.call("look_if", slot, id)["styles"]
	var own := "%s:%s" % [slot, styles.get(slot, "")]
	_then = _garage.call("figures_if", slot, id)
	_car.call("try_on", _garage, slot, id)
	_car.call("park")
	_dress(_garage.call("look_if", slot, id))
	# After the part is on: the camera stands where the one in view is.
	_aim(own if Guide.INSIDE.has(own) else slot)
	_say(part["brand"], part["about"], Pictures.change(_now, _then))
	var on: bool = str(_garage.call("installed", slot)) == id
	_show_hints("" if on else "INSTALAR" if _life == null else "COMPRAR")


func _install(slot: String, id: String) -> void:
	if str(_garage.call("installed", slot)) == id:
		return
	if _life != null and not _pays(_life.call("buy_part", _garage, id)):
		return
	if not bool(_garage.call("install", slot, id)):
		return
	_car.call("wear", _garage)
	_car.call("park")
	_now = _garage.call("figures")
	_then = _now
	_say(_brand, _about)
	_show_hints("")
	_menu.strip.refresh()
	# What only fits this part may have come or gone.
	_menu.tabs.show_tabs(_tabs_of(_group), _page)


# --- Colours


func _fill_chart(tint: String) -> void:
	var here := str(_garage.call("tint", tint))
	var picked := 0
	var chart: Array = _garage.call("chart", tint)
	if tint != "body":
		chart = [{"id": "", "name": "ORIGINAL", "color": null}] + chart
	for paint: Dictionary in chart:
		var id: String = paint["id"]
		var title := (paint["name"] as String).to_upper()
		var note := _note_of_color.bind(tint, id)
		var card := _menu.strip.add_entry(title, note, _paint_it.bind(tint, paint))
		card.picture = paint["color"] if paint["color"] is Color else Pictures.bare
		card.focus_entered.connect(_try_color.bind(tint, paint))
		if id == here:
			picked = card.get_index()
	_menu.strip.focus_row(picked)


func _note_of_color(tint: String, id: String) -> Dictionary:
	if str(_garage.call("tint", tint)) == id:
		return {"text": CareerTexts.ON_CAR, "on": true}
	if _life == null or id.is_empty():
		return {}
	if bool(_garage.call("is_light", tint)):
		return {"text": Guide.GIFT}
	if bool(_life.call("owns_paint", id)):
		return {"text": CareerTexts.OWNED}
	return _price(_life.call("paint_cents"))


func _try_color(tint: String, paint: Dictionary) -> void:
	_tried = true
	_aim(Guide.TINT + tint)
	_dress(_garage.call("look_tinted", tint, paint["id"]))
	_say("", Guide.TINTS[tint][1] if (paint["id"] as String).is_empty() else "")
	var on: bool = str(_garage.call("tint", tint)) == paint["id"]
	_show_hints("" if on else "PINTAR")


func _paint_it(tint: String, paint: Dictionary) -> void:
	var id: String = paint["id"]
	var is_free := id.is_empty() or bool(_garage.call("is_light", tint))
	if _life != null and not is_free and not _pays(_life.call("buy_paint", id)):
		return
	_garage.call("set_tint", tint, id)
	_menu.strip.refresh()
	_menu.queue_redraw()
	_show_hints("")


# --- Regulations


# The regulations of a page, the ones that can be turned before the ones that wait for
# another part.
func _knobs_of(page: String) -> Array:
	var knobs := (Guide.KNOBS_OF[page] as Array).map(_knob)
	var is_ready := func(knob: Dictionary) -> bool: return knob["ready"]
	var waits := func(knob: Dictionary) -> bool: return not knob["ready"]
	return knobs.filter(is_ready) + knobs.filter(waits)


func _knob(key: String) -> Dictionary:
	var all: Array = _garage.call("knobs")
	return all[all.find_custom(func(knob: Dictionary) -> bool: return knob["key"] == key)]


func _fill_knobs(page: String) -> void:
	var measured := {"dyno": _garage.call("dyno"), "gears": _garage.call("gears")}
	for knob: Dictionary in _knobs_of(page):
		var key: String = knob["key"]
		var read := func() -> Dictionary: return _dial_of(_knob(key))
		var card := _menu.strip.add_entry(Guide.KNOBS[key][0], read, _press_knob.bind(key))
		card.glows = true
		card.focus_entered.connect(_show_knob.bind(key))
		var chart: String = Guide.CHARTS.get(key, "")
		if not bool(knob["ready"]):
			card.picture = Pictures.knob.bind(read)
			continue
		card.turn = _turn.bind(key)
		if chart.is_empty():
			card.picture = Pictures.knob.bind(read)
		else:
			card.picture = func(on: CanvasItem, area: Rect2) -> void:
				Callable(Pictures, chart).call(on, area, measured[chart], _garage.call(chart))
	if _knobs_of(page)[0]["ready"]:
		var reset := _menu.strip.add_action(Guide.UNTUNE, _untune)
		reset.picture = Pictures.bare
		reset.focus_entered.connect(
			func() -> void:
				_aim(Guide.TUNE)
				_say("", Guide.UNTUNE_ABOUT)
				_show_hints("ZERAR")
		)
	_menu.strip.focus_first()


# What a card says about a regulation, and what its drawing needs.
func _dial_of(knob: Dictionary) -> Dictionary:
	if not bool(knob["ready"]):
		return {"text": Guide.LOCKED, "tone": Vao.MUTED, "ready": false}
	var about: Array = Guide.KNOBS[knob["key"]]
	var reach := float(knob["most"]) - float(knob["least"])
	var text := "%s %s" % [Pictures.number(knob["reading"], about[2]), about[1]]
	return {
		"text": text.strip_edges(),
		"tone": Vao.BESIDE,
		"at": (float(knob["step"]) - float(knob["least"])) / reach,
		"home": -float(knob["least"]) / reach,
		"ready": true,
	}


func _show_knob(key: String) -> void:
	var knob := _knob(key)
	var slot: String = knob["slot"]
	var shot := slot if slot in ["wing", "brakes", "turbo"] else Guide.TUNE
	_aim("tires" if key == "pressure" else shot)
	var ready: bool = knob["ready"]
	var about: String = Guide.KNOBS[key][3] if ready else Guide.LOCKED_ABOUT % Guide.SLOTS[slot]
	_say("", about, Pictures.change(_now, _then))
	_show_hints("ZERAR ESSA" if ready else "VER %s" % Guide.SLOTS[slot])


# Confirming takes a regulation back to where it came from, or opens the shelf of the
# part that has it.
func _press_knob(key: String) -> void:
	var knob := _knob(key)
	if bool(knob["ready"]):
		_set_knob(knob, 0)
	else:
		open_page(knob["slot"])


func _turn(side: int, key: String) -> void:
	var knob := _knob(key)
	_set_knob(knob, clampi(int(knob["step"]) + side, knob["least"], knob["most"]))


func _set_knob(knob: Dictionary, step: int) -> void:
	if bool(knob["ready"]) and step != int(knob["step"]):
		_garage.call("turn", knob["key"], step)
		_after_tuning()


func _untune() -> void:
	_garage.call("untune")
	_after_tuning()


func _after_tuning() -> void:
	_car.call("wear", _garage)
	_car.call("park")
	_dress(_garage.call("look"))
	_then = _garage.call("figures")
	_say("", _about, Pictures.change(_now, _then))
	_menu.strip.refresh()


# --- Workshop


# How bad it is, 0..1.
func _harm(what: String) -> float:
	return (_garage.call("harm") as Dictionary)[what]


func _all_harm() -> float:
	return _harm("mechanical") + _harm("bodywork")


func _fill_repairs() -> void:
	for what: String in Guide.REPAIRS:
		var title: String = Guide.REPAIRS[what]
		var card := _menu.strip.add_entry(title, _note_of_repair.bind(what), _mend.bind(what))
		card.picture = _booth.of_group("engine" if what == "mechanical" else Guide.REPAIR)
		card.focus_entered.connect(_show_repair.bind(what))
	_menu.strip.focus_row(0 if _harm("mechanical") > 0.0 or _harm("bodywork") <= 0.0 else 1)


func _note_of_repair(what: String) -> Dictionary:
	if _harm(what) <= 0.0:
		return {"text": Guide.SOUND, "tone": Vao.SOFT, "on": true}
	if _life == null:
		return {"text": Guide.GIFT, "tone": Vao.BESIDE}
	return _price(_life.call("repair_cents", _garage, what))


func _show_repair(what: String) -> void:
	_aim(Guide.REPAIR)
	for verdict: Array in Guide.VERDICTS[what]:
		if _harm(what) >= verdict[0]:
			_say("", verdict[1])
			break
	_show_hints("CONSERTAR" if _harm(what) > 0.0 else "")


func _mend(what: String) -> void:
	if _harm(what) <= 0.0:
		return
	if _life != null and not _pays(_life.call("pay_repair", _garage, what)):
		return
	_garage.call("repair", what)
	_store.call("dress", _car)
	_car.call("park")
	_now = _garage.call("figures")
	_then = _now
	_menu.strip.refresh()
	_show_repair(what)


# --- The car in the room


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


# Takes the camera to what is in turn, with the lamps and the light of the room that
# suit it.
func _aim(page: String) -> void:
	_shot = page
	_car.get_node("Body").call("take_off", Guide.WHEEL_OFF.get(page, ""))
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
	_fill.light_energy = Guide.FILL.get(_shot, 0.0)
	_fill.visible = _fill.light_energy > 0.0
	var cabin := _car.get_node_or_null("Cabin")
	if cabin != null and cabin.has_method("visit") and inside != bool(_camera.call("is_inside")):
		cabin.call("visit", inside)
	if inside:
		if cabin != null and "work_light" in cabin:
			cabin.set("work_light", Guide.LIT.get(_shot, 1.0))
		var seat: Array = Guide.INSIDE[_shot]
		# Springs lift and drop the car, and the head goes with it.
		var car := (_car as Node3D).global_transform
		if cabin != null and cabin.has_method("view_origin"):
			car = car.translated_local(cabin.call("view_origin", _shot))
			car = car.scaled_local(cabin.call("view_side", _shot))
		_camera.call("look_inside", car * (seat[0] as Vector3), car * (seat[1] as Vector3))
		if _fill.visible:
			var eye := car * (seat[0] as Vector3) + Vector3.UP * FILL_UP
			_fill.look_at_from_position(eye, car * (seat[1] as Vector3))
		return
	var shot: Array = Guide.SHOTS.get(_shot, Guide.SHOTS[""])
	var away := clampf(shot[3], minf(shot[3] * FURTHER, FAR), FAR)
	_camera.call("look", shot[0], shot[1], shot[2], away)
	if _fill.visible:
		var yaw := deg_to_rad(shot[1])
		var beside := Vector3(sin(yaw), 0.0, cos(yaw)) * FILL_AWAY + Vector3.UP * FILL_UP
		_fill.look_at_from_position(shot[0] + beside, shot[0])


# --- Words


func _say(brand: String, about: String, change := "") -> void:
	_brand = brand
	_about = about
	_menu.strip.alarm = false
	_menu.strip.remark = change
	_menu.queue_redraw()


func _paint(on: Control) -> void:
	_paint_words(on)
	var rating := int(_then.get("rating", 0))
	var found := Guide.class_of(rating)
	var by := rating - int(_now.get("rating", 0))
	var change := "%+d" % by if by != 0 else ""
	var tone := Vao.PRIMARY if by > 0 else Vao.DANGER
	var car_class := "CLASSE %s" % found[0]
	if _life != null:
		Vao.corner(on, Wallet.balance(_life), "%s   %d" % [car_class, rating], change, tone)
	else:
		Vao.corner(on, car_class, "%s   %d" % [found[1], rating], change, tone)


func _paint_words(on: Control) -> void:
	if (_brand + _about).is_empty():
		return
	Vao.glow(on, Rect2(-260, 60, 1500, 220), Color(Vao.SHADE, 0.5))
	var x := WORDS_AT.x
	if not _brand.is_empty():
		Vao.text(on, _brand.to_upper(), Vector2(x, WORDS_AT.y + 24.0), 27, Vao.SOFT)
		x += Vao.width(_brand.to_upper(), 27) + 18.0
	Vao.paragraph(on, _about, Vector2(x, WORDS_AT.y - 3.0), 1240.0 - x, 25, Vao.INK)
