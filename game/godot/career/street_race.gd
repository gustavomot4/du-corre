# A race on the spot with somebody who drives around the city (world/street_racers.gd):
# get close, flash the high beam, stop beside them and go, with the traffic still there.
# The rules and the money are in DcCareer (Rust). Without a career it is only for fun.
extends Node3D

enum Stage { FREE, CALLED, GRID, RACE }

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://career/career_texts.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Cues := preload("res://career/cues.gd")
const JobBand := preload("res://career/job_band.gd")
const JobMarker := preload("res://career/job_marker.gd")
const ResultCard := preload("res://career/result_card.gd")
const RacerCard := preload("res://career/racer_card.gd")
const CarBeams := preload("res://world/car_beams.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")

## Who a racer is shows up from this close, m, and goes away from the other on.
const SHOW_M := 38.0
const HIDE_M := 55.0
const LOOK_S := 0.2
const REFRESH_S := 0.1
## Side by side, m, and how much room beside the racer that takes.
const BESIDE_M := 2.9
const ROOM_M := 2.4
## Stopped at the mark: along and across, m, how straight, and how slow, m/s.
const PLACE_M := Vector2(4.0, 1.35)
const STRAIGHT := 0.94
const STOPPED_MPS := 0.6
## The racer has this long to be somewhere to race from, s: the longest red light, and the
## queue to move off.
const SETTLES_S := 75.0
## From there on it waits this long, s, and up to this far, m. Whoever called one who
## stopped further than that only has to not go any further.
const WAITS_S := 45.0
const WAITS_M := 95.0
const FURTHER_M := 15.0
## From side by side to the start, s, as DcCareer counts it.
const COUNT_S := 3.0
## Side by side: nobody is ahead yet, m.
const EVEN_M := 2.0
const UNDER_POLICE := 178.0
## The map is only solid near the player: from here on ahead, m, without ground, the rival
## glides along its way, as in rival.gd. The same when it is stuck for some time, s.
const AHEAD_M := 45.0
const STUCK_S := 5.0
const STUCK_MPS := 0.8
const PAST_M := 14.0
## The rival warms the engine up on the limiter, s before the start.
const LIMITER_S := 1.7

## Off while the title screen is up.
var driving := true:
	set(value):
		driving = value
		if not value and is_node_ready():
			_leave()

## How long a race is, m: the first of these the street has room for.
var lengths: Array[float] = [1300.0, 950.0, 650.0]

var _stage := Stage.FREE
var _life: RefCounted
var _for_fun: RefCounted
var _cast: Array = []
# Who is near, as in DcTraffic.racers(), the way there is from them and its length, m.
var _racer := {}
var _way := {}
var _car_of_rival: RigidBody3D
var _beams: Node3D
var _flashed := false
var _look := 0.0
var _refresh := 0.0
var _waited := 0.0
# How far it waits for the player, m, once it stands.
var _reach := INF
var _still := 0.0
var _free_until := -1.0
var _clock := 0.0
var _own := 0

var _band := JobBand.new()
var _card := ResultCard.new()
var _who := RacerCard.new()
var _marker := JobMarker.new()
var _cues := Cues.new()

@onready var _city: Node3D = get_parent()
@onready var _car: RigidBody3D = _city.get_node("Car")
@onready var _world: Node3D = _city.get_node("World")
@onready var _traffic: Node3D = _city.get_node("Traffic")
@onready var _racers: Node3D = _city.get_node("StreetRacers")
@onready var _hud: CanvasLayer = _city.get_node("Hud")
@onready var _patrol: Node3D = _city.get_node("Patrol")
@onready var _career: Node3D = _city.get_node("Career")


