# Pause: the street stops behind a strip of pictures, with the ways out of here on the
# first page and the settings on the ones beside it.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const StripMenu := preload("res://shared/ui/strip_menu.gd")
const SettingsPages := preload("res://menu/settings_pages.gd")
const CommandsPage := preload("res://menu/commands_page.gd")
const StagePhotos := preload("res://menu/stage_photos.gd")
const DialPhotos := preload("res://menu/dial_photos.gd")
const Wallet := preload("res://shared/career/wallet.gd")
const Trip := preload("res://shared/trip.gd")
const MAIN := "main"
## What is on the windscreen and steps aside for the menu joins this group.
const GLASS := &"glass"
## Point of the car, yaw, pitch, distance and field of view of each picture.
const SHOTS := {
	"street": [Vector3(0, 0.9, 0), 0.0, 9.0, 6.2, 52.0],
	"above": [Vector3(0, 0.0, -34.0), 0.0, 46.0, 84.0, 44.0],
	"garage": [Vector3(-0.55, 0.52, -1.2), 226.0, 7.0, 2.7, 40.0],
	"title": [Vector3(0, 0.74, 0), 212.0, 6.0, 5.6, 40.0],
	"leave": [Vector3(0, 0.8, 0), 8.0, 6.0, 11.0, 34.0],
}

## Rows a track adds to the commands page, in the same three columns.
var extra_commands: Array = []
## The car being driven, to come back to the same spot from the garage.
var car: Node3D
## Opens the big map, where there is one.
var open_map := Callable()
## Says why the garage is closed now, or nothing when it is open.
var garage_shut := Callable()

var _page := MAIN
## What was in sight before the menu.
var _hidden: Array[CanvasLayer] = []

# The test track sheds its single-player HUD before entering the party.
@onready var _menu := StripMenu.new()
@onready var _photos := StagePhotos.new()
@onready var _dials := DialPhotos.new()


func _ready() -> void:
	add_child(_photos)
	add_child(_dials)
	_menu.painter = _paint
	_menu.turned.connect(_show)
	add_child(_menu)


func _input(event: InputEvent) -> void:
	var pause := InputMap.has_action("dc_pause") and event.is_action_pressed("dc_pause")
	if pause and not visible:
		open()
	elif visible and event.is_action_pressed("ui_cancel") and _page != MAIN:
		# Esc also pauses, but inside a page it means one step back.
		_show(MAIN)
	elif visible and (pause or event.is_action_pressed("ui_cancel")):
		close()
	elif not visible or not _menu.turn_page(event):
		return
	get_viewport().set_input_as_handled()


func open() -> void:
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	get_tree().paused = true
	visible = true
	var glass: Array = [get_parent()]
	glass.append_array(get_tree().get_nodes_in_group(GLASS))
	for sheet: Node in glass:
		if sheet is CanvasLayer and (sheet as CanvasLayer).visible:
			(sheet as CanvasLayer).visible = false
			_hidden.append(sheet)
	_show(MAIN)


func close() -> void:
	visible = false
	_menu.strip.clear()
	_dials.run(false)
	for sheet in _hidden:
		if is_instance_valid(sheet):
			sheet.visible = true
	_hidden.clear()
	get_tree().paused = false


## Page in sight: "main" or one of SettingsPages.TABS.
func page() -> String:
	return _page


func _show(key: String) -> void:
	_page = key
	var strip := _menu.strip
	strip.clear()
	strip.centered = false
	_dials.run(false)
	_menu.tabs.show_tabs({MAIN: "PAUSA"}.merged(SettingsPages.TABS), key)
	var pick := ["ENTER", "A", "ESCOLHER", Callable()]
	var change := ["SETAS", "DIREC.", "MUDAR", Callable()]
	var back := ["ESC", "B", "VOLTAR", _show.bind(MAIN) if key != MAIN else close]
	if key == MAIN:
		_fill_main()
		_menu.hints.show_hints([pick, back])
	else:
		SettingsPages.fill(strip, key, _dials, _photo("street"), _photo("garage"))
		_menu.hints.show_hints([back] if key == SettingsPages.COMMANDS else [change, back])
	strip.focus_first()
	strip.settle()
	_menu.queue_redraw()


func _fill_main() -> void:
	var strip := _menu.strip
	strip.add_action("VOLTAR PRO CORRE", close).picture = _photo("street")
	if open_map.is_valid():
		strip.add_action("MAPA", _go_to_map).picture = _photo("above")
	# Tools that borrow the HUD do not carry the other scenes along.
	var whole_game := Trip.can_open(Trip.GARAGE)
	if whole_game:
		strip.add_action("GARAGEM", _go_to_garage).picture = _photo("garage")
		var to_title := func() -> void: Trip.to_title(get_tree())
		strip.add_action("TELA INICIAL", to_title).picture = _photo("title")
	strip.add_action("SAIR DO JOGO", func() -> void: get_tree().quit()).picture = _photo("leave")


func _photo(key: String) -> Texture2D:
	if car == null:
		return null
	var shot: Array = SHOTS[key]
	var at := StagePhotos.around(car, shot[0], shot[1], shot[2], shot[3])
	return _photos.shoot(key, at, shot[4])


func _go_to_map() -> void:
	close()
	open_map.call()


func _go_to_garage() -> void:
	var why: String = garage_shut.call() if garage_shut.is_valid() else ""
	if why.is_empty():
		Trip.to_garage(get_tree(), car)
	else:
		close()
		get_parent().call("notify", why)


func _paint(on: Control) -> void:
	if _page == SettingsPages.COMMANDS:
		var over := on.position / on.scale
		on.draw_rect(Rect2(-over, Vao.FRAME + over * 2.0), Color(Vao.NIGHT, 0.86))
		CommandsPage.paint(on, extra_commands)
	Wallet.paint(on)
