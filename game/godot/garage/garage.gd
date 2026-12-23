# The garage: pick a part and see it on the car, next to what it changes. The
# view model is DcGarage (Rust): this screen only shows it and sends back what
# the player picks.
extends Node3D

const Vao := preload("res://shared/ui/vao.gd")
const MenuList := preload("res://shared/ui/menu_list.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Trip := preload("res://shared/trip.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const Pager := preload("res://career/pager.gd")
const CareerTexts := preload("res://career/career_texts.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")

const PAINT := "paint"
const REPAIR := "repair"
const SLOTS := {
	"engine": "MOTOR",
	"intake": "ADMISSÃO",
	"exhaust": "ESCAPE",
	"gearbox": "CÂMBIO",
	"suspension": "SUSPENSÃO",
	"brakes": "FREIOS",
	"tires": "PNEUS",
	"wheels": "RODAS",
	PAINT: "PINTURA",
}
const STOCK_ABOUT := {
	"engine": "O 1.6 como saiu da fábrica.",
	"intake": "Caixa de ar de plástico, filtro de papel. Funciona.",
	"exhaust": "Um cano fino e silêncio. O síndico agradece.",
	"gearbox": "Cinco marchas pensadas para gastar pouco.",
	"suspension": "Macia, alta e pronta para lombada.",
	"brakes": "Disco na frente e tambor atrás, do jeito que veio.",
	"tires": "Pneu comum, bom de tudo e ótimo de nada.",
	"wheels": "Liga leve de seis raios, de fábrica.",
}
## The two jobs of the workshop, by DcGarage.repair's names, and what they say
## about the car from this much harm up.
const REPAIRS := {"mechanical": "MECÂNICA", "bodywork": "LATARIA"}
const VERDICTS := {
	"mechanical":
	[
		[0.5, "Motor no osso e roda torta. Milagre ter chegado."],
		[0.15, "Anda, mas puxa de lado e falta força."],
		[0.0001, "Coisa pouca. Aperto e alinhamento."],
		[0.0, "Tá redondo. Ninguém mexe."],
	],
	"bodywork":
	[
		[0.5, "O poste ganhou essa."],
		[0.15, "Amassado de respeito. A rua inteira já reparou."],
		[0.0001, "Risco e amassadinho. Martelinho resolve."],
		[0.0, "Lisa. Por enquanto."],
	],
}
## Target, yaw, pitch and distance of the shot for each row.
const SHOTS := {
	"": [Vector3(0, 0.62, 0.0), 207.0, 6.0, 5.9],
	"engine": [Vector3(0, 0.70, -0.8), 203.0, 11.0, 4.6],
	"intake": [Vector3(0, 0.66, -1.0), 162.0, 12.0, 4.0],
	"exhaust": [Vector3(-0.25, 0.42, 1.5), -28.0, 7.0, 2.7],
	"gearbox": [Vector3(0, 0.60, 0.0), 292.0, 6.0, 5.5],
	"suspension": [Vector3(0, 0.55, 0.0), 252.0, 3.0, 5.4],
	"brakes": [Vector3(-0.7, 0.34, -1.24), 246.0, 5.0, 1.9],
	"tires": [Vector3(-0.7, 0.34, -1.24), 226.0, 6.0, 2.1],
	"wheels": [Vector3(-0.4, 0.42, -0.7), 244.0, 5.0, 3.6],
	PAINT: [Vector3(0, 0.62, 0.0), 222.0, 9.0, 5.7],
	REPAIR: [Vector3(0, 0.6, -0.5), 214.0, 8.0, 5.0],
}
## Key, name, unit, decimals, and whether more is better.
const FIGURES := [
	["power_cv", "POTÊNCIA", "CV", 0, true],
	["torque_nm", "TORQUE", "KGFM", 1, true],
	["mass_kg", "PESO", "KG", 0, false],
	["sprint_s", "0 A 100", "S", 1, false],
	["top_kmh", "VELOCIDADE MÁXIMA", "KM/H", 0, true],
	["stop_m", "FREADA DE 100 A 0", "M", 1, false],
	["corner_dry_g", "CURVA NO SECO", "G", 2, true],
	["corner_wet_g", "CURVA NO MOLHADO", "G", 2, true],
]
const NM_PER_KGFM := 9.80665
const LIST_AT := Vector2(96, 214)
const COVERED := Vector2(0.42, 0.20)
## Top edge of the slanted panel under the menu.
const WIDE := 990.0
## The engine answers the pedal like one with a flywheel, not at once.
const REV_UP := 3.4
const REV_DOWN := 2.2

var _store: RefCounted
var _garage: RefCounted
## The DcCareer that pays for the parts; null in the free mode, where they are
## all the player's.
var _life: RefCounted
## Slot whose shelf is open; empty on the first page.
var _slot := ""
var _tried := ""
var _about := ""
var _brand := ""
var _warning := ""
var _now := {}
var _then := {}
var _rev := 0.0
var _panel: Control
var _card: Control
var _list: MenuList

@onready var _car: RigidBody3D = $Car
@onready var _camera: Camera3D = $Camera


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
	_panel = Vao.layer($Screen, _paint_panel)
	_card = Vao.layer(_panel, _paint_card)
	_list = MenuList.new()
	_list.position = LIST_AT
	_panel.add_child(_list)
	get_viewport().size_changed.connect(_fit)
	_fit()
	_camera.call("set_covered", COVERED)
	open_page("")
	_camera.call("jump")


func _physics_process(delta: float) -> void:
	if _garage == null:
		return
	var pedal := Input.get_joy_axis(0, JOY_AXIS_TRIGGER_RIGHT)
	if Input.is_physical_key_pressed(KEY_W):
		pedal = 1.0
	_rev = move_toward(_rev, pedal, (REV_UP if pedal > _rev else REV_DOWN) * delta)
	_car.call("set_controls", _rev, 0.0, 0.0, 1.0)


func _input(event: InputEvent) -> void:
	if not event.is_action_pressed("ui_cancel"):
		return
	get_viewport().set_input_as_handled()
	if _slot.is_empty():
		leave()
	else:
		open_page("")


func leave() -> void:
	Trip.back(get_tree())


## Shows the shelf of a slot, or the list of slots for an empty name.
func open_page(slot: String) -> void:
	var came_from := _slot
	_slot = slot
	_list.clear()
	_now = _garage.call("figures")
	if slot.is_empty():
		_put_back()
		var keys := SLOTS.keys()
		if _harm("mechanical") + _harm("bodywork") > 0.0:
			keys.push_front(REPAIR)
		for key: String in keys:
			var title: String = SLOTS.get(key, "CONSERTO")
			var row := _list.add_entry(title, _note_of.bind(key), open_page.bind(key))
			row.focus_entered.connect(_show_slot.bind(key))
		_list.add_action("BORA", leave).focus_entered.connect(_show_slot.bind(""))
		_list.focus_row(maxi(keys.find(came_from), 0))
	elif slot == PAINT:
		_fill_paints()
	elif slot == REPAIR:
		_fill_repairs()
	else:
		_fill_shelf(slot)
	_panel.queue_redraw()


func _fill_shelf(slot: String) -> void:
	var here := str(_garage.call("installed", slot))
	var stock := {"id": "", "name": "Original", "brand": "", "about": STOCK_ABOUT[slot]}
	var picked := 0
	for part: Dictionary in [stock] + Array(_garage.call("shelf", slot)):
		var id: String = part["id"]
		var note := _note_of_part.bind(slot, part)
		var row := _list.add_entry(
			(part["name"] as String).to_upper(), note, _install.bind(slot, id)
		)
		row.focus_entered.connect(_try.bind(slot, part))
		if id == here:
			picked = row.get_index()
	_list.focus_row(picked)


func _fill_paints() -> void:
	var here := str(_garage.call("paint"))
	var picked := 0
	for paint: Dictionary in _garage.call("paints"):
		var swatch := func() -> Color: return paint["color"]
		var row := _list.add_entry(paint["name"], swatch, _paint_car.bind(paint["id"]))
		row.focus_entered.connect(_show_paint.bind(paint))
		if paint["id"] == here:
			picked = row.get_index()
	_list.focus_row(picked)


func _fill_repairs() -> void:
	for what: String in REPAIRS:
		var row := _list.add_entry(REPAIRS[what], _note_of_repair.bind(what), _mend.bind(what))
		row.focus_entered.connect(_show_repair.bind(what))
	_list.focus_row(0 if _harm("mechanical") > 0.0 else 1)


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
	_aim(REPAIR)
	for verdict: Array in VERDICTS[what]:
		if _harm(what) >= verdict[0]:
			_say("", verdict[1])
			break
	_then = _now
	_card.queue_redraw()


func _mend(what: String) -> void:
	if _harm(what) <= 0.0:
		return
	if _life != null and not _pays(_life.call("pay_repair", _garage, what)):
		return
	_garage.call("repair", what)
	_store.call("dress", _car)
	_car.call("park")
	_list.refresh()
	_show_repair(what)


func _note_of(slot: String) -> Variant:
	if slot == REPAIR:
		return "PRECISA"
	if slot == PAINT:
		return (_garage.call("look") as Dictionary)["color"]
	var id := str(_garage.call("installed", slot))
	for part: Dictionary in _garage.call("shelf", slot):
		if part["id"] == id:
			return (part["name"] as String).to_upper()
	return "ORIGINAL"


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
		_warning = CareerTexts.SHORT % _life.call("money", missing)
		_panel.queue_redraw()
	return missing <= 0


func _show_slot(slot: String) -> void:
	_aim(slot)
	_say("", "")
	_then = _now
	_card.queue_redraw()


func _try(slot: String, part: Dictionary) -> void:
	_tried = part["id"]
	_aim(slot)
	_say(part["brand"], part["about"])
	_then = _garage.call("figures_if", slot, _tried)
	_car.call("try_on", _garage, slot, _tried)
	_car.call("park")
	_body("dress", _garage.call("look_if", slot, _tried))
	_card.queue_redraw()


func _install(slot: String, id: String) -> void:
	if _life != null and not _pays(_life.call("buy_part", _garage, id)):
		return
	if not bool(_garage.call("install", slot, id)):
		return
	_car.call("wear", _garage)
	_car.call("park")
	_now = _garage.call("figures")
	_then = _now
	_list.refresh()
	_card.queue_redraw()


func _show_paint(paint: Dictionary) -> void:
	_aim(PAINT)
	_say("", _price_of_paint(paint["id"]))
	_then = _now
	var look: Dictionary = _garage.call("look")
	look["color"] = paint["color"]
	_body("dress", look)
	_card.queue_redraw()


func _price_of_paint(id: String) -> String:
	if _life == null or str(_garage.call("paint")) == id:
		return ""
	if bool(_life.call("owns_paint", id)):
		return "Essa cor já é sua."
	return "Pintura completa: %s." % _life.call("money", _life.call("paint_cents"))


func _paint_car(id: String) -> void:
	if _life != null and not _pays(_life.call("buy_paint", id)):
		return
	_garage.call("set_paint", id)
	open_page("")


# Undoes what was only being tried.
func _put_back() -> void:
	if not _tried.is_empty() or _car.linear_velocity.length() > 0.0:
		_store.call("dress", _car)
		_car.call("park")
	_tried = ""
	_body("dress", _garage.call("look"))


func _body(method: String, look: Dictionary) -> void:
	var body := _car.get_node("Body")
	if body.has_method(method):
		body.call(method, look)


func _aim(slot: String) -> void:
	var shot: Array = SHOTS[slot]
	_camera.call("look", shot[0], shot[1], shot[2], shot[3])


func _say(brand: String, about: String) -> void:
	_brand = brand
	_about = about
	_warning = ""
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
	Vao.fill(on, shape, Color(Vao.NIGHT, 0.93))
	var title: String = "CONSERTO" if _slot == REPAIR else SLOTS.get(_slot, "GARAGEM")
	Vao.text(on, title, Vector2(124, 150), 76, Vao.INK)
	if _slot == PAINT:
		# The colours take the whole height: what there is to say goes on top.
		var beside := Vector2(124.0 + Vao.width(title, 76) + 36.0, 148)
		var note := _warning if not _warning.is_empty() else _about
		var tone := Vao.MUTED if _warning.is_empty() else Vao.DANGER
		Vao.text(on, note.to_upper(), beside, 26, tone)
	else:
		_paint_words(on)
	var hint := "ENTER / A: ABRIR     ESC / B: SAIR     W / RT: ACELERAR"
	if not _slot.is_empty():
		var verb := "INSTALAR" if _life == null else "COMPRAR E INSTALAR"
		if _slot == REPAIR:
			verb = "CONSERTAR"
		hint = "ENTER / A: %s     ESC / B: VOLTAR     W / RT: ACELERAR" % verb
	Vao.text(on, hint, Vector2(124, 1034), 21, Vao.MUTED)

	if _life != null:
		var status: Dictionary = _life.call("status")
		Pager.paint_wallet(on, status, _life.call("money", status["balance_cents"]))


# About the part in sight, under the list.
func _paint_words(on: Control) -> void:
	var y := LIST_AT.y + (_list.get_child_count() + 1) * MenuList.ROW.y if _list != null else 0.0
	if not _warning.is_empty():
		Vao.text(on, _warning.to_upper(), Vector2(124, y), 30, Vao.DANGER)
	elif not _about.is_empty():
		if not _brand.is_empty():
			Vao.text(on, _brand.to_upper(), Vector2(124, y), 27, Vao.SOFT)
			y += 16.0
		else:
			y -= 22.0
		Vao.paragraph(on, _about, Vector2(124, y), 560, 24, Vao.INK)


# What the car does, and what it would do with the part in sight.
func _paint_card(on: Control) -> void:
	const AT := Vector2(908, 806)
	const CELL := Vector2(234, 104)
	var wide := CELL.x * 4 + 28
	var tall := CELL.y * 2 + 22
	var lean := tall * Vao.SLANT
	var shape := PackedVector2Array(
		[
			AT + Vector2(lean, 0),
			AT + Vector2(wide, 0),
			AT + Vector2(wide - lean, tall),
			AT + Vector2(0, tall)
		]
	)
	Vao.fill(on, shape, Color(Vao.NIGHT, 0.9))
	for i in FIGURES.size():
		var figure: Array = FIGURES[i]
		var row := i / 4
		var x := AT.x + 62 + (i % 4) * (CELL.x - 8) - row * CELL.y * Vao.SLANT
		_paint_figure(on, Vector2(x, AT.y + 38 + row * CELL.y), figure)


func _paint_figure(on: Control, at: Vector2, figure: Array) -> void:
	var digits: int = figure[3]
	var now := _reading(_now, figure)
	var then := _reading(_then, figure)
	Vao.text(on, figure[1], at, 20, Vao.MUTED)
	var value := _number(then, digits)
	Vao.text(on, value, at + Vector2(0, 48), 46, Vao.INK)
	var x := Vao.width(value, 46) + 8.0
	Vao.text(on, figure[2], at + Vector2(x, 48), 20, Vao.MUTED)
	var change := snappedf(then - now, pow(10.0, -digits))
	if is_zero_approx(change):
		return
	var better: bool = (change > 0.0) == figure[4]
	var sign := "+" if change > 0.0 else "-"
	x += Vao.width(figure[2], 20) + 14.0
	var tone := Vao.PRIMARY if better else Vao.DANGER
	Vao.text(on, sign + _number(absf(change), digits), at + Vector2(x, 48), 27, tone)


func _reading(figures: Dictionary, figure: Array) -> float:
	var value: float = figures.get(figure[0], 0.0)
	return value / NM_PER_KGFM if figure[2] == "KGFM" else value


func _number(value: float, digits: int) -> String:
	return String.num(value, digits).pad_decimals(digits).replace(".", ",")
