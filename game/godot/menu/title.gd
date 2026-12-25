# Title screen: the player's car on a live street, with the menu beside it.
# The street is the game itself, so BORA only hands over the wheel and glides
# to the driving camera, with nothing to load.
extends Node

const Vao := preload("res://shared/ui/vao.gd")
const MenuList := preload("res://shared/ui/menu_list.gd")
const SettingsRows := preload("res://menu/settings_rows.gd")
const CommandsPage := preload("res://menu/commands_page.gd")
const Trip := preload("res://shared/trip.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const GameWindow := preload("res://shared/settings/game_window.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Pager := preload("res://career/pager.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")

const LOGO := "res://../../art/brand/logo-noite.svg"
const LOGO_RECT := Rect2(118, 118, 610, 142)
const LIST_AT := Vector2(96, 360)
const MODES := {"career": "CARREIRA", "free": "LIVRE"}
const TITLES := {"settings": "AJUSTES", "commands": "COMANDOS"}
## The camera swings between two angles, slowly, never settling.
const YAW_DEG := Vector2(207.0, 238.0)
const SWING_S := 46.0
const DISTANCE := 5.6
const HEIGHT := 0.95
const AIM := Vector3(0, 0.74, 0)
## Share of the width the menu covers; the car is centred in the rest.
const COVERED := 0.42
const FOV := 40.0
const GLIDE_S := 1.5

var _stage: Node3D
var _car: RigidBody3D
var _chase: Camera3D
var _hud: CanvasLayer
var _panel: Control
var _lists: Dictionary[String, MenuList] = {}
var _page := "main"
var _logo: Texture2D
var _spots: Array = []
var _spot := 0
var _time := 0.0
var _glide := -1.0

@onready var _camera: Camera3D = $Camera
@onready var _screen: CanvasLayer = $Screen


func _ready() -> void:
	GameWindow.of(get_tree())
	Trip.playing = ""
	Trip.car_spot = null
	PlayerCareer.follow_settings()
	_open_stage(Trip.CITY if _has_map() else Trip.CIRCUIT)
	_logo = _load_logo()
	_panel = Vao.layer(_screen, _paint_panel)
	for page: String in ["main", "settings", "commands"]:
		_lists[page] = MenuList.new()
		_lists[page].position = LIST_AT
		_panel.add_child(_lists[page])
	var main := _lists["main"]
	main.add_action("BORA", play)
	if _stage.has_node("Career"):
		var mode := func() -> String:
			return MODES[GameSettings.shared().call("value", GameSettings.MODE)]
		main.add_choice("MODO", mode, _step_mode)
	main.add_choice("CARRO", _car_name, _step_car)
	if _spots.size() > 1:
		main.add_choice(
			"SAIR DE", func() -> String: return _spots[_spot]["name"].to_upper(), _step_spot
		)
	main.add_action("GARAGEM", func() -> void: Trip.to_garage(get_tree(), null))
	if _stage.scene_file_path != Trip.CIRCUIT:
		main.add_action("PISTA DE TESTE", _open.bind(Trip.CIRCUIT))
	main.add_action("AJUSTES", _show.bind("settings"))
	main.add_action("COMANDOS", _show.bind("commands"))
	main.add_action("SAIR DO JOGO", func() -> void: get_tree().quit())
	SettingsRows.fill(_lists["settings"])
	for page: String in ["settings", "commands"]:
		_lists[page].add_action("VOLTAR", _show.bind("main"))
	get_viewport().size_changed.connect(_fit)
	_fit()
	_show("main")


## Gives the car to the player.
func play() -> void:
	if _glide >= 0.0:
		return
	var name_now: String = _spots[_spot]["name"] if not _spots.is_empty() else ""
	Trip.playing = _stage.scene_file_path
	_set_driving(true)
	if not name_now.is_empty() and name_now != _stage.get("start_name"):
		_stage.call("start_at", name_now)
		_finish()
		return
	for list: MenuList in _lists.values():
		list.visible = false
	_glide = 0.0


## True while the menu is up.
func is_open() -> bool:
	return _glide < 0.0 and _screen != null and _screen.visible


func _process(delta: float) -> void:
	if _car == null or not _camera.current:
		return
	_time += delta
	var shot := _shot()
	if _glide < 0.0:
		_camera.global_transform = shot
		return
	_glide = minf(_glide + delta / GLIDE_S, 1.0)
	var k := smoothstep(0.0, 1.0, _glide)
	_panel.modulate.a = clampf(1.0 - _glide * 2.6, 0.0, 1.0)
	_camera.fov = lerpf(FOV, _chase.fov, k)
	_camera.global_transform = _around(shot, _chase.global_transform, k)
	if _glide >= 1.0:
		_finish()


func _input(event: InputEvent) -> void:
	if is_open() and event.is_pressed():
		Soundtrack.of(get_tree()).call("greet")
	if is_open() and _page != "main" and event.is_action_pressed("ui_cancel"):
		_show("main")
		get_viewport().set_input_as_handled()


func _open_stage(scene: String) -> void:
	_stage = (load(scene) as PackedScene).instantiate() as Node3D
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
		for title: String in _stage.call("start_names"):
			_spots.append({"name": title})
			if title == _stage.get("start_name"):
				_spot = _spots.size() - 1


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
	for part: String in ["Patrol", "CityMap"]:
		var node := _stage.get_node_or_null(part)
		if node != null:
			node.set("driving", on)
	_hud.process_mode = Node.PROCESS_MODE_ALWAYS if on else Node.PROCESS_MODE_DISABLED
	var pause := _hud.get_node("PauseMenu")
	pause.process_mode = Node.PROCESS_MODE_ALWAYS if on else Node.PROCESS_MODE_DISABLED


func _finish() -> void:
	_chase.make_current()
	_screen.visible = false
	set_process(false)


func _open(scene: String) -> void:
	get_tree().change_scene_to_file.call_deferred(scene)


# Each mode has a car of its own, and the career its own time of day.
func _step_mode(direction: int) -> void:
	GameSettings.shared().call("step", GameSettings.MODE, direction)
	PlayerCareer.follow_settings()
	PlayerGarage.shared().call("dress", _car)
	_stage.get_node("Career").call("enter")
	_panel.queue_redraw()


func _car_name() -> String:
	var garage: RefCounted = PlayerGarage.shared().get("garage")
	for car: Dictionary in garage.call("cars"):
		if car["id"] == str(garage.call("driving")):
			return (car["name"] as String).to_upper()
	return ""


# Goes through the cars the player may take out now. Before the first job of a career
# that is any of the ones to start with.
func _step_car(direction: int) -> void:
	var garage: RefCounted = PlayerGarage.shared().get("garage")
	var driven := str(garage.call("driving"))
	var at_hand := PackedStringArray()
	for car: Dictionary in garage.call("cars"):
		var stand := PlayerCareer.stand_with(garage, car["id"])
		var free: bool = stand["swap"] or (stand["owned"] and int(stand["yard_cents"]) == 0)
		if car["id"] == driven or free:
			at_hand.append(car["id"])
	var next := at_hand[posmod(at_hand.find(driven) + direction, at_hand.size())]
	if next != driven and PlayerCareer.take_car(garage, next) == 0:
		PlayerGarage.shared().call("dress", _car)
		_panel.queue_redraw()


func _step_spot(direction: int) -> void:
	_spot = posmod(_spot + direction, _spots.size())


func _has_map() -> bool:
	if not ClassDB.class_exists("DcWorld"):
		return false
	var world := ClassDB.instantiate("DcWorld") as Node
	var folder := ProjectSettings.globalize_path(str(world.get("folder")))
	world.free()
	return FileAccess.file_exists(folder.path_join("world.toml"))


# Camera around the car, with the car to the right of the menu.
func _shot() -> Transform3D:
	var at := _car.get_global_transform_interpolated()
	var heading := atan2(at.basis.z.x, at.basis.z.z)
	var swing := 0.5 - 0.5 * cos(_time / SWING_S * TAU)
	var yaw := heading + deg_to_rad(lerpf(YAW_DEG.x, YAW_DEG.y, swing))
	var target := at.origin + AIM
	var eye := at.origin + Vector3(sin(yaw) * DISTANCE, HEIGHT, cos(yaw) * DISTANCE)
	var out := Transform3D(Basis.looking_at(target - eye, Vector3.UP), eye)
	var frame := get_viewport().get_visible_rect().size
	var wide := 2.0 * tan(deg_to_rad(FOV) * 0.5) * frame.x / maxf(frame.y, 1.0) * DISTANCE
	return out.translated(-out.basis.x * wide * COVERED * 0.5)


# From one camera to the other around the car, never through it.
func _around(from: Transform3D, to: Transform3D, k: float) -> Transform3D:
	var middle := _car.get_global_transform_interpolated().origin
	var a := from.origin - middle
	var b := to.origin - middle
	var yaw := lerp_angle(atan2(a.x, a.z), atan2(b.x, b.z), k)
	var reach := lerpf(Vector2(a.x, a.z).length(), Vector2(b.x, b.z).length(), k)
	var eye := middle + Vector3(sin(yaw) * reach, lerpf(a.y, b.y, k), cos(yaw) * reach)
	return Transform3D(from.basis.slerp(to.basis, k), eye)


func _show(page: String) -> void:
	var came_from := _page
	_page = page
	for key in _lists:
		_lists[key].visible = key == page
	_panel.queue_redraw()
	if page == "main" and came_from != "main":
		_lists[page].focus_title(TITLES[came_from])
	else:
		_lists[page].focus_first()


func _fit() -> void:
	var window := get_viewport().get_visible_rect().size
	var fit := minf(window.x / Vao.FRAME.x, window.y / Vao.FRAME.y)
	_panel.scale = Vector2(fit, fit)
	_panel.position.y = (window.y - Vao.FRAME.y * fit) * 0.5
	_panel.queue_redraw()


func _load_logo() -> Texture2D:
	var file := FileAccess.get_file_as_string(ProjectSettings.globalize_path(LOGO))
	var image := Image.new()
	if file.is_empty() or image.load_svg_from_string(file, 3.0) != OK:
		return null
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)


