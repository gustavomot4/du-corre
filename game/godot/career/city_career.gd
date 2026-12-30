# The career out in the streets: opens the pager, leads the player to the job or
# the race that was picked and settles it. The rules and the money are in
# DcCareer (Rust); this moves the scene along.
extends Node3D

enum Stage { FREE, DELIVERY, MEET, GRID, RACE }

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://career/career_texts.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const Cues := preload("res://career/cues.gd")
const JobBand := preload("res://career/job_band.gd")
const JobMarker := preload("res://career/job_marker.gd")
const Pager := preload("res://career/pager.gd")
const ResultCard := preload("res://career/result_card.gd")
const Rival := preload("res://career/rival.gd")
const Trip := preload("res://shared/trip.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")
const MapTexts := preload("res://city_map/map_texts.gd")
const PoliceTexts := preload("res://police/police_texts.gd")

const REFRESH_S := 0.1
## The way is worked out again after this long, if the car moved this far, m.
const WAY_S := 0.6
const WAY_MOVE_M := 12.0
const NEAR_STOP_M := 30.0
const HURRY_S := 20.0
## The beaten rival drives on for a while before leaving.
const LEAVE_S := 16.0
## Above the road, as the car stands on its wheels.
const LIFT_M := 0.15
## Side by side: nobody is ahead yet, m.
const EVEN_M := 2.0
## How far the strip and the result come down while the police has the top of the screen.
const UNDER_POLICE := 178.0

## Off while the title screen is up.
var driving := true

var _stage := Stage.FREE
var _life: RefCounted
var _rival: Rival
var _way := PackedVector3Array()
var _way_from := Vector3.INF
var _way_age := 0.0
var _refresh := 0.0
var _hinted := false
var _handling := false

var _band: JobBand
var _card: ResultCard
var _marker: JobMarker
var _pager: Pager
var _cues: Cues

@onready var _city: Node3D = get_parent()
@onready var _car: RigidBody3D = _city.get_node("Car")
@onready var _world: Node3D = _city.get_node("World")
@onready var _traffic: Node3D = _city.get_node("Traffic")
@onready var _hud: CanvasLayer = _city.get_node("Hud")
@onready var _patrol: Node3D = _city.get_node("Patrol")
@onready var _meet_point: Node3D = _city.get_node("Meet")
@onready var _street: Node3D = _city.get_node("StreetRace")


func _ready() -> void:
	_band = JobBand.new()
	add_child(_band)
	_card = ResultCard.new()
	_card.car = _car
	_card.closed.connect(follow_clock)
	add_child(_card)
	_marker = JobMarker.new()
	add_child(_marker)
	_pager = Pager.new()
	_pager.delivery_picked.connect(_take_delivery)
	_pager.race_picked.connect(_take_race)
	_pager.track_picked.connect(_go_to_track)
	_pager.wait_picked.connect(_wait)
	_pager.drop_picked.connect(_drop)
	add_child(_pager)
	_cues = Cues.new()
	add_child(_cues)
	_patrol.connect("chased", _make_room)
	_patrol.connect("booked", _on_booked)
	_meet_point.connect("reached", _on_reached)
	_hud.get_node("PauseMenu").set("garage_shut", _why_not_now)
	enter()


## Takes up the career that is active now, or steps aside without one.
func enter() -> void:
	var career := PlayerCareer.active()
	_life = career.get("life") if career != null else null
	set_physics_process(_life != null)
	_rest()
	if _life == null:
		return
	_pager.setup(_life, _world, _car, _hud)
	var status: Dictionary = _life.call("status")
	_city.call("set_sky", status["hour"], status["weather"])
	# Whoever left in the middle of a race lost it.
	if not (_life.call("race") as Dictionary).is_empty():
		_life.call("finish_race", false)
	var job: Dictionary = _life.call("delivery")
	if not job.is_empty():
		_stage = Stage.DELIVERY
		if job["loaded"]:
			_car.call("carry", job["kg"])


# The top of the screen is for the police while they are after the player.
func _make_room(chased: bool) -> void:
	_band.drop = UNDER_POLICE if chased else 0.0
	_card.drop = UNDER_POLICE if chased else 0.0


