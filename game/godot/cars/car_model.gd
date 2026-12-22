# Dresses a DcCar with a generated road mesh (contract in
# ag/references/carro.md, "Montagem V08") and drives its paint and lamps.
# Sits on the car's `Body`. The mesh is generator output, outside git: without
# it the placeholder boxes of the scene stay, so a fresh clone still drives.
extends Node3D

const Finish := preload("res://cars/finish/car_finish.gd")
const CONTACT_SHADER := preload("res://cars/finish/contact.gdshader")
# The shader works in metres on a quad of this size.
const CONTACT_SIZE := Vector2(3.1, 5.2)
const WHEELS := ["WheelFL", "WheelFR", "WheelRL", "WheelRR"]
const PLATE_TEXT := "DU CORRE"
const PLATE_FRONT := Vector3(0.0, 0.35, -2.069)
const PLATE_REAR := Vector3(0.0, 0.368, 1.877)
const PLATE_COLOR := Color("ebf2fb")

## Looked up in order: from game/godot, then from a project assembled in
## generated/<name>/project (tools/avenue-drive).
@export var model_paths: PackedStringArray = [
	"res://../../generated/lab/hatch-road.glb",
	"res://../../lab/hatch-road.glb",
]
@export var color := Color("df4225")
## Headlights and tail lamps.
@export var running_lights := false

var _car: Node3D
var _finish: Finish
var _lamp_state := []


func _ready() -> void:
	_car = get_parent() as Node3D
	var model := _load_model()
	if model != null:
		_wear(model)
		model.free()
	set_process(_finish != null and _car.has_method("brake_light"))


func _process(_delta: float) -> void:
	var brake := snappedf(float(_car.call("brake_light")), 0.01)
	var state := [running_lights, brake, bool(_car.call("reverse_light"))]
	if state == _lamp_state:
		return
	_lamp_state = state
	_finish.light(running_lights, brake, Finish.Turn.OFF, state[2])


## False while the placeholder boxes are showing.
func has_model() -> bool:
	return _finish != null


## `wetness` and `dirt` go from 0 to 1.
func set_weather(wetness: float, dirt: float) -> void:
	if _finish != null:
		_finish.paint(color, wetness, dirt)


func _load_model() -> Node3D:
	for path in model_paths:
		var full := ProjectSettings.globalize_path(path)
		if not FileAccess.file_exists(full):
			continue
		var document := GLTFDocument.new()
		var state := GLTFState.new()
		if document.append_from_file(full, state) != OK:
			push_warning("CarModel: could not read %s" % full)
			continue
		var model := document.generate_scene(state) as Node3D
		var finish := Finish.new()
		if _has_parts(model) and finish.bind(model):
			_finish = finish
			return model
		push_warning("CarModel: %s does not follow the car contract" % full)
		model.free()
	return null


func _has_parts(model: Node3D) -> bool:
	return (["Body"] + WHEELS).all(func(part: String) -> bool: return model.has_node(part))


func _wear(model: Node3D) -> void:
	_replace_children(self, model.get_node("Body"))
	for wheel: String in WHEELS:
		var holder := _car.get_node_or_null(wheel)
		if holder != null:
			_replace_children(holder, model.get_node(wheel))
	_add_plate(PLATE_FRONT, PI)
	_add_plate(PLATE_REAR, 0.0)
	_add_contact_shadow()
	set_weather(0.0, 0.0)


func _replace_children(holder: Node, source: Node) -> void:
	for old in holder.get_children():
		holder.remove_child(old)
		old.queue_free()
	for part in source.get_children():
		part.owner = null
		source.remove_child(part)
		holder.add_child(part)


# DcCar lays it on the plane of the four tyres (dc-bridge, CONTACT_SHADOW_NODE).
func _add_contact_shadow() -> void:
	var quad := PlaneMesh.new()
	quad.size = CONTACT_SIZE
	quad.material = ShaderMaterial.new()
	(quad.material as ShaderMaterial).shader = CONTACT_SHADER
	var shadow := MeshInstance3D.new()
	shadow.name = "ContactShadow"
	shadow.mesh = quad
	shadow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(shadow)


func _add_plate(at: Vector3, yaw: float) -> void:
	var plate := Label3D.new()
	plate.text = PLATE_TEXT
	plate.font_size = 96
	plate.outline_size = 0
	plate.pixel_size = 0.00065
	plate.modulate = PLATE_COLOR
	plate.shaded = true
	plate.double_sided = false
	plate.position = at
	plate.rotation.y = yaw
	add_child(plate)
