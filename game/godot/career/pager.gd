# The pager: who is calling, for what and for how much, as a strip of pictures over the
# street that stops while it is open. A job shows its way on the map and a race, the car
# of who is calling. It only shows what DcCareer (Rust) offers and says what was picked.
extends CanvasLayer

signal delivery_picked(index: int)
signal race_picked(index: int)
signal track_picked
signal wait_picked
signal drop_picked

const Vao := preload("res://shared/ui/vao.gd")
const StripMenu := preload("res://shared/ui/strip_menu.gd")
const Texts := preload("res://career/career_texts.gd")
const WayPhotos := preload("res://career/way_photos.gd")
const SkyPicture := preload("res://career/sky_picture.gd")
const TrackPicture := preload("res://menu/track_picture.gd")
const StagePhotos := preload("res://menu/stage_photos.gd")
const PhotoBooth := preload("res://garage/photo_booth.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Wallet := preload("res://shared/career/wallet.gd")
## What is on the windscreen and steps aside for the menu joins this group.
const GLASS := &"glass"
## Where the words about what is in turn go, under the title, as in the garage.
const WORDS_AT := Vector2(96, 142)
const WORDS_WIDE := 1240.0
const ABOUT_SIZE := 25
const FACT_SIZE := 29
const LABEL_SIZE := 23
const FACT_GAP := 40.0
## The map over the car of a rival: its size and the part of the picture it shows.
const INSET := Vector2(176, 104)
const INSET_SHOWS := Rect2(150, 8, 420, 248)
## Share of the height that the street slides up, for the car to be seen above the strip.
const LIFT := 0.17
const LIFT_S := 0.18
## From inside the car there is nothing to lift, m.
const OUTSIDE_M := 2.0

var _life: RefCounted
var _world: Node3D
var _car: Node3D
var _hud: CanvasLayer
var _menu := StripMenu.new()
var _ways := WayPhotos.new()
var _photos := StagePhotos.new()
## Made at the first race: it builds a studio of its own.
var _booth: PhotoBooth
var _status := {}
## What was in sight before the pager.
var _hidden: Array[CanvasLayer] = []
## About the card in turn: a tag, a line in the customer's words, pairs
## of label and value and a last line of running text.
var _tag := ""
var _about := ""
var _facts: Array = []
var _foot := ""
var _camera: Camera3D
var _lifting: Tween


func _ready() -> void:
	layer = 20
	process_mode = Node.PROCESS_MODE_ALWAYS
	add_child(_ways)
	add_child(_photos)
	_menu.painter = _paint
	add_child(_menu)
	visible = false


## `hud` has the map of the streets.
func setup(life: RefCounted, world: Node3D, car: Node3D, hud: CanvasLayer) -> void:
	_life = life
	_world = world
	_car = car
	_hud = hud


func open() -> void:
	var map: Variant = _hud.get("map")
	if map != null:
		_ways.set_streets(map.streets_mesh())
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	get_tree().paused = true
	visible = true
	for sheet: Node in [_hud] + get_tree().get_nodes_in_group(GLASS):
		if sheet is CanvasLayer and (sheet as CanvasLayer).visible:
			(sheet as CanvasLayer).visible = false
			_hidden.append(sheet)
	_lift(true)
	_fill()


func close() -> void:
	visible = false
	_menu.strip.clear()
	_ways.clear()
	if _booth != null:
		_booth.forget()
	for sheet in _hidden:
		if is_instance_valid(sheet):
			sheet.visible = true
	_hidden.clear()
	_lift(false)
	get_tree().paused = false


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


# Slides the picture of the street without turning the camera, so that the houses stay
# upright.
func _lift(on: bool) -> void:
	if _lifting != null:
		_lifting.kill()
	if on:
		_camera = get_viewport().get_camera_3d()
	if not is_instance_valid(_camera):
		return
	var away := _camera.global_position.distance_to(_car.global_position)
	var offset := 0.0
	if on and away > OUTSIDE_M:
		offset = -2.0 * away * tan(deg_to_rad(_camera.fov) * 0.5) * LIFT
	_lifting = create_tween()
	_lifting.tween_property(_camera, "v_offset", offset, LIFT_S).set_ease(Tween.EASE_OUT)


# --- Cards


func _fill() -> void:
	_status = _life.call("status")
	var strip := _menu.strip
	strip.clear()
	_ways.clear()
	_menu.tabs.show_tabs({"pager": Texts.PAGER}, "pager")
	var job: Dictionary = _life.call("delivery")
	if job.is_empty():
		_fill_offers()
	else:
		_fill_running(job)
	strip.focus_first()
	strip.settle()
	_menu.queue_redraw()


# The safe answer comes first: whoever only confirms goes on with the job.
func _fill_running(job: Dictionary) -> void:
	var strip := _menu.strip
	var left := func() -> String: return clock(job["left_s"])
	var on := strip.add_entry(Texts.CARRY_ON, left, close)
	on.picture = _ways.shoot(_way_now, _car, Vao.PRIMARY)
	on.glows = true
	on.focus_entered.connect(_describe_running.bind(job))
	var drop := strip.add_action(Texts.DROP, _pick.bind(drop_picked))
	drop.band_tone = Vao.DANGER
	drop.picture = _photo_of_car()
	drop.focus_entered.connect(_say.bind("", Texts.DROP_ABOUT))


func _fill_offers() -> void:
	var at := _car.global_position
	var ahead := -_car.global_basis.z
	var jobs: Array = _life.call("deliveries", _world, at, ahead)
	for i in jobs.size():
		_add_delivery(jobs[i], i)
	var races: Array = _life.call("races", _world, at, ahead)
	for i in races.size():
		_add_race(races[i], i)
	var strip := _menu.strip
	if bool(_status["track_open"]):
		var cost: int = _life.call("track_cents")
		var track := strip.add_entry(Texts.TRACK_DAY, _price.bind(cost), _pick_track.bind(cost))
		track.picture = TrackPicture.paint
		track.glows = true
		track.focus_entered.connect(_describe_track)
	var night: bool = _status["night"]
	var sleep := strip.add_action(
		Texts.WAIT_MORNING if night else Texts.WAIT_NIGHT, _pick.bind(wait_picked)
	)
	sleep.picture = SkyPicture.paint.bind(night)
	sleep.glows = true
	sleep.focus_entered.connect(_describe_wait.bind((jobs + races).is_empty()))


func _add_delivery(job: Dictionary, index: int) -> void:
	var card := _menu.strip.add_entry(
		(job["cargo"] as String).to_upper(),
		_money.bind(job["pay_cents"]),
		_pick.bind(delivery_picked, index)
	)
	card.picture = _ways.shoot(_ways_to.bind(false, index), _car, Vao.PRIMARY)
	card.glows = true
	card.focus_entered.connect(_describe_delivery.bind(job))


func _add_race(race: Dictionary, index: int) -> void:
	var title: String = Texts.AGAIN if race["again"] else Texts.RACE
	var card := _menu.strip.add_entry(
		title % (race["name"] as String).to_upper(),
		_price.bind(race["stake_cents"], Texts.BET),
		_pick_race.bind(race, index)
	)
	card.band_tone = Vao.DANGER
	var way := _ways.shoot(_ways_to.bind(true, index), _car, Vao.DANGER)
	var photo := _photo_of_rival(race["name"])
	if photo == null:
		card.picture = way
		card.glows = true
	else:
		card.picture = photo
		card.over = _paint_inset.bind(way)
	card.focus_entered.connect(_describe_race.bind(race))


# --- Pictures


func _ways_to(is_race: bool, index: int) -> Dictionary:
	return _life.call("preview", _world, _car.global_position, -_car.global_basis.z, is_race, index)


func _way_now() -> Dictionary:
	return {"way": _life.call("way", _world, _car.global_position, -_car.global_basis.z)}


func _photo_of_car() -> Texture2D:
	var at := StagePhotos.around(_car, Vector3(0, 0.74, 0), 212.0, 6.0, 5.6)
	return _photos.shoot("car", at, 40.0)


# The car a rival comes with, as it stands at the meeting point.
func _photo_of_rival(rival: String) -> Texture2D:
	for owner: Dictionary in _life.call("cast"):
		if owner["name"] == rival:
			if _booth == null:
				_booth = PhotoBooth.new()
				add_child(_booth)
				_booth.setup(PlayerGarage.shared().get("garage"))
			return _booth.of_look(PlayerGarage.of(owner).call("look"))
	return null


# The way of the race in the top corner of the photo.
func _paint_inset(on: CanvasItem, area: Rect2, share: float, way: Texture2D) -> void:
	if share < 0.5:
		return
	var alpha := (share - 0.5) * 2.0
	var at := Vector2(area.end.x - INSET.x - 14.0, area.position.y + 14.0)
	var edge := Vector2(3.0 * (1.0 + Vao.SLANT), 3.0)
	Vao.plate(on, at - edge, INSET + edge * 2.0, Color(Vao.INK, alpha))
	var lean := INSET.y * Vao.SLANT
	var corners := PackedVector2Array(
		[
			Vector2(lean, 0),
			Vector2(INSET.x, 0),
			Vector2(INSET.x - lean, INSET.y),
			Vector2(0, INSET.y)
		]
	)
	var shape := PackedVector2Array()
	var uvs := PackedVector2Array()
	for corner in corners:
		shape.append(at + corner)
		uvs.append(
			(INSET_SHOWS.position + corner / INSET * INSET_SHOWS.size) / Vector2(WayPhotos.SIZE)
		)
	on.draw_colored_polygon(shape, Color(1, 1, 1, alpha), uvs, way)


# --- Picking


func _money(cents: int) -> String:
	return _life.call("money", cents)


# What it costs to take part, or how much is missing for it.
func _price(cents: int, words := "%s") -> Dictionary:
	var short := cents - int(_status["balance_cents"])
	if short > 0:
		return {"text": Texts.MISSING % _money(short), "tone": Vao.DANGER}
	return {"text": words % _money(cents), "tone": Vao.BESIDE}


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
	_menu.strip.remark = Texts.SHORT % _money(short)
	_menu.strip.alarm = true
	return false


# --- Words


func _describe_delivery(job: Dictionary) -> void:
	var kind: String = Texts.KINDS[job["kind"]]
	if "%d" in kind:
		kind = kind % int(job["kg"])
	_say(
		kind,
		job["about"],
		[
			[Texts.PICK_UP, (job["pickup"] as String).to_upper()],
			[Texts.TAKE, (job["drop"] as String).to_upper()],
			[Texts.TIP, Texts.UP_TO % _money(job["tip_cents"])],
		],
		"%s   %s" % [_far(job["length_m"]), clock(job["deadline_s"])],
		Texts.ACCEPT
	)


func _describe_running(job: Dictionary) -> void:
	var loaded: bool = job["loaded"]
	_say(
		(job["cargo"] as String).to_upper(),
		"",
		[[Texts.TAKE if loaded else Texts.PICK_UP, (job["street"] as String).to_upper()]]
	)


func _describe_race(race: Dictionary) -> void:
	_say(
		"",
		"“%s”" % race["talk"],
		[
			[Texts.START, (race["street"] as String).to_upper()],
			[Texts.FINISH, (race["finish"] as String).to_upper()],
		],
		_far(race["length_m"]),
		Texts.ACCEPT
	)


func _describe_track() -> void:
	var facts := []
	for medal: Dictionary in _life.call("medals"):
		var prize := _money(medal["prize_cents"])
		facts.append(
			[Texts.MEDALS[medal["key"]], "%s   %s" % [clock(medal["time_s"], true), prize]]
		)
	var best: float = _status["best_lap_s"]
	_say(
		"",
		Texts.TRACK_ABOUT,
		facts,
		"%s %s" % [Texts.BEST, clock(best, true)] if best > 0.0 else ""
	)


func _describe_wait(is_quiet: bool) -> void:
	var night: bool = _status["night"]
	var about: String = Texts.WAIT_MORNING_ABOUT if night else Texts.WAIT_NIGHT_ABOUT
	_say(
		"",
		Texts.NO_JOBS if is_quiet else about,
		[[Texts.WEATHER, Texts.WEATHERS[_status["weather"]]]]
	)
	var next: Dictionary = _life.call("out_of_reach")
	if not next.is_empty():
		_foot = Texts.NEXT_RIVAL % [next["name"], next["respect"], _status["respect"]]


func _say(tag: String, about: String, facts := [], remark := "", verb := Texts.CHOOSE) -> void:
	_tag = tag
	_about = about
	_facts = facts
	_foot = ""
	_menu.strip.alarm = false
	_menu.strip.remark = remark
	_menu.queue_redraw()
	_menu.hints.show_hints([["ENTER", "A", verb, Callable()], ["ESC", "B", Texts.CLOSE, close]])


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


func _paint(on: Control) -> void:
	Vao.glow(on, Rect2(-260, 40, 1700, 330), Color(Vao.SHADE, 0.6))
	var x := WORDS_AT.x
	var y := WORDS_AT.y + 24.0
	if not _tag.is_empty():
		Vao.text(on, _tag, Vector2(x, y), 27, Vao.SOFT)
		x += Vao.width(_tag, 27) + 18.0
	var tall := 27.0
	if not _about.is_empty():
		var at := Vector2(x, WORDS_AT.y - 3.0)
		tall = Vao.paragraph(on, _about, at, WORDS_WIDE - x, ABOUT_SIZE, Vao.INK)
	y += tall + 22.0
	x = WORDS_AT.x
	for fact: Array in _facts:
		var label: String = fact[0]
		var words: String = fact[1]
		var wide := Vao.width(label, LABEL_SIZE) + 12.0 + Vao.width(words, FACT_SIZE)
		if x > WORDS_AT.x and x + wide > WORDS_WIDE:
			x = WORDS_AT.x
			y += 42.0
		Vao.text(on, label, Vector2(x, y), LABEL_SIZE, Vao.BESIDE)
		var after := x + Vao.width(label, LABEL_SIZE) + 12.0
		Vao.text(on, words, Vector2(after, y), FACT_SIZE, Vao.INK)
		x += wide + FACT_GAP
	if not _foot.is_empty():
		Vao.paragraph(on, _foot, Vector2(WORDS_AT.x, y + 14.0), WORDS_WIDE, 23, Vao.BESIDE)
	Wallet.paint(on)