func _ready() -> void:
	for piece: Node in [_band, _card, _who, _marker, _cues]:
		add_child(piece)
	_card.car = _car
	_card.closed.connect(func() -> void: _career.call("follow_clock"))
	_patrol.connect("chased", _make_room)
	_patrol.connect("booked", _on_booked)
	_cast = _racers.call("cast")
	if ClassDB.class_exists(&"DcCareer"):
		_for_fun = ClassDB.instantiate(&"DcCareer") as RefCounted


## Whether the player is in a race with one of them.
func is_racing() -> bool:
	return _stage in [Stage.GRID, Stage.RACE]


## Whether one of them is waiting for the player, or racing.
func is_busy() -> bool:
	return _stage != Stage.FREE


## What it has on the screen, for whoever covers it.
func glass() -> Array:
	return [_band, _card, _who]


## The way of the race as the small map shows it.
func shown_way() -> Dictionary:
	return {"points": _flat_way() if is_racing() else PackedVector2Array(), "tone": Vao.DANGER}


## The finish, and everybody who is driving around, for the maps.
func map_points() -> Array:
	var out := []
	if is_racing():
		var race: Dictionary = _life.call("race")
		if not race.is_empty():
			out.append(_map_point("run", race["target"], race["finish"], Texts.FINISH))
		return out
	for racer: Dictionary in _traffic.call("racers"):
		var one: Dictionary = _cast[racer["who"]]
		var about: String = Texts.LEVEL % one["level"]
		out.append(_map_point("stake", racer["at"], one["name"], about))
	return out


func _map_point(kind: String, at: Transform3D, name_there: String, about: String) -> Dictionary:
	var flat := Vector2(at.origin.x, at.origin.z)
	return {"kind": kind, "at": flat, "name": name_there, "about": about}


func _make_room(chased: bool) -> void:
	_band.drop = UNDER_POLICE if chased else 0.0
	_card.drop = UNDER_POLICE if chased else 0.0
	if chased and _stage == Stage.CALLED:
		_leave()


func _physics_process(delta: float) -> void:
	if not driving:
		return
	_look -= delta
	_refresh -= delta
	var high: bool = _car.call("is_high_beam")
	var flash := high and not _flashed
	_flashed = high
	match _stage:
		Stage.FREE:
			_watch(flash)
		Stage.CALLED:
			_wait(delta)
		Stage.GRID, Stage.RACE:
			_race(delta)


# --- Meeting one


func _may_race() -> bool:
	if bool(_city.call("is_covered")) or bool(_patrol.call("is_after_player")):
		return false
	return not bool(_career.call("is_taken"))


func _watch(flash: bool) -> void:
	if _look <= 0.0:
		_look = LOOK_S
		_racer = _nearest() if _may_race() else {}
		_way = _way_from(_racer) if not _racer.is_empty() else {}
		if _racer.is_empty():
			_who.dismiss()
		else:
			_introduce()
	if flash and not _racer.is_empty() and not _way.is_empty():
		_call_out()


func _nearest() -> Dictionary:
	var best := {}
	var least := HIDE_M if _who.is_up() else SHOW_M
	for racer: Dictionary in _racers.call("ready_ones"):
		var away := (racer["at"] as Transform3D).origin.distance_to(_car.global_position)
		if away < least:
			least = away
			best = racer
	return best


# The longest race the street has room for, with a place beside the racer to start from:
# `{points, room, length, side}`, or nothing.
func _way_from(racer: Dictionary) -> Dictionary:
	for length in lengths:
		var way: Dictionary = _traffic.call("race_way", racer["id"], length)
		if way.is_empty():
			continue
		var room: Vector2 = (way["room"] as PackedVector2Array)[0]
		# Where in its lane the racer is does not matter: nobody else fits there.
		if maxf(room.x, room.y) < ROOM_M:
			return {}
		way["side"] = 1.0 if room.y >= ROOM_M else -1.0
		return way
	return {}


