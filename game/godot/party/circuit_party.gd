# A race between up to four people at one computer, each with a controller, a car and a
# piece of the window. Whoever presses A comes in, picks a car on the grid and gets ready;
# then laps, and the result. Money, garage and career stay out of it. The rules are
# DcCircuitRace (Rust); this puts cars, screens and people together.
extends Node3D

enum Phase { JOIN, RACE, RESULT }

const Vao := preload("res://shared/ui/vao.gd")
const Seats := preload("res://party/seats.gd")
const Texts := preload("res://party/party_texts.gd")
const SplitScreens := preload("res://party/split_screens.gd")
const PartyHud := preload("res://party/party_hud.gd")
const JoinCard := preload("res://party/join_card.gd")
const TrackMap := preload("res://party/track_map.gd")
const PartyMenu := preload("res://party/party_menu.gd")
const Graphics := preload("res://shared/graphics/graphics.gd")
const GameWindow := preload("res://shared/settings/game_window.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")
const Buses := preload("res://shared/sound/buses.gd")
const Trip := preload("res://shared/trip.gd")
const CarMirror := preload("res://cars/finish/car_mirror.gd")
const ChaseCamera := preload("res://camera/chase_camera.gd")
const CIRCUIT := preload("res://tracks/circuit.tscn")
const CAR := preload("res://cars/test_hatch.tscn")
const FEEDBACK := preload("res://feedback/car_feedback.tscn")
## What the test circuit has for one player and for the tests, and a race does without.
const NOT_HERE: Array[NodePath] = [
	^"Car",
	^"PlayerCar",
	^"ChaseCamera",
	^"Hud",
	^"Feedback",
	^"TrackDay",
	^"Surfaces/SpeedBump1",
	^"Surfaces/SpeedBump2",
]
## The wheels feel for the ground on the first layer; cars are on the second.
const CARS_LAYER := 2
const GROUND_LAYER := 1
## The grid: how far the first car stands from the line, between one and the next, and to
## the side, m.
const GRID := Vector3(5.0, 4.5, 2.4)
const LAP_CHOICES: Array[int] = [3, 5, 10, 1]
## Around the car while it is being picked: distance and height, m, and the swing, rad.
const LOOK := Vector2(5.6, 1.35)
const SWING := Vector2(0.62, 0.35)
const SWING_S := 14.0
## Who is home rolls on at this speed, km/h.
const COOL_KMH := 60.0
const BUS := "Party%d"

var phase := Phase.JOIN
## Everybody in the race, people first, in the order they came in: `{seat, garage, model,
## paint, ready, car, feedback}`.
var racers: Array[Dictionary] = []
var laps := LAP_CHOICES[0]
var race: RefCounted

var _seats := Seats.new()
var _stage: Node3D
var _track: Node3D
var _line_m := 0.0
var _length := 0.0
var _models: Array = []
var _paints: Array = []
var _splits := SplitScreens.new()
var _huds: Array[PartyHud] = []
var _cards: Array[JoinCard] = []
var _cameras: Array[Camera3D] = []
var _over := CanvasLayer.new()
var _map := TrackMap.new()
var _board: Control
var _menu := PartyMenu.new()
var _graphics := Graphics.new()
var _time := 0.0


func _ready() -> void:
	GameWindow.of(get_tree())
	Buses.open()
	# Pauses and results are walked through with the street stopped.
	process_mode = Node.PROCESS_MODE_ALWAYS
	_stage = CIRCUIT.instantiate() as Node3D
	for path in NOT_HERE:
		var node := _stage.get_node(path)
		node.get_parent().remove_child(node)
		node.free()
	_stage.process_mode = Node.PROCESS_MODE_PAUSABLE
	add_child(_stage)
	_track = _stage.get_node("Track")
	_length = _track.call("length")
	_line_m = _track.call("offset_of", (_track.get_node("StartLine") as Node3D).global_position)
	var shop := ClassDB.instantiate(&"DcGarage") as RefCounted
	_models = shop.call("cars")
	_paints = shop.call("paints")
	_open_screens()
	_graphics.environment_path = NodePath()
	_graphics.sun_path = NodePath("../Sun")
	_graphics.views.assign(_splits.screens)
	_graphics.connect("applied", _on_graphics)
	_stage.add_child(_graphics)
	Input.joy_connection_changed.connect(_on_pad)
	Soundtrack.of(get_tree()).call("open")
	_go_to_join()


