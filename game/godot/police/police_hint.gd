# What the player feels of the police: the plate that says somebody is watching,
# and the red and blue that spills in from the sides when they are close.
extends CanvasLayer

const Vao := preload("res://shared/ui/vao.gd")
const Texts := preload("res://police/police_texts.gd")
const PatrolUnit := preload("res://police/patrol_unit.gd")
const AT := Vector2(1354, 60)
const SIZE := Vector2(470, 56)
const FADE_S := 0.25
## How strong the light at the edge of the screen may get.
const SPILL := 0.2

var _reason := ""
var _suspicion := 0.0
var _spill := Vector2.ZERO
var _plate: Control
var _edge: Control


func _ready() -> void:
	# Out of sight while a menu is open (menu/pause_menu.gd).
	add_to_group(&"glass")
	layer = 1
	_edge = Control.new()
	_edge.set_anchors_preset(Control.PRESET_FULL_RECT)
	_edge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_edge.draw.connect(_paint_edge)
	add_child(_edge)
	_plate = Vao.layer(self, _paint)
	_plate.modulate.a = 0.0
	get_viewport().size_changed.connect(_fit)
	_fit()


## `suspicion` goes from 0 to 1, when they come; `reason` is an offence.
func watch(suspicion: float, reason: String) -> void:
	var seen := snappedf(suspicion, 0.01)
	if seen > 0.0 and (seen != _suspicion or reason != _reason):
		_reason = reason
		_plate.queue_redraw()
	_suspicion = seen


## How much of the red and of the blue reaches the player, 0 to 1.
func spill(light: Vector2) -> void:
	if light != _spill:
		_spill = light
		_edge.queue_redraw()


func _process(delta: float) -> void:
	var wanted := 1.0 if _suspicion > 0.02 else 0.0
	_plate.modulate.a = move_toward(_plate.modulate.a, wanted, delta / FADE_S)


func _fit() -> void:
	Vao.fit(_plate)
	_plate.position.y = 0.0


func _paint(on: Control) -> void:
	Vao.plate(on, AT, SIZE, Color(Vao.NIGHT, 0.9))
	var about: String = Texts.OFFENCES.get(_reason, Texts.WATCHED)
	Vao.text(on, Texts.WATCHED, AT + Vector2(30, 24), 20, Vao.DANGER)
	Vao.text(on, about, AT + Vector2(26, 49), 24, Vao.INK)
	var line := AT + Vector2(0, SIZE.y)
	var long := SIZE.x - SIZE.y * Vao.SLANT
	Vao.plate(on, line, Vector2(long, 6), Color(Vao.INK, 0.16))
	Vao.plate(on, line, Vector2(maxf(long * _suspicion, 3.0), 6), Vao.DANGER)


func _paint_edge() -> void:
	var size := _edge.size
	for i in 2:
		var tint: Color = PatrolUnit.RED if i == 0 else PatrolUnit.BLUE
		var level := _spill[i]
		if level > 0.01:
			var x := -size.x * 0.22 if i == 0 else size.x * 0.78
			var area := Rect2(x, -size.y * 0.15, size.x * 0.44, size.y * 1.3)
			Vao.glow(_edge, area, Color(tint, SPILL * level))