func _introduce() -> void:
	var who: int = _racer["who"]
	var pad := not Input.get_connected_joypads().is_empty()
	if not _who.is_up():
		# Working out what a car does takes a moment, and nobody changes parts out here.
		_own = _own_rating()
	var theirs: int = _racers.call("rating_of", who)
	_who.present(_cast[who], _stake_of(who), theirs, _own, not _way.is_empty(), pad)


# Whoever is broke still races, for the respect.
func _can_bet(who: int) -> bool:
	var career := PlayerCareer.active()
	if career == null:
		return false
	var status: Dictionary = (career.get("life") as RefCounted).call("status")
	return int(status["balance_cents"]) >= int(_cast[who]["stake_cents"])


func _stake_of(who: int) -> String:
	if PlayerCareer.active() == null:
		return Texts.FOR_FUN
	if not _can_bet(who):
		return Texts.FOR_RESPECT
	return _for_fun.call("money", _cast[who]["stake_cents"])


func _own_rating() -> int:
	var garage: RefCounted = PlayerGarage.shared().get("garage")
	return (garage.call("figures") as Dictionary)["rating"] if garage != null else 0


func _call_out() -> void:
	if not bool(_traffic.call("call_racer", _racer["id"], true)):
		return
	_card.dismiss()
	_stage = Stage.CALLED
	_waited = 0.0
	_reach = INF
	_cues.cue("pager")
	_who.answer(_cast[_racer["who"]]["talk"], Texts.PULLS_OVER)


# --- Lining up


func _wait(delta: float) -> void:
	_waited += delta
	var found := {}
	for racer: Dictionary in _traffic.call("racers"):
		if racer["id"] == _racer["id"]:
			found = racer
	var gone := found.is_empty() or bool(found.get("loose", true))
	var patience := WAITS_S if _marker.visible else SETTLES_S
	if gone or _waited > patience or not _may_race():
		_leave(true)
		return
	_racer = found
	if not bool(found["waits"]):
		_marker.visible = false
		_traffic.call("free_place")
		return
	var at: Transform3D = found["at"]
	var away := at.origin.distance_to(_car.global_position)
	if is_inf(_reach):
		_reach = maxf(WAITS_M, away + FURTHER_M)
	if away > _reach:
		_leave(true)
		return
	if _look <= 0.0 or _way.is_empty():
		_look = LOOK_S
		_way = _way_from(_racer)
		if _way.is_empty():
			_leave(true)
			return
	var side: float = _way["side"]
	var place := at.translated_local(Vector3(BESIDE_M * side, 0.0, 0.0))
	# Otherwise it fills up again at every green light.
	_traffic.call("save_place", place.origin)
	# Nobody starts a race from the back of a queue.
	var open: bool = _traffic.call("is_open_ahead", _racer["id"], COUNT_S)
	var talk: String = _cast[_racer["who"]]["talk"]
	if not _marker.visible:
		if not open:
			_who.answer(talk, Texts.QUEUE_AHEAD)
			return
		_waited = 0.0
		_marker.show_at(place, Vao.DANGER, _city.get("night"))
		_who.answer(talk, Texts.BESIDE % Texts.SIDES[side > 0.0])
	if open and _stands_at(place):
		_line_up()


func _stands_at(place: Transform3D) -> bool:
	var off := place.affine_inverse() * _car.global_position
	var straight := _car.global_basis.z.dot(place.basis.z)
	return (
		absf(off.z) < PLACE_M.x
		and absf(off.x) < PLACE_M.y
		and straight > STRAIGHT
		and _car.linear_velocity.length() < STOPPED_MPS
	)