func _exit_tree() -> void:
	Input.joy_connection_changed.disconnect(_on_pad)
	for i in Seats.MOST:
		var index := AudioServer.get_bus_index(BUS % i)
		if index >= 0:
			AudioServer.remove_bus(index)


func _open_screens() -> void:
	_splits.process_mode = Node.PROCESS_MODE_PAUSABLE
	add_child(_splits)
	for i in Seats.MOST:
		var screen := _splits.screens[i]
		var hud := PartyHud.new()
		var card := JoinCard.new()
		for sheet: CanvasLayer in [hud, card]:
			sheet.set("tint", Seats.TINTS[i])
			sheet.set("number", i + 1)
			screen.add_child(sheet)
		card.mirrored = i % 2 == 1
		_huds.append(hud)
		_cards.append(card)
		_cameras.append(null)
	add_child(_over)
	for hud in _huds:
		hud.map.trace(_track)
	_map.trace(_track)
	_over.add_child(_map)
	_board = Vao.layer(_over, _paint_board)
	_over.add_child(_menu)
	get_viewport().size_changed.connect(_settle)


func _on_graphics(look: Dictionary) -> void:
	var air := (_stage.get_node("WorldEnvironment") as WorldEnvironment).environment
	air.ssao_enabled = look["ssao"]


# --- People


func _input(event: InputEvent) -> void:
	var seat := Seats.of_event(event)
	var intent := _seats.intent(event)
	if seat.is_empty() or intent.is_empty():
		return
	var who := _who(seat)
	if _menu.visible:
		if who >= 0:
			_menu.take(intent)
	elif phase == Phase.JOIN:
		_pick(who, seat, intent)
	elif phase == Phase.RACE and who >= 0:
		if intent == "start" or (intent == "back" and seat == Seats.KEYS):
			_pause(Texts.PAUSED)
			get_viewport().set_input_as_handled()
		return
	get_viewport().set_input_as_handled()


func _who(seat: String) -> int:
	for i in racers.size():
		if racers[i]["seat"] == seat:
			return i
	return -1


func _pick(who: int, seat: String, intent: String) -> void:
	if who < 0:
		if intent in ["ok", "start"]:
			join(seat)
		elif intent == "back" and racers.is_empty():
			Trip.to_title(get_tree())
		return
	var racer := racers[who]
	if racer["ready"]:
		match intent:
			"back":
				racer["ready"] = false
			"left", "right":
				if who == 0:
					var step := 1 if intent == "right" else -1
					var at := LAP_CHOICES.find(laps) + step
					laps = LAP_CHOICES[posmod(at, LAP_CHOICES.size())]
			"ok", "start":
				if who == 0 and is_everybody_ready():
					start()
					return
	else:
		match intent:
			"left":
				_try_model(who, -1)
			"right":
				_try_model(who, 1)
			"up":
				_try_paint(who, 1)
			"down":
				_try_paint(who, -1)
			"ok", "start":
				racer["ready"] = true
			"back":
				leave(who)
				return
	_show_cards()


## Somebody sat down with a controller, or at the keyboard. False when it is full.
func join(seat: String) -> bool:
	if phase != Phase.JOIN or racers.size() >= Seats.MOST or _who(seat) >= 0:
		return false
	var i := racers.size()
	# Everybody starts with a car of their own.
	var model := i % _models.size()
	racers.append({"seat": seat, "model": model, "paint": -1, "ready": false})
	_bring_car(i)
	_show_cards()
	return true


func leave(who: int) -> void:
	var gone: Dictionary = racers.pop_at(who)
	_drop_car(gone)
	# The others move up one place, screen, colour and all.
	for i in racers.size():
		_put_on_grid(i)
		_listen(i)
	_show_cards()


