# The police out in the streets: owns the cars that come after the player, says on
# screen what is going on and hands over the ticket. Who sees what, who drives
# where and when it is over are in DcPolice (Rust).
extends Node3D

## The player is wanted, or free again.
signal chased(on: bool)
## Pulled over, with what it cost as in DcCareer.be_caught.
signal booked(sentence: Dictionary)

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://police/police_texts.gd")
const PatrolUnit := preload("res://police/patrol_unit.gd")
const PoliceHint := preload("res://police/police_hint.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Cues := preload("res://career/cues.gd")
const WantedBand := preload("res://police/wanted_band.gd")
const ResultCard := preload("res://career/result_card.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")

## The ordinary cars, and the stronger ones that come when it gets serious. As
## many as dc_police::Force ever has out at once.
const UNITS := 5
const STRONG_UNITS := 5
## "Another one saw you" and "they closed the street" stay up this long, s.
const SPOTTED_S := 2.6
const CLOSED_S := 3.6
const REFRESH_S := 0.1
## The car stays put this long while the ticket is written.
const TICKET_S := 3.0
## And this long before a night in jail goes by.
const JAIL_S := 6.0
## Between the end of a race and the first siren.
const TOLD_S := 7.0
## The lights reach the player from here, m, and are full at the other end.
const SPILL_M := Vector2(45.0, 8.0)
## The cars are drawn once behind the opening curtain, for this many frames.
const REHEARSAL := 6
## Offences written out on the ticket; the rest goes in one line.
const LINES := 3

## Off while the title screen is up.
var driving := true:
	set(value):
		driving = value
		_set_duty()
## Set while a race has the streets for itself.
var off_duty := false:
	set(value):
		off_duty = value
		if value:
			reset()
		_set_duty()

var _units: Dictionary[RigidBody3D, PatrolUnit] = {}
var _chasing: Array[PatrolUnit] = []
var _wanted := false
var _refresh := 0.0
var _spotted_left := 0.0
var _closed_left := 0.0
var _rehearsal := 0
var _world: Node3D
var _dark := false
var _wet := 0.0
var _hint := PoliceHint.new()
var _band := WantedBand.new()
var _card := ResultCard.new()
var _cues := Cues.new()
var _settings: RefCounted

@onready var _police: Node3D = get_node("../Police")
@onready var _car: RigidBody3D = get_node("../Car")
@onready var _hud: CanvasLayer = get_node("../Hud")


func _ready() -> void:
	for piece: Node in [_hint, _band, _card, _cues]:
		add_child(piece)
	_card.car = _car
	_police.connect("news", _on_news)
	_police.connect("joined", _on_joined)
	_police.connect("stood_down", _on_stood_down)
	_police.connect("left", _on_left)
	_settings = GameSettings.shared()
	_settings.connect("changed", _on_setting_changed)
	_set_duty()


func _exit_tree() -> void:
	if _settings.is_connected("changed", _on_setting_changed):
		_settings.disconnect("changed", _on_setting_changed)


## Once the map and the traffic are there. The cars come after this, one per frame.
func open(world: Node3D, traffic: Node3D) -> void:
	_world = world
	_police.call("watch", world, traffic, _car)


## Whether the whole force is there.
func is_ready() -> bool:
	return _units.size() == UNITS + STRONG_UNITS


# Behind the curtain, each kind of car only when nothing of it has to be waited for.
func _enlist() -> void:
	var strong := _units.size() >= UNITS
	if not PatrolUnit.is_ready(strong):
		return
	var unit := PatrolUnit.new()
	unit.name = "Unit%d" % (_units.size() + 1)
	add_child(unit)
	unit.build(_world, strong)
	unit.set_look(_dark, _wet)
	_units[unit.car] = unit
	_police.call("enlist", unit.car, strong)
	if is_ready():
		_rehearsal = REHEARSAL


func set_look(dark: bool, wet: float, grip: float) -> void:
	_dark = dark
	_wet = wet
	_police.set("grip", grip)
	for unit: PatrolUnit in _units.values():
		unit.set_look(dark, wet)


## Whether they are after the player, or still looking for them.
func is_after_player() -> bool:
	return _wanted


## Somebody calls the police in a moment, for an offence as in the ticket.
func tell_on(offence: String) -> void:
	await get_tree().create_timer(TOLD_S, false).timeout
	if is_inside_tree() and not _wanted and not off_duty and bool(_police.get("enabled")):
		_hud.call("notify", Texts.TOLD_ON)
		_police.call("call_out", offence)


## Everybody goes away at once, and nothing is owed.
func reset() -> void:
	_police.call("reset")
	_end()


func _on_setting_changed(key: String) -> void:
	if key == GameSettings.POLICE:
		_set_duty()


func _set_duty() -> void:
	if _police == null:
		return
	var on: bool = GameSettings.shared().call("value", GameSettings.POLICE) == "on"
	_police.set("enabled", on and driving and not off_duty)
	if not on and _wanted:
		reset()


# --- What happens


func _on_news(what: String, level: int) -> void:
	match what:
		"started":
			_wanted = true
			_card.dismiss()
			_band.call_out(Texts.RUN)
			chased.emit(true)
			Soundtrack.of(get_tree()).call("want", "chase", "chase", 0.0)
		"raised":
			_cues.cue("count")
		"spotted":
			_spotted_left = SPOTTED_S
		"closed":
			_closed_left = CLOSED_S
			_cues.cue("count")
		"lost":
			_cues.cue("loaded")
		"escaped":
			_escape(level)
		"caught":
			_hand_ticket(level)
	_refresh = 0.0


func _on_joined(car: RigidBody3D) -> void:
	var unit := _units[car]
	unit.set_look(_dark, _wet)
	unit.hurry(true)
	if unit not in _chasing:
		_chasing.append(unit)


func _on_stood_down(car: RigidBody3D) -> void:
	_units[car].hurry(false)
	_chasing.erase(_units[car])


func _on_left(car: RigidBody3D) -> void:
	_on_stood_down(car)


func _escape(level: int) -> void:
	_end()
	_cues.cue("paid")
	var rows := []
	var life := _life()
	if life != null:
		rows.append([Texts.RESPECT, "+%d" % int(life.call("escape", level))])
	_card.present(Texts.ESCAPED, Texts.ESCAPED_ABOUT, rows, Vao.PRIMARY)


func _hand_ticket(level: int) -> void:
	var lines: Array = _police.call("ticket")
	var points: int = _police.call("points")
	_end()
	_cues.cue("lost")
	Soundtrack.of(get_tree()).call("mourn")
	var total := 0
	for line: Dictionary in lines:
		total += int(line["cents"])
	var rows := _offences(lines)
	var nights := 0
	var next_car := ""
	var life := _life()
	if life == null:
		rows.append([Texts.SUM, _money(total)])
		_card.present(Texts.CAUGHT, Texts.CAUGHT_FREE_ABOUT, rows, Vao.DANGER)
	else:
		var garage: RefCounted = PlayerGarage.shared().get("garage")
		var sentence: Dictionary = life.call("be_caught", garage, level, total, points)
		next_car = sentence["next_car"]
		nights = sentence["nights"]
		rows.append_array(_bill(sentence, life.call("status")))
		var title := Texts.JAILED if nights > 0 else Texts.CAUGHT
		_card.present(title, _what_came(sentence), rows, Vao.DANGER)
		if sentence["lost_race"]:
			_hud.call("notify", Texts.MISSED)
		booked.emit(sentence)
	_car.call("hold", true)
	await get_tree().create_timer(JAIL_S if nights > 0 else TICKET_S, false).timeout
	if not is_inside_tree():
		return
	_car.call("hold", false)
	_police.call("dismiss")
	if nights > 0:
		_let_out(life, next_car)


func _offences(lines: Array) -> Array:
	var rows := []
	var rest := 0
	for i in lines.size():
		var line: Dictionary = lines[i]
		if i < LINES:
			rows.append([Texts.offence(line["offence"], line["times"]), _money(line["cents"])])
		else:
			rest += int(line["cents"])
	if rest > 0:
		rows.append([Texts.OTHERS, _money(rest)])
	return rows


# What the law adds to the offences, what was paid and what is left.
func _bill(sentence: Dictionary, status: Dictionary) -> Array:
	var rows := []
	var factor: float = sentence["factor"]
	if factor > 1.0:
		rows.append([Texts.RECORD, Texts.TIMES % String.num(factor, 1).replace(".", ",")])
	for extra: Array in [["bail_cents", Texts.BAIL], ["course_cents", Texts.COURSE]]:
		if int(sentence[extra[0]]) > 0:
			rows.append([extra[1], _money(sentence[extra[0]])])
	var limit: int = status["licence_limit"]
	var licence: String = Texts.POINTS % [sentence["points"], sentence["licence"], limit]
	if int(sentence["course_cents"]) > 0:
		licence = Texts.SUSPENDED
	rows.append([Texts.LICENCE, licence])
	var whole: bool = sentence["paid_cents"] == sentence["total_cents"]
	rows.append([Texts.SUM if whole else Texts.LET_OFF, "-" + _money(sentence["paid_cents"])])
	rows.append([Texts.TOTAL, _money(status["balance_cents"])])
	return rows


func _what_came(sentence: Dictionary) -> String:
	var nights: int = sentence["nights"]
	if not str(sentence["next_car"]).is_empty():
		return Texts.IMPOUNDED_ABOUT
	if nights > 1:
		return Texts.JAILED_LONG_ABOUT % nights
	if nights > 0:
		return Texts.JAILED_ABOUT
	return Texts.SEIZED_ABOUT if sentence["lost_job"] else Texts.CAUGHT_ABOUT


# The nights go by behind the curtain, and the car is back where the day starts. If the
# yard kept it, `next_car` is the one that starts the day.
func _let_out(life: RefCounted, next_car: String) -> void:
	var city := get_parent()
	var status: Dictionary = life.call("status")
	city.call("cover", "%s   %s" % [Texts.DAY % status["day"], status["clock"]])
	if not next_car.is_empty():
		(PlayerGarage.shared().get("garage") as RefCounted).call("drive", next_car)
		PlayerGarage.shared().call("dress", _car)
	city.call("set_sky", status["hour"], status["weather"])
	city.call("restart")


func _end() -> void:
	_band.clear()
	_hint.watch(0.0, "")
	_spotted_left = 0.0
	_closed_left = 0.0
	_hud.call("show_police", [], {})
	if _wanted:
		_wanted = false
		chased.emit(false)
		Soundtrack.of(get_tree()).call("want", "chase", "")


func _life() -> RefCounted:
	var career := PlayerCareer.active()
	return career.get("life") if career != null else null


func _money(cents: int) -> String:
	return ClassDB.class_call_static("DcCareer", "money", cents)


# --- What shows


func _process(delta: float) -> void:
	if _world != null and not is_ready():
		_enlist()
	if _rehearsal > 0:
		_rehearse()
	_spill_light()
	_spotted_left -= delta
	_closed_left -= delta
	_refresh -= delta
	if _refresh > 0.0 or not driving:
		return
	_refresh = REFRESH_S
	var status: Dictionary = _police.call("status")
	if status["phase"] == "calm":
		_hint.watch(status["suspicion"], status["reason"])
		# Who is on patrol nearby, before anything happens.
		_hud.call("show_police", [], status)
		return
	_hint.watch(0.0, "")
	var searching: bool = status["phase"] == "search"
	_band.present(_search(status) if searching else _chase(status))
	var cars: Array[Node3D] = []
	for unit in _chasing:
		cars.append(unit.car)
	_hud.call("show_police", cars, status)


func _rehearse() -> void:
	var camera := get_viewport().get_camera_3d()
	if camera == null or not _chasing.is_empty():
		return
	_rehearsal -= 1
	for unit: PatrolUnit in _units.values():
		unit.rehearse(_rehearsal > 0, camera)


func _chase(status: Dictionary) -> Dictionary:
	var door: float = snappedf(status["door"], 0.02)
	var level: int = status["level"]
	var words: Array = Texts.LEVELS[clampi(level, 1, Texts.LEVELS.size()) - 1]
	var count := _chasing.size()
	var alert := ""
	if door > 0.0:
		alert = Texts.PULLING_OVER
	elif _closed_left > 0.0:
		alert = Texts.CLOSED
	elif _spotted_left > 0.0:
		alert = Texts.SPOTTED
	return {
		"level": level,
		"title": words[0],
		"about": words[1],
		"big": str(count),
		"small": Texts.CAR if count == 1 else Texts.CARS,
		"searching": false,
		"bar": door if door > 0.0 else -1.0,
		"bar_label": Texts.DOOR,
		"alert": alert,
	}


func _search(status: Dictionary) -> Dictionary:
	var at := _car.global_position
	var center: Vector3 = status["center"]
	var out := Vector2(at.x - center.x, at.z - center.z).length() > float(status["radius"])
	return {
		"level": status["level"],
		"title": Texts.OUT if out else Texts.SEARCH,
		"about": Texts.HOLD_ON if out else Texts.HIDE,
		"big": Texts.SECONDS % ceili(status["search_s"]),
		"small": Texts.TO_GO,
		"searching": true,
		"bar": snappedf(1.0 - float(status["search"]), 0.01),
		"bar_label": Texts.GAP,
		"alert": "",
	}


# The nearest one lights the edges of the screen, the more the closer it is.
func _spill_light() -> void:
	var light := Vector2.ZERO
	for unit in _chasing:
		var gap := unit.car.global_position.distance_to(_car.global_position)
		var share := clampf(inverse_lerp(SPILL_M.x, SPILL_M.y, gap), 0.0, 1.0)
		light = light.max(unit.flashes() * share)
	_hint.spill(light)