func _line_up() -> void:
	var who: int = _racer["who"]
	var career := PlayerCareer.active()
	_life = career.get("life") if career != null else _for_fun
	var points: PackedVector3Array = _way["points"]
	var bets := _can_bet(who)
	if int(_life.call("enter_street_race", _world, who, points, _way["length"], bets)) > 0:
		_leave(true)
		return
	_car_of_rival = _racers.call("send", _racer)
	if _car_of_rival == null:
		_life.call("finish_race", false)
		_leave(true)
		return
	_stage = Stage.GRID
	_clock = 0.0
	_still = 0.0
	_free_until = -1.0
	_who.dismiss()
	_card.dismiss()
	_car.call("hold", true)
	_car.collision_layer = _racers.CARS_LAYER
	_car_of_rival.call("hold", true)
	if bool(_city.get("night")):
		_beams = CarBeams.new()
		_beams.set("car_path", _car_of_rival.get_path())
		add_child(_beams)
	_marker.show_at((_life.call("race") as Dictionary)["target"], Vao.DANGER, _city.get("night"))
	_hud.call("show_way", _flat_way(), Vao.DANGER)


# --- The race


func _race(delta: float) -> void:
	if not is_instance_valid(_car_of_rival) or bool(_city.call("is_covered")):
		# The player went somewhere else.
		_leave()
		return
	_clock += delta
	var news: String = _life.call(
		"step_race", _car.global_position, _car_of_rival.global_position, delta
	)
	match news:
		"3", "2", "1":
			Soundtrack.of(get_tree()).call("want", "race", "race", 3.0)
			_band.count(news)
			_cues.cue("count")
		"go":
			_go()
		"won", "lost", "strayed":
			_settle(news)
			return
	if _stage == Stage.GRID:
		_warm_up()
	else:
		_keep_going(delta)
	if _refresh <= 0.0:
		_refresh = REFRESH_S
		_show_race(_life.call("race"))


# Two stabs, and then the limiter until the start.
func _warm_up() -> void:
	var left := -float((_life.call("race") as Dictionary)["clock_s"])
	var stab := fposmod(_clock, 0.55) < 0.28
	_car_of_rival.call("set_controls", 1.0 if left < LIMITER_S or stab else 0.0, 0.0, 0.0, 1.0)


func _go() -> void:
	_cues.cue("go")
	_stage = Stage.RACE
	_traffic.call("free_place")
	_band.count(Texts.GO)
	_car.call("hold", false)
	_car_of_rival.call("hold", false)
	var race: Dictionary = _life.call("race")
	_car_of_rival.call(
		"race_among", _traffic, _way["points"], _way["room"], race["pace"], _city.call("grip")
	)


func _keep_going(delta: float) -> void:
	var at := _car_of_rival.global_position
	var along: float = _car_of_rival.call("route_distance")
	var arriving := along > float(_car_of_rival.call("route_length")) - 2.0 * PAST_M
	var still := _car_of_rival.linear_velocity.length() < STUCK_MPS and not arriving
	_still = _still + delta if still else 0.0
	if _still > STUCK_S:
		_still = 0.0
		_free_until = along + PAST_M
	var ahead := at - _car_of_rival.global_basis.z * AHEAD_M
	var solid: bool = _world.call("has_ground", at) and _world.call("has_ground", ahead)
	var glides := not solid or along < _free_until
	_car_of_rival.call("glide", glides)
	# Nobody is hit by a car that no longer minds what is in its way.
	_car_of_rival.collision_layer = 0 if glides else int(_racers.CARS_LAYER)


func _show_race(race: Dictionary) -> void:
	if race.is_empty():
		return
	var gap: float = race["player_m"] - race["rival_m"]
	var ahead := gap >= 0.0 and not bool(race["rival_home"])
	var place := "%s %s M" % ["1º  +" if ahead else "2º  -", absi(roundi(gap))]
	if absf(gap) < EVEN_M and not bool(race["rival_home"]):
		place = Texts.EVEN
		ahead = true
	var left := maxf(float(race["length_m"]) - float(race["player_m"]), 0.0)
	var stray: float = race["stray_left_s"]
	(
		_band
		. present(
			{
				"verb": Texts.AGAINST % (race["name"] as String).to_upper(),
				"place": (race["finish"] as String).to_upper(),
				"big": place,
				"small": "%d M" % (roundi(left / 10.0) * 10),
				"tone": Vao.DANGER,
				"big_tone": Vao.INK if ahead else Vao.DANGER,
				"alert": Texts.STRAY % ceili(stray) if stray >= 0.0 else "",
			}
		)
	)