func is_everybody_ready() -> bool:
	return not racers.is_empty() and racers.all(func(r: Dictionary) -> bool: return r["ready"])


func _try_model(who: int, step: int) -> void:
	var racer := racers[who]
	racer["model"] = posmod(int(racer["model"]) + step, _models.size())
	racer["paint"] = -1
	_dress(who)


func _try_paint(who: int, step: int) -> void:
	var racer := racers[who]
	racer["paint"] = posmod(int(racer["paint"]) + step, _paints.size())
	_dress(who)


# --- Cars


func _bring_car(who: int) -> void:
	var racer := racers[who]
	var car := CAR.instantiate() as RigidBody3D
	car.name = "PartyCar"
	car.set("player_controlled", false)
	# It is decided at the wheel, not by who got hit.
	car.set("mechanical_damage", false)
	car.collision_layer = CARS_LAYER
	car.collision_mask = GROUND_LAYER | CARS_LAYER
	# Its view hides the body for everybody, and it costs a second of loading.
	var cabin := car.get_node("Cabin")
	car.remove_child(cabin)
	cabin.free()
	car.get_node("Body").set("car_id", _models[racer["model"]]["id"])
	racer["car"] = car
	_stage.add_child(car, true)
	car.call("sit", racer["seat"])
	_dress(who)
	_put_on_grid(who)
	_listen(who)
	_polish()


func _drop_car(racer: Dictionary) -> void:
	for key: String in ["feedback", "car"]:
		var node: Node = racer[key]
		node.get_parent().remove_child(node)
		node.queue_free()
	_polish()


func _polish() -> void:
	_graphics.cars.assign(racers.map(func(r: Dictionary) -> Node3D: return r["car"]))
	_graphics.call("apply")


# As it leaves the factory, in the colour they want.
func _dress(who: int) -> void:
	var racer := racers[who]
	var garage := ClassDB.instantiate(&"DcGarage") as RefCounted
	garage.call("drive", _models[racer["model"]]["id"])
	if int(racer["paint"]) >= 0:
		garage.call("set_paint", _paints[racer["paint"]]["id"])
	racer["garage"] = garage
	var car: Node = racer["car"]
	car.call("wear", garage)
	car.get_node("Body").call("dress", garage.call("look"))
	car.call("hold", true)


## Where a car stands before the start.
func grid_spot(place: int) -> Transform3D:
	var at := _line_m - GRID.x - GRID.y * place
	return _spot(at, GRID.z * (-1.0 if place % 2 == 0 else 1.0))


# On the track, `aside` metres to the right of the centre line.
func _spot(at: float, aside: float) -> Transform3D:
	var here: Vector3 = _track.call("point_at", at)
	var way := ((_track.call("point_at", at + 2.0) as Vector3) - here).normalized()
	var right := way.cross(Vector3.UP).normalized()
	return Transform3D(Basis.looking_at(way, Vector3.UP), here + right * aside + Vector3.UP * 0.2)


func _put_on_grid(who: int) -> void:
	_put(racers[who]["car"], grid_spot(who))


func _put(car: RigidBody3D, at: Transform3D) -> void:
	car.global_transform = at
	car.linear_velocity = Vector3.ZERO
	car.angular_velocity = Vector3.ZERO
	car.reset_physics_interpolation()


# Rumble, smoke, marks and sound of a car, for who drives it. One set of loudspeakers for
# everybody: each engine leans to the side of its screen.
func _listen(who: int) -> void:
	var racer := racers[who]
	if racer.has("feedback"):
		var old: Node = racer["feedback"]
		_stage.remove_child(old)
		old.queue_free()
	var feedback := FEEDBACK.instantiate() as Node3D
	feedback.set("car_path", NodePath("../" + str((racer["car"] as Node).name)))
	feedback.get_node("Rumble").set("seat", racer["seat"])
	feedback.get_node("Sound").set("bus", StringName(BUS % who))
	feedback.get_node("Sound").set("seed", 3 + who)
	if AudioServer.get_bus_index(BUS % who) < 0:
		AudioServer.add_bus()
		var index := AudioServer.bus_count - 1
		AudioServer.set_bus_name(index, BUS % who)
		AudioServer.set_bus_send(index, Buses.WORLD)
		AudioServer.add_bus_effect(index, AudioEffectPanner.new())
	racer["feedback"] = feedback
	_stage.add_child(feedback, true)
	_mix()