## Whether the streets belong to a race now.
func is_racing() -> bool:
	return _stage in [Stage.GRID, Stage.RACE] or bool(_street.call("is_racing"))


## Whether the player already has a job or a race to go to.
func is_taken() -> bool:
	return _stage != Stage.FREE


## What the career has on the screen, for whoever covers it.
func glass() -> Array:
	return [_band, _card] + (_street.call("glass") as Array)


## The way to the job or to the race, as the small map shows it.
func shown_way() -> Dictionary:
	if bool(_street.call("is_racing")):
		return _street.call("shown_way")
	var tone := Vao.PRIMARY if _stage in [Stage.FREE, Stage.DELIVERY] else Vao.DANGER
	return {"points": _flat_way(), "tone": tone}


## Where the career wants the player, for the maps (city_map/city_map.gd).
func map_points() -> Array:
	match _stage:
		Stage.DELIVERY:
			var job: Dictionary = _life.call("delivery")
			var verb: String = Texts.TAKE if job["loaded"] else Texts.PICK_UP
			var about := "%s   %s" % [verb, _name_of(job, job["loaded"])]
			return [_map_point("job", job["target"], job["street"], about)]
		Stage.MEET:
			var race: Dictionary = _life.call("race")
			var about := Texts.MEET % (race["name"] as String).to_upper()
			return [_map_point("run", race["start"], race["street"], about)]
		Stage.GRID, Stage.RACE:
			var race: Dictionary = _life.call("race")
			return [_map_point("run", race["target"], race["finish"], Texts.FINISH)]
	return _street.call("map_points")


## Who is calling now. The pager offers the same.
func map_offers() -> Array:
	if _life == null or _stage != Stage.FREE or not _why_not_now().is_empty():
		return []
	if bool(_street.call("is_busy")):
		return []
	_tell_meeting()
	var at := _car.global_position
	var ahead := -_car.global_basis.z
	var out := []
	for job: Dictionary in _life.call("deliveries", _world, at, ahead):
		var about := MapTexts.OFFER_ABOUT % _money(job["pay_cents"])
		out.append({"kind": "offer", "at": job["at"], "name": job["cargo"], "about": about})
	for race: Dictionary in _life.call("races", _world, at, ahead):
		var about := MapTexts.RACE_ABOUT % _money(race["stake_cents"])
		out.append({"kind": "stake", "at": race["at"], "name": race["name"], "about": about})
	return out


func _map_point(kind: String, place: Transform3D, street: String, about: String) -> Dictionary:
	var at := Vector2(place.origin.x, place.origin.z)
	return {"kind": kind, "at": at, "name": street, "about": about}


func open_pager() -> void:
	if _life == null or bool(_street.call("is_busy")) or is_racing():
		return
	if bool(_city.call("is_covered")):
		return
	if not _why_not_now().is_empty():
		_hud.call("notify", _why_not_now())
		return
	# With a result still on screen the sky may be a job behind the clock.
	follow_clock()
	_tell_meeting()
	_cues.cue("pager")
	_pager.open()


func _tell_meeting() -> void:
	if bool(_meet_point.call("exists")):
		_life.call("meet_at", _meet_point.call("place"))


# Everybody who races stands there at night: say so once per visit.
func _on_reached() -> void:
	if driving and _life != null and _stage == Stage.FREE and _why_not_now().is_empty():
		var pad := not Input.get_connected_joypads().is_empty()
		_hud.call("notify", Texts.MEETING_PAD if pad else Texts.MEETING)


# Nobody does business with a siren behind them.
func _why_not_now() -> String:
	return PoliceTexts.BUSY if bool(_patrol.call("is_after_player")) else ""


func _unhandled_input(event: InputEvent) -> void:
	if driving and InputMap.has_action("dc_pager") and event.is_action_pressed("dc_pager"):
		get_viewport().set_input_as_handled()
		open_pager()


func _physics_process(delta: float) -> void:
	if not driving:
		return
	if not _hinted:
		_hinted = true
		var pad := not Input.get_connected_joypads().is_empty()
		_hud.call("notify", Texts.HINT_PAD if pad else Texts.HINT)
	_way_age += delta
	_refresh -= delta
	match _stage:
		Stage.DELIVERY:
			_deliver(delta)
		Stage.MEET:
			_meet()
		Stage.GRID, Stage.RACE:
			_race(delta)