func _paint_panel(on: Control) -> void:
	var over := absf(on.position.y / maxf(on.scale.y, 0.01))
	var tall := Vao.FRAME.y
	var wide := 1240.0 if _page == "commands" else 990.0
	var shape := PackedVector2Array(
		[
			Vector2(0, -over),
			Vector2(wide + over * Vao.SLANT, -over),
			Vector2(wide - (tall + over) * Vao.SLANT, tall + over),
			Vector2(0, tall + over)
		]
	)
	Vao.fill(on, shape, Color(Vao.NIGHT, 0.90))
	if _logo != null:
		on.draw_texture_rect(_logo, LOGO_RECT, false)
	else:
		Vao.text(on, "DU CORRE", Vector2(124, 230), 120, Vao.INK)
	if _page != "main":
		Vao.text(on, TITLES[_page], Vector2(124, 330), 44, Vao.MUTED)
	if _page == "commands":
		CommandsPage.paint(on, [], 490.0)
	elif _page == "main":
		var hint := "ENTER / A: ESCOLHER     SETAS / DIRECIONAL: MUDAR"
		Vao.text(on, hint, Vector2(124, 1000), 21, Vao.MUTED)
		_paint_career(on)


# How the career stands, where the balance goes on every screen.
func _paint_career(on: Control) -> void:
	var career := PlayerCareer.active()
	if career == null:
		return
	var life: RefCounted = career.get("life")
	var status: Dictionary = life.call("status")
	Pager.paint_wallet(on, status, life.call("money", status["balance_cents"]))