func _mix() -> void:
	var share := 1.0 / sqrt(maxf(racers.size(), 1.0))
	for i in racers.size():
		var index := AudioServer.get_bus_index(BUS % i)
		if index < 0:
			continue
		AudioServer.set_bus_volume_linear(index, share)
		var side := 0.0
		if racers.size() > 1:
			side = 0.55 if i % 2 == 1 else -0.55
		(AudioServer.get_bus_effect(index, 0) as AudioEffectPanner).pan = side


# --- From one thing to the next


func _go_to_join() -> void:
	get_tree().paused = false
	phase = Phase.JOIN
	race = null
	_menu.close()
	_splits.arrange(Seats.MOST)
	for i in Seats.MOST:
		_huds[i].present({}, 0)
		_huds[i].hush()
		_look_with(i, null)
	for i in racers.size():
		racers[i]["ready"] = false
		var car: Node = racers[i]["car"]
		car.set("player_controlled", false)
		car.call("stop_autopilot")
		_dress(i)
		_put_on_grid(i)
	Soundtrack.of(get_tree()).call("arrive", "street")
	_show_cards()
	_settle()


## Lines everybody up and starts counting.
func start() -> void:
	get_tree().paused = false
	phase = Phase.RACE
	_menu.close()
	var count := racers.size()
	_splits.arrange(count)
	race = ClassDB.instantiate(&"DcCircuitRace") as RefCounted
	race.call("open", _length, laps, count)
	for i in count:
		var car: RigidBody3D = racers[i]["car"]
		car.call("stop_autopilot")
		_dress(i)
		_put_on_grid(i)
		car.set("player_controlled", true)
		_mark(car, CarMirror.FIRST_SEAT_LAYER << i)
		var camera := ChaseCamera.new()
		camera.own_screen = true
		camera.seat = racers[i]["seat"]
		camera.target_path = car.get_path()
		camera.far = 4000.0
		# A wide piece of the window shows enough to the sides.
		if count == 2:
			camera.base_fov = 50.0
		for j in count:
			if j != i:
				camera.others[racers[j]["car"]] = CarMirror.FIRST_SEAT_LAYER << j
		_look_with(i, camera)
		_huds[i].watch(car, _on_map(), i)
		_huds[i].hush()
	_show_cards()
	_settle()


# Alone on a layer, so that a screen can leave it out.
func _mark(car: Node, layer: int) -> void:
	for shape: GeometryInstance3D in car.find_children("*", "GeometryInstance3D", true, false):
		if shape.layers & (1 | CarMirror.CAR_LAYER | CarMirror.SEAT_LAYERS) != 0:
			shape.layers = layer


# The camera of a screen, in the place of the one before.
func _look_with(who: int, camera: Camera3D) -> void:
	if _cameras[who] != null:
		_cameras[who].queue_free()
	_cameras[who] = camera
	if camera != null:
		_splits.screens[who].add_child(camera)


func _pause(why: String) -> void:
	if get_tree().paused:
		return
	get_tree().paused = true
	(
		_menu
		. open(
			why,
			[
				[Texts.GO_ON, _go_on],
				[Texts.RESTART, start],
				[Texts.SWAP, _go_to_join],
				[Texts.LEAVE, Trip.to_title.bind(get_tree())],
			]
		)
	)


func _go_on() -> void:
	_menu.close()
	get_tree().paused = false


func _on_pad(device: int, connected: bool) -> void:
	var who := _who(Seats.PAD + str(device))
	if not connected and who >= 0 and phase == Phase.RACE:
		_pause(Texts.NO_PAD % (who + 1))


