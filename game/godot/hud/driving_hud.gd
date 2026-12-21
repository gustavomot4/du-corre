# Driving HUD: a speedometer and a map, each in the look the player picked in
# the settings (Copo by default), over any track. The gauges read DriveState;
# this script only wires car, settings and window size together.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const DriveState := preload("res://hud/drive_state.gd")
const Gauge := preload("res://hud/gauges/gauge.gd")
const StreetMap := preload("res://hud/map/street_map.gd")
const GAUGES := {
	"cup": preload("res://hud/gauges/cup_gauge.gd"),
	"blade": preload("res://hud/gauges/blade_gauge.gd"),
	"closing": preload("res://hud/gauges/closing_gauge.gd"),
}
const SIZES := {"normal": 1.0, "large": 1.3}
const NOTICE_S := 3.0

@export var car_path: NodePath
## Node with map_streets() and map_blocks(). Without streets there is no map.
@export var streets_path: NodePath

var gauge: Gauge
var map: StreetMap

var _car: Node3D
var _settings: RefCounted
var _state := DriveState.new()
var _streets: Array = []
var _blocks: Array = []
var _notice_text := ""
var _notice_left := 0.0
var _notice: Control

@onready var _frame: Control = $Frame


func _ready() -> void:
	# The settings screen pauses the game and previews the HUD live.
	process_mode = Node.PROCESS_MODE_ALWAYS
	_car = get_node_or_null(car_path) as Node3D
	if _car == null:
		push_error("driving_hud: car_path does not point at the car")
		set_process(false)
		return
	_settings = GameSettings.shared()
	_settings.connect("changed", _on_setting_changed)
	_notice = Vao.layer(_frame, _paint_notice)
	var source := get_node_or_null(streets_path)
	if source != null:
		_streets = source.call("map_streets")
		_blocks = source.call("map_blocks")
	_rebuild()
	get_viewport().size_changed.connect(_place)
	notify("ESC OU START: AJUSTES")


func _process(delta: float) -> void:
	_state.read(_car, 0.0 if get_tree().paused else delta)
	gauge.show_state(_state)
	if map != null:
		map.follow(_car)
	if _notice_left > 0.0:
		_notice_left -= delta
		_notice.modulate.a = clampf(_notice_left / 0.4, 0.0, 1.0)


## Replaces what the map shows. See StreetMesh for the street fields.
func set_streets(streets: Array, blocks: Array) -> void:
	_streets = streets
	_blocks = blocks
	_rebuild()


## Short line at the top left that fades on its own.
func notify(message: String) -> void:
	_notice_text = message
	_notice_left = NOTICE_S
	_notice.modulate.a = 1.0
	_notice.queue_redraw()


func _on_setting_changed(_key: String) -> void:
	_rebuild()


func _rebuild() -> void:
	for old: Control in [gauge, map]:
		if old != null:
			_frame.remove_child(old)
			old.queue_free()
	gauge = GAUGES[_settings.call("value", GameSettings.SPEEDOMETER)].new()
	map = null
	if not _streets.is_empty():
		map = StreetMap.new()
		map.setup(_settings.call("value", GameSettings.MAP), _streets, _blocks, gauge.map_lift)
	# The gauge may shade the whole lower edge, so the map goes on top of it.
	for piece: Control in [gauge, map]:
		if piece != null:
			piece.mouse_filter = Control.MOUSE_FILTER_IGNORE
			# Off-screen controls are skipped; see Vao.layer.
			piece.size = Vao.FRAME
			_frame.add_child(piece)
	_place()


## Pins both frames to the bottom corners at any window shape.
func _place() -> void:
	var window := get_viewport().get_visible_rect().size
	var fit := minf(window.x / Vao.FRAME.x, window.y / Vao.FRAME.y)
	fit *= float(SIZES[_settings.call("value", GameSettings.SIZE)])
	var drawn := Vao.FRAME * fit
	gauge.scale = Vector2(fit, fit)
	gauge.half_width = window.x * 0.5 / fit
	gauge.position.y = window.y - drawn.y
	gauge.position.x = (window.x - drawn.x) * (0.5 if gauge.centered else 1.0)
	if map != null:
		map.scale = Vector2(fit, fit)
		map.position = Vector2(0, window.y - drawn.y)
	_notice.scale = Vector2(fit, fit)
	for piece: Control in [gauge, map, _notice]:
		if piece != null:
			_repaint(piece)


## Text is rasterised for the size on screen, so a new scale needs new glyphs.
func _repaint(node: CanvasItem) -> void:
	node.queue_redraw()
	for child in node.get_children():
		if child is CanvasItem:
			_repaint(child)


func _paint_notice(on: Control) -> void:
	if _notice_text.is_empty():
		return
	# Solid band: at the top there is only sky behind, too bright by day.
	var wide := Vao.width(_notice_text, 32) + 56.0
	var band := PackedVector2Array(
		[Vector2(107, 60), Vector2(96 + wide, 60), Vector2(85 + wide, 116), Vector2(96, 116)]
	)
	Vao.fill(on, band, Color(Vao.NIGHT, 0.9))
	Vao.text(on, _notice_text, Vector2(124, 99), 32, Vao.INK)