# --- Delivery


func _take_delivery(index: int) -> void:
	if bool(_life.call("take_delivery", index)):
		_card.dismiss()
		_stage = Stage.DELIVERY
		_point_at((_life.call("delivery") as Dictionary)["target"], Vao.PRIMARY)


func _drop() -> void:
	_life.call("drop_delivery")
	_stand_still(false)
	_car.call("carry", 0.0)
	_rest()
	follow_clock()


func _deliver(delta: float) -> void:
	var news: Dictionary = _life.call("step_delivery", _car, delta)
	_stand_still(float(_life.call("handling")) > 0.0)
	match news.get("event", ""):
		"loaded":
			var job: Dictionary = _life.call("delivery")
			_car.call("carry", job["kg"])
			_cues.cue("loaded")
			_point_at(job["target"], Vao.PRIMARY)
		"delivered":
			_deliver_done(news)
			return
		"ruined":
			_fail(Texts.RUINED, Texts.RUINED_ABOUT)
			return
		"gave_up":
			_fail(Texts.GAVE_UP, Texts.GAVE_UP_ABOUT)
			return
	if _refresh <= 0.0:
		_refresh = REFRESH_S
		_show_delivery(_life.call("delivery"))


# Whoever stops by braking would be reversing before the boot is shut.
func _stand_still(on: bool) -> void:
	if on != _handling:
		_handling = on
		_car.call("hold", on)


func _show_delivery(job: Dictionary) -> void:
	if not _marker.visible:
		_point_at(job["target"], Vao.PRIMARY)
	_follow_way(Vao.PRIMARY)
	_marker.set_done(job["handling"])
	var loaded: bool = job["loaded"]
	var left: float = job["left_s"]
	var late := loaded and left < 0.0
	var away := _away(job["target"])
	var slow := away < NEAR_STOP_M and _car.linear_velocity.length() > 0.8
	var content := {
		"verb": "%s   %s" % [Texts.TAKE if loaded else Texts.PICK_UP, _name_of(job, loaded)],
		"place": (job["street"] as String).to_upper(),
		"big": Texts.LATE if late else Pager.clock(left),
		"small": _metres(),
		"tone": Vao.PRIMARY,
		"big_tone": Vao.DANGER if loaded and left < HURRY_S else Vao.INK,
		"condition": _condition_to_show(job) if loaded else -1.0,
		"alert": Texts.STOP_HERE if slow else "",
	}
	_band.present(content)


# Boxes nobody minds only get a bar once something happened to them.
func _condition_to_show(job: Dictionary) -> float:
	var condition := snappedf(job["condition"], 0.01)
	return condition if job["delicate"] or condition < 0.98 else -1.0


func _name_of(job: Dictionary, loaded: bool) -> String:
	return (job["cargo"] if loaded else job["from"] as String).to_upper()


func _deliver_done(news: Dictionary) -> void:
	_car.call("carry", 0.0)
	_rest()
	_cues.cue("paid")
	var late: bool = news["late"]
	(
		_card
		. present(
			Texts.DELIVERED_LATE if late else Texts.DELIVERED,
			"",
			[
				[Texts.JOB, "+" + _money(news["pay_cents"])],
				[Texts.TIP, "+" + _money(news["tip_cents"])],
				_balance_row(),
			],
			Vao.DANGER if late else Vao.PRIMARY
		)
	)


func _fail(title: String, about: String) -> void:
	_car.call("carry", 0.0)
	_rest()
	_cues.cue("lost")
	_card.present(title, about, [[Texts.JOB, _money(0)], _balance_row()], Vao.DANGER)


# Caught by the police: what they took is no longer to be done.
func _on_booked(sentence: Dictionary) -> void:
	if not sentence["lost_job"] and not sentence["lost_race"]:
		return
	_stand_still(false)
	_car.call("carry", 0.0)
	_rest()


# --- Race


