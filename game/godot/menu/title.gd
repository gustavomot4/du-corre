# Title screen: the player's car on a live street, with a strip of pictures under it.
# The street is the game itself, so starting only hands over the wheel and glides to
# the driving camera, with nothing to load. The street itself comes behind the loading
# film (scene_opening.gd), and the menu with it.
extends Node

const Vao := preload("res://shared/ui/vao.gd")
const StripMenu := preload("res://shared/ui/strip_menu.gd")
const SettingsPages := preload("res://menu/settings_pages.gd")
const CommandsPage := preload("res://menu/commands_page.gd")
const StagePhotos := preload("res://menu/stage_photos.gd")
const DialPhotos := preload("res://menu/dial_photos.gd")
const Trip := preload("res://shared/trip.gd")
const SceneOpening := preload("res://loading/scene_opening.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const GameWindow := preload("res://shared/settings/game_window.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Wallet := preload("res://shared/career/wallet.gd")
const TrackPicture := preload("res://menu/track_picture.gd")
const RacePicker := preload("res://menu/race_picker.gd")
const SplitPicture := preload("res://party/split_picture.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")

const LOGO := "res://../../art/brand/logo-noite.svg"
const LOGO_RECT := Rect2(90, 58, 430, 100)
const MODES := {"career": "CARREIRA", "free": "LIVRE"}
const CHOOSE_CAR := "ESCOLHE O CARRO"
## The camera swings between two angles, slowly, never settling.
const YAW_DEG := Vector2(207.0, 238.0)
const SWING_S := 46.0
const DISTANCE := 5.4
const HEIGHT := 0.85
const AIM := Vector3(0, 0.74, 0)
## Share of the height the strip covers; the car is centred in the rest.
const COVERED := 0.26
const FOV := 40.0
const GLIDE_S := 1.5
## The street of the other mode comes only for who stops on its card, s.
const STAY_S := 0.3
## Point of the car, yaw, pitch, distance and field of view of each picture.
const SHOTS := {
	"career": [Vector3(0, 0.9, 0), 24.0, 8.0, 6.4, 46.0],
	"free": [Vector3(0, 1.1, 0), 158.0, 5.0, 8.5, 52.0],
	"garage": [Vector3(-0.55, 0.52, -1.2), 226.0, 7.0, 2.7, 40.0],
	"leave": [Vector3(0, 0.8, 0), 4.0, 6.0, 9.0, 40.0],
}

var _stage: Node3D
var _car: RigidBody3D
var _chase: Camera3D
var _hud: CanvasLayer
var _menu := StripMenu.new()
var _photos := StagePhotos.new()
var _dials := DialPhotos.new()
var _page := "main"
var _races := RacePicker.new()
var _pad := -1
var _restored := "-"
var _logo: Texture2D
var _spots: PackedStringArray
var _spot := 0
var _time := 0.0
var _glide := -1.0
## Mode whose card is in turn, and for how long.
var _wanted_mode := ""
var _stay := 0.0
var _seen := false

@onready var _camera: Camera3D = $Camera
@onready var _screen: CanvasLayer = $Screen


func _ready() -> void:
	GameWindow.of(get_tree())
	Trip.playing = ""
	Trip.car_spot = null
	PlayerCareer.follow_settings()
	var opening := SceneOpening.new(Trip.CITY if _has_map() else Trip.CIRCUIT)
	opening.title = "DU CORRE"
	opening.built.connect(_open)
	add_child(opening)


# The street is there: everything else needs it.
func _open(stage: Node3D) -> void:
	_open_stage(stage)
	_logo = _load_logo()
	add_child(_photos)
	add_child(_dials)
	_menu.painter = _paint
	_menu.turned.connect(_show)
	_screen.add_child(_menu)
	_take_photos()
	var tree := get_tree()
	var previous: Dictionary = tree.get_meta(&"quick_return", {})
	if not previous.is_empty():
		tree.remove_meta(&"quick_return")
		_restored = previous["track"]
	_show(previous.get("page", "main"))


## Gives the car to the player.
func play() -> void:
	if _glide >= 0.0:
		return
	_settle_mode()
	var spot := _spots[_spot] if not _spots.is_empty() else ""
	Trip.playing = _stage.scene_file_path
	_set_driving(true)
	if not spot.is_empty() and spot != str(_stage.get("start_name")):
		_stage.call("start_at", spot)
		_finish()
		return
	_menu.strip.clear()
	_dials.run(false)
	_glide = 0.0


## True while the menu is up.
func is_open() -> bool:
	return _glide < 0.0 and _stage != null and _screen.visible


## Main, leave, a race tab or a page of the settings.
func page() -> String:
	return _page


func _process(delta: float) -> void:
	if _car == null or not _camera.current:
		return
	_time += delta
	_wait_for_mode(delta)
	# Behind the curtain some of the street is still missing from the pictures.
	if not _seen and not (_stage.has_method("is_covered") and _stage.call("is_covered")):
		_seen = true
		_take_photos()
	var shot := _shot()
	if _glide < 0.0:
		_camera.global_transform = shot
		return
	_glide = minf(_glide + delta / GLIDE_S, 1.0)
	var k := smoothstep(0.0, 1.0, _glide)
	_menu.modulate.a = clampf(1.0 - _glide * 2.6, 0.0, 1.0)
	_camera.fov = lerpf(FOV, _chase.fov, k)
	_camera.v_offset = lerpf(_camera.v_offset, 0.0, k)
	_camera.global_transform = _around(shot, _chase.global_transform, k)
	if _glide >= 1.0:
		_finish()


func _input(event: InputEvent) -> void:
	if not is_open():
		return
	if event.is_pressed():
		Soundtrack.of(get_tree()).call("greet")
	if event.is_action_pressed("ui_accept") or event is InputEventMouseButton:
		_pad = event.device if event is InputEventJoypadButton else -1
	if event.is_action_pressed("ui_cancel"):
		_show("leave" if _page == "main" else "main")
	elif not _menu.turn_page(event):
		return
	get_viewport().set_input_as_handled()


func _open_stage(stage: Node3D) -> void:
	_stage = stage
	if "curtain_title" in _stage:
		_stage.set("curtain_title", "DU CORRE")
	_car = _stage.get_node("Car") as RigidBody3D
	_chase = _stage.get_node("ChaseCamera") as Camera3D
	_hud = _stage.get_node("Hud") as CanvasLayer
	add_child(_stage)
	move_child(_stage, 0)
	_set_driving(false)
	_camera.fov = FOV
	_camera.make_current()
	if _stage.has_method("start_names"):
		_spots = _stage.call("start_names")
		_spot = maxi(_spots.find(str(_stage.get("start_name"))), 0)


func _set_driving(on: bool) -> void:
	var music := Soundtrack.of(get_tree())
	if on:
		music.call("arrive", "street")
	else:
		music.call("open")
	_car.set("player_controlled", on)
	if not on:
		_car.call("set_controls", 0.0, 0.0, 0.0, 1.0)
	_chase.process_mode = Node.PROCESS_MODE_INHERIT if on else Node.PROCESS_MODE_DISABLED
	_hud.visible = on
	var career := _stage.get_node_or_null("Career")
	if career != null:
		career.set("driving", on)
	for part: String in ["Patrol", "CityMap", "StreetRace"]:
		var node := _stage.get_node_or_null(part)
		if node != null:
			node.set("driving", on)
	_hud.process_mode = Node.PROCESS_MODE_ALWAYS if on else Node.PROCESS_MODE_DISABLED
	var pause := _hud.get_node("PauseMenu")
	pause.process_mode = Node.PROCESS_MODE_ALWAYS if on else Node.PROCESS_MODE_DISABLED


func _finish() -> void:
	_chase.make_current()
	_screen.visible = false
	_menu.strip.clear()
	_dials.run(false)
	# The pictures hold memory that the street can use.
	_photos.queue_free()
	set_process(false)


func _go(scene: String) -> void:
	get_tree().change_scene_to_file.call_deferred(scene)


func _race(track: String) -> void:
	var tree := get_tree()
	tree.set_meta(&"quick_track", track)
	tree.set_meta(&"quick_solo", _page == "quick")
	tree.set_meta(&"quick_pad", _pad)
	tree.set_meta(&"quick_return", {"page": _page, "track": track})
	if track.is_empty():
		_go(Trip.PARTY)
	else:
		SceneOpening.go(tree, Trip.PARTY)


func _open_garage() -> void:
	_settle_mode()
	Trip.to_garage(get_tree(), null)


# --- Pages


func _show(key: String) -> void:
	var came_from := _page
	_page = key
	var strip := _menu.strip
	strip.clear()
	strip.centered = false
	_dials.run(false)
	var back := ["ESC", "B", "VOLTAR", _show.bind("main")]
	var pick := ["ENTER", "A", "ESCOLHER", Callable()]
	var tabs := {} if key in ["main", "leave"] else SettingsPages.TABS
	_menu.tabs.show_tabs(RacePicker.TABS if key in RacePicker.TABS else tabs, key)
	_menu.shade = 1.0
	match key:
		"main":
			_fill_main(came_from)
			_menu.hints.show_hints([pick, ["ESC", "B", "SAIR", _show.bind("leave")]])
		"quick", "split":
			_races.fill(_menu, _race, _restored)
			_restored = "-"
			_menu.hints.show_hints([["ENTER", "A", "ESCOLHER CARRO", Callable()], back])
		"leave":
			strip.add_action("FICAR", _show.bind("main")).picture = _photo("career")
			var out := func() -> void: get_tree().quit()
			strip.add_action("SAIR DO JOGO", out).picture = _photo("leave")
			strip.focus_first()
			_menu.hints.show_hints([pick, back])
		_:
			SettingsPages.fill(strip, key, _dials, _photo("free"), _photo("garage"))
			strip.focus_first()
			var change := ["SETAS", "DIREC.", "MUDAR", Callable()]
			var is_table := key == SettingsPages.COMMANDS
			_menu.hints.show_hints([back] if is_table else [change, back])
	strip.settle()
	_menu.queue_redraw()


func _fill_main(came_from: String) -> void:
	var strip := _menu.strip
	if _stage.has_node("Career"):
		for mode: String in MODES:
			var card := strip.add_entry(MODES[mode], _spot_name, play)
			card.picture = _photo(mode)
			if _spots.size() > 1:
				card.turn = _step_spot
			card.focus_entered.connect(_want_mode.bind(mode))
	else:
		strip.add_action("DIRIGIR", play).picture = _photo("career")
	var garage := strip.add_entry("GARAGEM", _garage_note, _open_garage)
	garage.picture = _photo("garage")
	if _stage.scene_file_path != Trip.CIRCUIT:
		strip.add_action("PISTA", _go.bind(Trip.CIRCUIT)).picture = TrackPicture.paint
	strip.add_action(RacePicker.TABS.quick, _show.bind("quick")).picture = RacePicker.chevrons
	strip.add_action(RacePicker.TABS.split, _show.bind("split")).picture = SplitPicture.paint
	var first_page: String = SettingsPages.TABS.keys()[0]
	var settings := strip.add_action("AJUSTES", _show.bind(first_page))
	settings.picture = _dials.gauge()
	settings.glows = true
	_dials.run(true)
	if came_from in SettingsPages.TABS:
		strip.focus_title("AJUSTES")
	elif came_from in RacePicker.TABS:
		strip.focus_title(RacePicker.TABS[came_from])
	elif _stage.has_node("Career"):
		strip.focus_title(MODES[_mode()])
	else:
		strip.focus_first()


func _spot_name() -> String:
	return _spots[_spot].to_upper() if not _spots.is_empty() else ""


func _step_spot(direction: int) -> void:
	_spot = posmod(_spot + direction, _spots.size())
	_menu.strip.refresh()


# Before the first job of a career the car is still to be picked.
func _garage_note() -> String:
	var garage: RefCounted = PlayerGarage.shared().get("garage")
	for car: Dictionary in garage.call("cars"):
		if PlayerCareer.stand_with(garage, car["id"])["swap"]:
			return CHOOSE_CAR
	return ""


# --- Modes


func _mode() -> String:
	return GameSettings.shared().call("value", GameSettings.MODE)


func _want_mode(mode: String) -> void:
	_wanted_mode = mode
	_stay = 0.0


func _wait_for_mode(delta: float) -> void:
	if _wanted_mode.is_empty():
		return
	_stay += delta
	if _stay >= STAY_S:
		_settle_mode()


# Each mode has a car of its own, and the career its own time of day.
func _settle_mode() -> void:
	var mode := _wanted_mode
	_wanted_mode = ""
	if mode.is_empty() or mode == _mode():
		return
	GameSettings.shared().call("choose", GameSettings.MODE, mode)
	PlayerCareer.follow_settings()
	PlayerGarage.shared().call("dress", _car)
	_stage.get_node("Career").call("enter")
	_take_photos()
	_menu.strip.refresh()
	_menu.queue_redraw()


# --- Pictures


func _photo(key: String) -> Texture2D:
	var shot: Array = SHOTS[key]
	var at := StagePhotos.around(_car, shot[0], shot[1], shot[2], shot[3])
	return _photos.shoot(key, at, shot[4])


func _take_photos() -> void:
	for key: String in SHOTS:
		_photo(key)


func _has_map() -> bool:
	if not ClassDB.class_exists("DcWorld"):
		return false
	var world := ClassDB.instantiate("DcWorld") as Node
	var folder := ProjectSettings.globalize_path(str(world.get("folder")))
	world.free()
	return FileAccess.file_exists(folder.path_join("world.toml"))


# Camera around the car, with the car above the strip.
func _shot() -> Transform3D:
	var at := _car.get_global_transform_interpolated()
	var heading := atan2(at.basis.z.x, at.basis.z.z)
	var swing := 0.5 - 0.5 * cos(_time / SWING_S * TAU)
	var yaw := heading + deg_to_rad(lerpf(YAW_DEG.x, YAW_DEG.y, swing))
	var target := at.origin + AIM
	var eye := at.origin + Vector3(sin(yaw) * DISTANCE, HEIGHT, cos(yaw) * DISTANCE)
	# The frame slides down without turning, so that the houses stay upright.
	if _glide < 0.0:
		_camera.v_offset = -tan(deg_to_rad(FOV) * 0.5) * DISTANCE * COVERED
	return Transform3D(Basis.looking_at(target - eye, Vector3.UP), eye)


# From one camera to the other around the car, never through it.
func _around(from: Transform3D, to: Transform3D, k: float) -> Transform3D:
	var middle := _car.get_global_transform_interpolated().origin
	var a := from.origin - middle
	var b := to.origin - middle
	var yaw := lerp_angle(atan2(a.x, a.z), atan2(b.x, b.z), k)
	var reach := lerpf(Vector2(a.x, a.z).length(), Vector2(b.x, b.z).length(), k)
	var eye := middle + Vector3(sin(yaw) * reach, lerpf(a.y, b.y, k), cos(yaw) * reach)
	return Transform3D(from.basis.slerp(to.basis, k), eye)


func _load_logo() -> Texture2D:
	var file := FileAccess.get_file_as_string(ProjectSettings.globalize_path(LOGO))
	var image := Image.new()
	if file.is_empty() or image.load_svg_from_string(file, 3.0) != OK:
		return null
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)


# --- Paint


func _paint(on: Control) -> void:
	if _page in RacePicker.TABS:
		_races.paint(on, _page)
		return
	if _page == SettingsPages.COMMANDS:
		var over := on.position / on.scale
		on.draw_rect(Rect2(-over, Vao.FRAME + over * 2.0), Color(Vao.NIGHT, 0.86))
		CommandsPage.paint(on, [])
	if _page in ["main", "leave"]:
		Vao.glow(on, Rect2(-160, -120, 940, 460), Color(Vao.SHADE, 0.6))
		if _logo != null:
			on.draw_texture_rect(_logo, LOGO_RECT, false)
		else:
			Vao.text(on, "DU CORRE", Vector2(96, 142), 92, Vao.INK)
	Wallet.paint(on)
