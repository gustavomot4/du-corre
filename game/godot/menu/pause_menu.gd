# Pause screen, with the way to the garage and to the title. The game stops
# behind it, and on the settings page the HUD stays in sight, so every change
# shows at once on the real thing.
extends CanvasLayer

signal toggled(open: bool)

const Vao := preload("res://shared/ui/vao.gd")
const MenuList := preload("res://shared/ui/menu_list.gd")
const SettingsRows := preload("res://menu/settings_rows.gd")
const CommandsPage := preload("res://menu/commands_page.gd")
const Trip := preload("res://shared/trip.gd")
const TITLES := {"main": "PAUSA", "settings": "AJUSTES", "commands": "COMANDOS"}
const LIST_AT := Vector2(96, 196)

## Rows a track adds to the commands page, in the same three columns.
var extra_commands: Array = []
## The car being driven, to come back to the same spot from the garage.
var car: Node3D
## Opens the big map, where there is one.
var open_map := Callable():
	set(value):
		open_map = value
		if _map_row != null:
			_map_row.visible = value.is_valid()
## Says why the garage is closed now, or nothing when it is open.
var garage_shut := Callable()

var _panel: Control
var _map_row: Button
var _lists: Dictionary[String, MenuList] = {}
var _page := "main"


func _ready() -> void:
	_panel = Vao.layer(self, _paint_panel)
	for page: String in TITLES:
		_lists[page] = MenuList.new()
		_lists[page].position = LIST_AT
		_panel.add_child(_lists[page])
	var main := _lists["main"]
	main.add_action("VOLTAR PRO CORRE", close)
	_map_row = main.add_action("MAPA", _go_to_map)
	_map_row.visible = open_map.is_valid()
	# Tools that borrow the HUD do not carry the other scenes along.
	var whole_game := Trip.can_open(Trip.GARAGE)
	if whole_game:
		main.add_action("GARAGEM", _go_to_garage)
	main.add_action("AJUSTES", _show.bind("settings"))
	main.add_action("COMANDOS", _show.bind("commands"))
	if whole_game:
		main.add_action("TELA INICIAL", func() -> void: Trip.to_title(get_tree()))
	main.add_action("SAIR DO JOGO", func() -> void: get_tree().quit())
	SettingsRows.fill(_lists["settings"])
	for page: String in ["settings", "commands"]:
		_lists[page].add_action("VOLTAR", _show.bind("main"))
	get_viewport().size_changed.connect(_fit)
	_fit()
	_show("main")


func _input(event: InputEvent) -> void:
	var pause := InputMap.has_action("dc_pause") and event.is_action_pressed("dc_pause")
	if pause and not visible:
		open()
	elif visible and event.is_action_pressed("ui_cancel") and _page != "main":
		# Esc also pauses, but inside a page it means one step back.
		_show("main")
	elif visible and (pause or event.is_action_pressed("ui_cancel")):
		close()
	else:
		return
	get_viewport().set_input_as_handled()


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


func open() -> void:
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	get_tree().paused = true
	visible = true
	_lists["settings"].refresh()
	_show("main")
	toggled.emit(true)


func close() -> void:
	visible = false
	get_tree().paused = false
	toggled.emit(false)


## Page in sight: "main", "settings" or "commands".
func page() -> String:
	return _page


func _show(page: String) -> void:
	var came_from := _page
	_page = page
	for key in _lists:
		_lists[key].visible = key == page
	_panel.queue_redraw()
	if not visible:
		return
	if page == "main" and came_from != "main":
		_lists[page].focus_title(TITLES[came_from])
	else:
		_lists[page].focus_first()


func _fit() -> void:
	var window := get_viewport().get_visible_rect().size
	var fit := minf(window.x / Vao.FRAME.x, window.y / Vao.FRAME.y)
	_panel.scale = Vector2(fit, fit)
	_panel.queue_redraw()


func _paint_panel(on: Control) -> void:
	# Stops above the map, which has to stay in sight while it is being picked.
	var commands := _page == "commands"
	var low := 1080.0 if commands else 668.0
	var wide := 1240.0 if commands else 900.0
	var shape := PackedVector2Array(
		[Vector2.ZERO, Vector2(wide, 0), Vector2(wide - low * Vao.SLANT, low), Vector2(0, low)]
	)
	Vao.fill(on, shape, Color(Vao.NIGHT, 0.95))
	Vao.text(on, TITLES[_page], Vector2(124, 150), 76, Vao.INK)
	if commands:
		CommandsPage.paint(on, extra_commands, 322.0)