func _take_race(index: int) -> void:
	if int(_life.call("enter_race", index)) > 0:
		return
	_card.dismiss()
	_stage = Stage.MEET
	_point_at((_life.call("race") as Dictionary)["start"], Vao.DANGER)


func _meet() -> void:
	var wait := _why_not_now()
	if wait.is_empty() and bool(_life.call("is_at_start", _car)):
		_line_up()
		return
	if _refresh > 0.0:
		return
	_refresh = REFRESH_S
	var race: Dictionary = _life.call("race")
	_follow_way(Vao.DANGER)
	var name_up := (race["name"] as String).to_upper()
	var content := {
		"verb": Texts.MEET % name_up,
		"place": (race["street"] as String).to_upper(),
		"big": _money(race["stake_cents"]),
		"small": _metres(),
		"tone": Vao.DANGER,
		"alert": wait if _away(race["start"]) >= NEAR_STOP_M or wait else Texts.STOP_HERE,
	}
	_band.present(content)


func _line_up() -> void:
	var race: Dictionary = _life.call("race")
	_stage = Stage.GRID
	_marker.visible = false
	_band.clear()
	_traffic.call("close_streets", true)
	_patrol.set("off_duty", true)
	_meet_point.call("lend", race["id"])
	_car.global_transform = (race["grid"] as Transform3D).translated(Vector3.UP * (LIFT_M - 0.5))
	_car.call("reset_car")
	_car.call("hold", true)
	_car.collision_layer = Rival.CARS_LAYER
	_rival = Rival.new()
	add_child(_rival)
	_rival.setup(race, _car, _world, _city.get("night"), _city.call("wetness"), _city.call("grip"))
	_rival.car.global_transform = (race["rival_grid"] as Transform3D).translated(
		Vector3.UP * (LIFT_M - 0.5)
	)
	_rival.car.call("reset_car")
	_rival.car.call("hold", true)
	_way = race["way"]
	_draw_way(Vao.DANGER)
	_point_at(race["target"], Vao.DANGER, false)
	var curtain: Node = _city.call("cover", race["name"], true)
	# Behind the curtain the sky catches up: a race runs under one light.
	_city.call("apply_look")
	set_physics_process(false)
	curtain.connect("tree_exited", set_physics_process.bind(true))


func _race(delta: float) -> void:
	var news: String = _life.call(
		"step_race", _car.global_position, _rival.car.global_position, delta
	)
	match news:
		"3", "2", "1":
			# The strongest part of the song falls on the start.
			var mood := "story" if bool(_life.call("race")["boss"]) else "race"
			Soundtrack.of(get_tree()).call("want", "race", mood, 3.0)
			_band.count(news)
			_cues.cue("count")
		"go":
			_cues.cue("go")
			_stage = Stage.RACE
			_band.count(Texts.GO)
			_car.call("hold", false)
			_rival.go()
		"won", "lost", "strayed":
			_settle(news)
			return
	if _refresh <= 0.0:
		_refresh = REFRESH_S
		_show_race(_life.call("race"))


func _show_race(race: Dictionary) -> void:
	var gap: float = race["player_m"] - race["rival_m"]
	var ahead := gap >= 0.0 and not bool(race["rival_home"])
	var place := "%s %s M" % ["1º  +" if ahead else "2º  -", absi(roundi(gap))]
	if absf(gap) < EVEN_M and not bool(race["rival_home"]):
		place = Texts.EVEN
		ahead = true
	var left := maxf(float(race["length_m"]) - float(race["player_m"]), 0.0)
	var stray: float = race["stray_left_s"]
	var content := {
		"verb": Texts.AGAINST % (race["name"] as String).to_upper(),
		"place": (race["finish"] as String).to_upper(),
		"big": place,
		"small": "%d M" % (roundi(left / 10.0) * 10),
		"tone": Vao.DANGER,
		"big_tone": Vao.INK if ahead else Vao.DANGER,
		"alert": Texts.STRAY % ceili(stray) if stray >= 0.0 else "",
	}
	_band.present(content)