func _finish() -> void:
	phase = Phase.RESULT
	for hud in _huds:
		hud.hush()
	var rows := []
	var place := 1
	for who: int in race.call("order"):
		var standing: Dictionary = race.call("standing", who)
		var home: float = standing["home_s"]
		var time := PartyHud.clock(home) if home >= 0.0 else Texts.NOT_HOME
		var name_now: String = _models[racers[who]["model"]]["name"]
		var row := "%dº  J%d  %s" % [place, who + 1, name_now.to_upper()]
		rows.append([Vao.shorten(row, 32, 400.0), time, Seats.TINTS[who]])
		place += 1
	(
		_menu
		. open(
			Texts.RESULT,
			[
				[Texts.AGAIN, start],
				[Texts.SWAP, _go_to_join],
				[Texts.LEAVE, Trip.to_title.bind(get_tree())],
			],
			rows
		)
	)


# --- The race


func _physics_process(delta: float) -> void:
	if phase == Phase.JOIN or get_tree().paused:
		return
	var along := PackedFloat32Array()
	var aside := PackedFloat32Array()
	for i in racers.size():
		var car: RigidBody3D = racers[i]["car"]
		if phase == Phase.RACE:
			_take_back(i)
		var at: float = _track.call("offset_of", car.global_position)
		var gap: Vector3 = car.global_position - (_track.call("point_at", at) as Vector3)
		along.append(fposmod(at - _line_m, _length))
		aside.append(Vector2(gap.x, gap.z).length())
	for news: Dictionary in race.call("step", along, aside, delta):
		_tell(news)


# Whoever asks for it goes back to the last piece of track that counted.
func _take_back(who: int) -> void:
	var action := "dc_reset@" + str(racers[who]["seat"])
	if not Input.is_action_just_pressed(action) or float(race.call("clock")) < 0.0:
		return
	var at := _line_m + float(race.call("last_gate", who))
	var car: RigidBody3D = racers[who]["car"]
	_put(car, _spot(at, GRID.z * (-1.0 if who % 2 == 0 else 1.0)))
	car.call("reset_car")


func _tell(news: Dictionary) -> void:
	match news["event"]:
		"count":
			for i in racers.size():
				_huds[i].say(str(news["left"]))
		"go":
			Soundtrack.of(get_tree()).call("want", "race", "race", 0.0)
			for i in racers.size():
				(racers[i]["car"] as Node).call("hold", false)
				_huds[i].say(Texts.GO, "", Seats.TINTS[i])
		"lap":
			_tell_lap(news)
		"home":
			_bring_home(news["who"])
		"over":
			_finish()


func _tell_lap(news: Dictionary) -> void:
	var who: int = news["who"]
	var standing: Dictionary = race.call("standing", who)
	if float(standing["home_s"]) >= 0.0:
		return
	var last: bool = standing["lap"] == standing["laps"]
	var head := Texts.LAST_LAP if last else Texts.LAP % [standing["lap"], standing["laps"]]
	var time := PartyHud.clock(news["time_s"])
	var note := "%s  %s" % [Texts.BEST, time] if news["best"] else time
	_huds[who].say(head, note)


func _bring_home(who: int) -> void:
	var car: Node = racers[who]["car"]
	car.set("player_controlled", false)
	car.call("follow_route", _track.call("route_points"), true)
	car.call("limit_route_speed", 0.0, _length, COOL_KMH)
	var place: int = race.call("standing", who)["place"]
	var head := Texts.WON if place == 1 else Texts.HOME % place
	var time := PartyHud.clock(race.call("standing", who)["home_s"])
	_huds[who].say(head, time, Seats.TINTS[who], true)


# --- What is shown


func _process(delta: float) -> void:
	_time += delta
	if phase == Phase.JOIN:
		for i in racers.size():
			_look_around(i)
		return
	for i in racers.size():
		var standing: Dictionary = race.call("standing", i)
		_huds[i].present(standing, racers.size())
		var quiet := _huds[i].saying()
		if standing["lost"] and quiet.is_empty():
			_huds[i].say(Texts.LOST, Texts.LOST_HOW, Vao.DANGER)
		elif not standing["lost"] and quiet == Texts.LOST:
			_huds[i].hush()
	if _board.visible:
		_board.queue_redraw()


