# Pause screen with the HUD and sound settings. The game stops behind it and the HUD
# stays in sight, so every change shows at once on the real thing.
extends CanvasLayer

signal toggled(open: bool)

const Vao := preload("res://shared/ui/vao.gd")
const MenuList := preload("res://shared/ui/menu_list.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const NAMES := {
	GameSettings.SPEEDOMETER: {"cup": "COPO", "blade": "LÂMINA", "closing": "CERCO"},
	GameSettings.MAP: {"cup": "COPO", "blade": "LÂMINA", "closing": "CERCO"},
	GameSettings.SIZE: {"normal": "NORMAL", "large": "GRANDE"},
	GameSettings.VOLUME:
	{"0": "MUDO", "20": "20 %", "40": "40 %", "60": "60 %", "80": "80 %", "100": "100 %"},
}
## Command, keyboard, controller. The bindings live in dc-bridge/src/input.rs.
const COMMANDS := [
	["ACELERAR", "W", "RT"],
	["FREAR E DAR RÉ", "S", "LT"],
	["VIRAR", "A / D", "ANALÓGICO ESQ."],
	["FREIO DE MÃO", "ESPAÇO", "A"],
	["MARCHAS", "Q / E", "LB / RB"],
	["CÂMBIO MANUAL", "M", "X"],
	["CÂMERA", "C", "Y"],
	["OLHAR EM VOLTA", "BOTÃO DIR. DO MOUSE", "ANALÓGICO DIR."],
	["OLHAR PARA TRÁS", "B", "CLIQUE DO ANALÓGICO"],
	["DESVIRAR O CARRO", "R", "BACK"],
]

## Rows a track adds to the commands page, in the same three columns.
var extra_commands: Array = []

var _settings: RefCounted
var _panel: Control
var _list: MenuList
var _back: MenuList
var _commands_open := false


func _ready() -> void:
	_settings = GameSettings.shared()
	_panel = Vao.layer(self, _paint_panel)
	_list = MenuList.new()
	_list.position = Vector2(96, 196)
	_panel.add_child(_list)
	_list.add_action("VOLTAR PRO CORRE", close)
	_add_setting("VELOCÍMETRO", GameSettings.SPEEDOMETER)
	_add_setting("MAPA", GameSettings.MAP)
	_add_setting("TAMANHO", GameSettings.SIZE)
	_add_setting("VOLUME", GameSettings.VOLUME)
	_list.add_action("COMANDOS", _show_commands.bind(true))
	_list.add_action("SAIR DO JOGO", func() -> void: get_tree().quit())
	_back = MenuList.new()
	_back.position = Vector2(96, 196)
	_back.add_action("VOLTAR", _show_commands.bind(false))
	_panel.add_child(_back)
	get_viewport().size_changed.connect(_fit)
	_fit()
	_show_commands(false)


func _input(event: InputEvent) -> void:
	var pause := InputMap.has_action("dc_pause") and event.is_action_pressed("dc_pause")
	if pause and not visible:
		open()
	elif visible and event.is_action_pressed("ui_cancel") and _commands_open:
		# Esc also pauses, but inside a page it means one step back.
		_show_commands(false)
	elif visible and (pause or event.is_action_pressed("ui_cancel")):
		close()
	else:
		return
	get_viewport().set_input_as_handled()


func open() -> void:
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	get_tree().paused = true
	visible = true
	_list.refresh()
	_show_commands(false)
	toggled.emit(true)


func close() -> void:
	visible = false
	get_tree().paused = false
	toggled.emit(false)


func _add_setting(title: String, key: String) -> void:
	var names: Dictionary = NAMES[key]
	_list.add_choice(
		title,
		func() -> String: return names[_settings.call("value", key)],
		func(direction: int) -> void: _settings.call("step", key, direction)
	)


func _show_commands(on: bool) -> void:
	_commands_open = on
	_list.visible = not on
	_back.visible = on
	_panel.queue_redraw()
	if visible:
		(_back if on else _list).focus_first()


func _fit() -> void:
	var window := get_viewport().get_visible_rect().size
	var fit := minf(window.x / Vao.FRAME.x, window.y / Vao.FRAME.y)
	_panel.scale = Vector2(fit, fit)
	_panel.queue_redraw()


func _paint_panel(on: Control) -> void:
	# Stops above the map, which has to stay in sight while it is being picked.
	var low := 1080.0 if _commands_open else 668.0
	var wide := 1240.0 if _commands_open else 900.0
	var shape := PackedVector2Array(
		[Vector2.ZERO, Vector2(wide, 0), Vector2(wide - low * Vao.SLANT, low), Vector2(0, low)]
	)
	Vao.fill(on, shape, Color(Vao.NIGHT, 0.95))
	Vao.text(on, "COMANDOS" if _commands_open else "PAUSA", Vector2(124, 150), 76, Vao.INK)
	if not _commands_open:
		return
	var rows: Array = COMMANDS + extra_commands
	var y := 322.0
	var step := minf(46.0, 700.0 / rows.size())
	Vao.text(on, "TECLADO", Vector2(500, y), 24, Vao.MUTED)
	Vao.text(on, "CONTROLE", Vector2(810, y), 24, Vao.MUTED)
	for row: Array in rows:
		y += step
		Vao.text(on, row[0], Vector2(124, y), 28, Vao.INK)
		Vao.text(on, row[1], Vector2(500, y), 28, Vao.INK)
		Vao.text(on, row[2], Vector2(810, y), 28, Vao.INK)
