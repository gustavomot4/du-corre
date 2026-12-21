# Minimal driving readout: speed, gear and engine speed. The branded HUD comes
# with the theme generated from art/brand/DESIGN.md (D-039).
extends CanvasLayer

@export var car_path: NodePath

var _car: Node
@onready var _speed: Label = $Panel/Box/Speed
@onready var _gear: Label = $Panel/Box/Gear
@onready var _rpm: ProgressBar = $Panel/Box/Rpm


func _ready() -> void:
	_car = get_node_or_null(car_path)
	if _car == null:
		push_error("driving_hud: car_path does not point at the car")
		set_process(false)


func _process(_delta: float) -> void:
	_speed.text = "%d km/h" % roundi(absf(float(_car.call("speed_kmh"))))
	var mode := "" if bool(_car.call("is_automatic")) else "  MANUAL"
	_gear.text = "%s%s" % [_car.call("gear_label"), mode]
	_rpm.value = float(_car.call("rpm"))