func _settle(news: String) -> void:
	var race: Dictionary = _life.call("race")
	var won := news == "won"
	var respect: int = _life.call("finish_race", won)
	var stake: int = race["stake_cents"]
	_let_go(_rival)
	_rival = null
	_car.collision_layer = Rival.GROUND_LAYER
	_traffic.call("close_streets", false)
	_patrol.set("off_duty", false)
	if bool(_life.call("told_on")):
		_patrol.call("tell_on", "racing")
	_rest()
	_cues.cue("paid" if won else "lost")
	if not won:
		Soundtrack.of(get_tree()).call("mourn")
	var title := Texts.WON if won else Texts.LOST
	var about: String = "“%s”" % race["lost_talk"] if won else Texts.LOST_ABOUT
	if news == "strayed":
		title = Texts.STRAYED
		about = Texts.STRAYED_ABOUT
	var sign := "+" if won else "-"
	(
		_card
		. present(
			title,
			about,
			[
				[Texts.STAKE, sign + _money(stake)],
				[Texts.RESPECT, "%s%d" % [sign, absi(respect)]],
				_balance_row(),
			],
			Vao.PRIMARY if won else Vao.DANGER
		)
	)


# The rival slows down past the finish and is gone once nobody looks.
func _let_go(rival: Rival) -> void:
	get_tree().create_timer(LEAVE_S, false).timeout.connect(
		func() -> void:
			if is_instance_valid(rival):
				rival.queue_free()
				_meet_point.call("lend", "")
	)


# --- The clock and the way


func _go_to_track() -> void:
	if int(_life.call("enter_track")) == 0:
		Trip.to_track(get_tree(), _car)


# Hours of sleep pass behind a curtain.
func _wait() -> void:
	_life.call("wait")
	var status: Dictionary = _life.call("status")
	_city.call("cover", "%s   %s" % [Texts.DAY % status["day"], status["clock"]])
	_city.call("set_sky", status["hour"], status["weather"])


## The day goes on with every job done, and the sky drifts along with it.
func follow_clock() -> void:
	if _life == null or _stage != Stage.FREE:
		return
	var status: Dictionary = _life.call("status")
	if not is_equal_approx(status["hour"], _city.get("hour")):
		_city.call("drift_sky", status["hour"], status["weather"])


func _rest() -> void:
	Soundtrack.of(get_tree()).call("want", "race", "")
	_stage = Stage.FREE
	_band.clear()
	_marker.visible = false
	_way = PackedVector3Array()
	_way_from = Vector3.INF
	if _hud.is_node_ready():
		_draw_way(Vao.PRIMARY)


func _point_at(target: Transform3D, tone: Color, find_way := true) -> void:
	_marker.show_at(target, tone, _city.get("night"))
	if find_way:
		_way_from = Vector3.INF
		_follow_way(tone)


func _follow_way(tone: Color) -> void:
	var at := _car.global_position
	var moved := _way_from.is_equal_approx(Vector3.INF) or at.distance_to(_way_from) > WAY_MOVE_M
	if not moved or (_way_age < WAY_S and _way_from != Vector3.INF):
		return
	_way_age = 0.0
	_way_from = at
	_way = _life.call("way", _world, at, -_car.global_basis.z)
	_draw_way(tone)


func _draw_way(tone: Color) -> void:
	_hud.call("show_way", _flat_way(), tone)


func _flat_way() -> PackedVector2Array:
	var flat := PackedVector2Array()
	for p in _way:
		flat.append(Vector2(p.x, p.z))
	return flat


func _away(target: Transform3D) -> float:
	var gap := target.origin - _car.global_position
	return Vector2(gap.x, gap.z).length()


# What is left of the way, from where the car is.
func _metres() -> String:
	var total := -_way_from.distance_to(_car.global_position) if _way_from != Vector3.INF else 0.0
	for i in _way.size() - 1:
		total += _way[i].distance_to(_way[i + 1])
	total = maxf(total, 0.0)
	if total >= 1000.0:
		return "%s KM" % String.num(total / 1000.0, 1).pad_decimals(1).replace(".", ",")
	return "%d M" % (roundi(total / 10.0) * 10)


func _money(cents: int) -> String:
	return _life.call("money", cents)


func _balance_row() -> Array:
	return [Texts.TOTAL, _money((_life.call("status") as Dictionary)["balance_cents"])]