func _settle(news: String) -> void:
	var race: Dictionary = _life.call("race")
	var won := news == "won"
	var respect: int = _life.call("finish_race", won)
	_end()
	if _life != _for_fun and bool(_life.call("told_on")):
		_patrol.call("tell_on", "racing")
	_cues.cue("paid" if won else "lost")
	if not won:
		Soundtrack.of(get_tree()).call("mourn")
	var title := Texts.WON if won else Texts.LOST
	var about: String = "“%s”" % race["lost_talk"] if won else Texts.LOST_ABOUT
	if not won and int(race["stake_cents"]) == 0:
		about = Texts.LOST_FOR_FUN
	if news == "strayed":
		title = Texts.STRAYED
		about = Texts.STRAYED_ABOUT
	var tone := Vao.PRIMARY if won else Vao.DANGER
	_card.present(title, about, _rows(race, won, respect), tone)


func _rows(race: Dictionary, won: bool, respect: int) -> Array:
	var time := maxf(race["clock_s"], 0.0)
	var clock := "%d:%04.1f" % [int(time / 60.0), fmod(time, 60.0)]
	var rows := [[Texts.TIME, clock.replace(".", ",")]]
	if _life == _for_fun:
		return rows + [[Texts.STAKE, Texts.FOR_FUN]]
	var sign := "+" if won else "-"
	if int(race["stake_cents"]) > 0:
		rows.append([Texts.STAKE, sign + _money(race["stake_cents"])])
	rows.append([Texts.RESPECT, "%s%d" % [sign, absi(respect)]])
	rows.append([Texts.TOTAL, _money((_life.call("status") as Dictionary)["balance_cents"])])
	return rows


# Pulled over in the middle of it: whoever is standing with the police did not win.
func _on_booked(_sentence: Dictionary) -> void:
	if _stage == Stage.CALLED:
		_leave()
	if not is_racing():
		return
	if not (_life.call("race") as Dictionary).is_empty():
		_life.call("finish_race", false)
	_end()
	_hud.call("notify", Texts.BUSTED_RACE)


func _end() -> void:
	_stage = Stage.FREE
	_look = 1.0
	_car.call("hold", false)
	_car.collision_layer = _racers.GROUND_LAYER
	_racers.call("let_go", _racer["who"])
	_car_of_rival = null
	if _beams != null:
		_beams.queue_free()
		_beams = null
	_band.clear()
	_marker.visible = false
	_racer = {}
	_way = {}
	Soundtrack.of(get_tree()).call("want", "race", "")
	_hud.call("show_way", PackedVector2Array(), Vao.PRIMARY)


# Nobody races after all.
func _leave(tell := false) -> void:
	_traffic.call("free_place")
	if is_racing():
		if not (_life.call("race") as Dictionary).is_empty():
			_life.call("finish_race", false)
		_end()
		return
	if _stage == Stage.CALLED:
		_traffic.call("call_racer", _racer["id"], false)
		if tell:
			_hud.call("notify", Texts.TIRED_OF_WAITING)
	_stage = Stage.FREE
	_look = 1.0
	_marker.visible = false
	_who.dismiss()
	_racer = {}
	_way = {}


func _flat_way() -> PackedVector2Array:
	var flat := PackedVector2Array()
	if _way.is_empty():
		return flat
	var gone := 0.0
	var points: PackedVector3Array = _way["points"]
	for i in points.size():
		if i > 0:
			gone += points[i].distance_to(points[i - 1])
		flat.append(Vector2(points[i].x, points[i].z))
		if gone >= float(_way["length"]):
			break
	return flat


func _money(cents: int) -> String:
	return _life.call("money", cents)