# Swings slowly in front of the car while its owner picks it.
func _look_around(who: int) -> void:
	if _cameras[who] == null:
		var fresh := Camera3D.new()
		fresh.fov = 42.0
		fresh.far = 4000.0
		fresh.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
		_look_with(who, fresh)
		fresh.make_current()
	var car: Node3D = racers[who]["car"]
	var at := car.global_transform
	var side := -1.0 if who % 2 == 0 else 1.0
	var yaw := side * (SWING.x + SWING.y * sin(_time / SWING_S * TAU))
	var way := (-at.basis.z).rotated(Vector3.UP, yaw)
	var eye := at.origin + way * LOOK.x + Vector3.UP * LOOK.y
	_cameras[who].look_at_from_position(eye, at.origin + Vector3.UP * 0.35)


func _show_cards() -> void:
	for i in Seats.MOST:
		_cards[i].visible = phase == Phase.JOIN
		if i >= racers.size():
			_cards[i].present({})
			_look_with(i, null)
			continue
		var racer := racers[i]
		var model: Dictionary = _models[racer["model"]]
		var garage: RefCounted = racer["garage"]
		var numbers: Dictionary = garage.call("figures")
		var paint := int(racer["paint"])
		(
			_cards[i]
			. present(
				{
					"brand": str(model["brand"]).to_upper(),
					"name": str(model["name"]).to_upper(),
					"year": model["year"],
					"rating": numbers["rating"],
					"power": numbers["power_cv"],
					"sprint": ("%.1f" % numbers["sprint_s"]).replace(".", ","),
					"paint": "" if paint < 0 else str(_paints[paint]["name"]).to_upper(),
					"ready": racer["ready"],
				}
			)
		)
	_board.queue_redraw()


# Everybody, as the maps want them.
func _on_map() -> Array[Dictionary]:
	var all: Array[Dictionary] = []
	for i in racers.size():
		all.append({"at": racers[i]["car"], "tint": Seats.TINTS[i], "number": i + 1})
	return all


# The whole track from above goes in the quarter that three people leave.
func _settle() -> void:
	_map.visible = phase != Phase.JOIN and racers.size() == 3
	if _map.visible:
		_map.racers = _on_map()
		var quarter := _splits.cell(3)
		quarter.size.x *= 0.62
		quarter.position.x += quarter.size.x * 0.58
		_map.settle(quarter)
	Vao.fit(_board)
	_board.visible = phase == Phase.JOIN or _map.visible


func _paint_board(on: Control) -> void:
	var middle := HORIZONTAL_ALIGNMENT_CENTER
	if phase != Phase.JOIN:
		_paint_order(on)
		return
	var words := Texts.FIRST
	if is_everybody_ready():
		words = Texts.START % 1
	elif not racers.is_empty():
		words = Texts.WAITING
	var rounds := Texts.ONE_LAP if laps == 1 else Texts.LAPS % laps
	var wide := maxf(Vao.width(words, 34), 300.0) + 90.0
	var at := Vector2(960.0 - wide * 0.5, 478)
	Vao.plate(on, at, Vector2(wide, 112), Vao.NIGHT)
	Vao.outline(on, Rect2(at, Vector2(wide, 112)), Vao.MUTED)
	Vao.text(on, words, Vector2(960, 526), 34, Vao.INK, middle)
	Vao.text(on, "<  %s  >" % rounds, Vector2(960, 568), 27, Vao.SOFT, middle)


# The order, in the quarter that three people leave free.
func _paint_order(on: Control) -> void:
	if race == null:
		return
	var at := Vector2(1010, 640)
	for who: int in race.call("order"):
		on.draw_rect(Rect2(at + Vector2(0, -34), Vector2(6, 42)), Seats.TINTS[who])
		var place: int = race.call("standing", who)["place"]
		Vao.text(on, "%dº  J%d" % [place, who + 1], at + Vector2(24, 0), 40, Vao.INK)
		at.y += 70.0
