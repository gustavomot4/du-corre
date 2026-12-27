# A track day on the test circuit: three timed laps, paid by the medal. Sleeps
# unless the player came here from the pager. DcCareer (Rust) keeps the time.
extends Node

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://career/career_texts.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const JobBand := preload("res://career/job_band.gd")
const ResultCard := preload("res://career/result_card.gd")
const Pager := preload("res://career/pager.gd")
const Trip := preload("res://shared/trip.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")

@export var car_path: NodePath
@export var track_path: NodePath
@export var hud_path: NodePath
## Where the start line is, along the circuit's centre line, m.
@export var line: Node3D

var _life: RefCounted
var _band: JobBand
var _card: ResultCard
var _line_m := 0.0
var _length := 0.0

@onready var _car: Node3D = get_node(car_path)
@onready var _track: Node3D = get_node(track_path)


func _ready() -> void:
	var career := PlayerCareer.active()
	set_physics_process(false)
	Soundtrack.of(get_tree()).set("late", false)
	Soundtrack.of(get_tree()).call("arrive", "street")
	if career == null or not Trip.track_day:
		return
	Trip.track_day = false
	_life = career.get("life")
	_band = JobBand.new()
	add_child(_band)
	_card = ResultCard.new()
	_card.car = _car
	_card.closed.connect(func() -> void: Trip.back(get_tree()))
	add_child(_card)
	_start.call_deferred()


func _start() -> void:
	_length = _track.call("length")
	_line_m = _track.call("offset_of", line.global_position)
	_life.call("open_track", _length)
	get_node(hud_path).call("notify", Texts.TRACK_WARM)
	set_physics_process(true)


func _physics_process(delta: float) -> void:
	var at: float = _track.call("offset_of", _car.global_position)
	var news: Dictionary = _life.call("step_track", fposmod(at - _line_m, _length), delta)
	match news.get("event", ""):
		"started":
			Soundtrack.of(get_tree()).call("want", "race", "race", 0.0)
			_band.count(Texts.GO)
		"lap":
			_band.count(Pager.clock(news["time_s"], true))
		"over":
			_finish(news)
			return
	_show(_life.call("track_day"))


func _show(day: Dictionary) -> void:
	var lap: int = day["lap"]
	var best: float = day["best_s"]
	var gold := Pager.clock((_life.call("medals") as Array)[0]["time_s"], true)
	var content := {
		"verb": Texts.TRACK_DAY,
		"place": Texts.LAP % [lap, day["laps"]] if lap > 0 else Texts.OUT_LAP,
		"big": _tenths(day["lap_s"]) if lap > 0 else "0:00,0",
		"small":
		(
			"%s %s" % [Texts.BEST, Pager.clock(best, true)]
			if best > 0.0
			else "%s %s" % [Texts.MEDALS["gold"], gold]
		),
		"tone": Vao.PRIMARY,
	}
	_band.present(content)


func _tenths(seconds: float) -> String:
	var minutes := int(seconds / 60.0)
	return ("%d:%04.1f" % [minutes, floorf((seconds - minutes * 60.0) * 10.0) / 10.0]).replace(
		".", ","
	)


func _finish(news: Dictionary) -> void:
	set_physics_process(false)
	_band.clear()
	var medal: Dictionary = news["medal"]
	var best: float = news["best_s"]
	var status: Dictionary = _life.call("status")
	var rows := [[Texts.LAP_TIME, Pager.clock(best, true)]]
	if not medal.is_empty():
		rows.append([Texts.PRIZE, "+" + str(_life.call("money", medal["prize_cents"]))])
		rows.append([Texts.RESPECT, "+%d" % medal["respect"]])
	rows.append([Texts.TOTAL, _life.call("money", status["balance_cents"])])
	var title: String = Texts.MEDALS[medal["key"]] if not medal.is_empty() else Texts.NO_MEDAL
	var about := ""
	if medal.is_empty():
		var bronze: float = (_life.call("medals") as Array)[-1]["time_s"]
		about = Texts.NO_MEDAL_ABOUT % Pager.clock(best - bronze, true)
	_card.present(title, about, rows, Vao.DANGER if medal.is_empty() else Vao.PRIMARY)
