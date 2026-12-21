# Branded Vão driving readout (art/brand/DESIGN.md, D-029 and D-039): speed,
# gear, shift mode, engine speed with redline warning and shaped pedal bars so
# analogue trigger travel is visible while driving.
extends CanvasLayer

const VAO_FONT_REL := "res://../../generated/fonts/dc-vao.ttf"
const REDLINE_WARN_RPM := 5750.0
const COLOR_PRIMARY := Color(0.3843, 0.5961, 0.9333, 1.0)
const COLOR_DANGER := Color(0.9569, 0.5725, 0.5294, 1.0)

@export var car_path: NodePath

var _car: Node
var _rpm_fill: StyleBoxFlat
@onready var _speed: Label = $Panel/Box/Readout/SpeedBox/Speed
@onready var _gear: Label = $Panel/Box/Readout/GearBox/Gear
@onready var _mode: Label = $Panel/Box/Readout/GearBox/Mode
@onready var _rpm: ProgressBar = $Panel/Box/Rpm
@onready var _brake: ProgressBar = $Panel/Box/Pedals/Brake
@onready var _throttle: ProgressBar = $Panel/Box/Pedals/Throttle


func _ready() -> void:
	_car = get_node_or_null(car_path)
	if _car == null:
		push_error("driving_hud: car_path does not point at the car")
		set_process(false)
		return
	_apply_display_font()
	_rpm_fill = StyleBoxFlat.new()
	_rpm_fill.bg_color = COLOR_PRIMARY
	_rpm.add_theme_stylebox_override("fill", _rpm_fill)


func _process(_delta: float) -> void:
	_speed.text = "%d" % roundi(absf(float(_car.call("speed_kmh"))))
	_gear.text = String(_car.call("gear_label"))
	_mode.text = "AUTO" if bool(_car.call("is_automatic")) else "MANUAL"
	var rpm := float(_car.call("rpm"))
	_rpm.value = rpm
	if _rpm_fill != null:
		_rpm_fill.bg_color = COLOR_DANGER if rpm >= REDLINE_WARN_RPM else COLOR_PRIMARY
	if _car.has_method("brake_pedal"):
		_brake.value = float(_car.call("brake_pedal"))
		_throttle.value = float(_car.call("throttle_pedal"))


# Loads the generated Du Corre Vão display font for big numbers when present
# locally; falls back cleanly in fresh CI checkouts where generated/ is absent.
func _apply_display_font() -> void:
	var global_path := ProjectSettings.globalize_path(VAO_FONT_REL)
	if not FileAccess.file_exists(global_path):
		return
	var font := FontFile.new()
	if font.load_dynamic_font(global_path) != OK:
		return
	_speed.add_theme_font_override("font", font)
	_gear.add_theme_font_override("font", font)
