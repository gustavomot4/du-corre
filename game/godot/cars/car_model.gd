# Dresses a DcCar with a generated road mesh (contract in
# ag/references/carro.md, "Montagem V08") and drives its paint and lamps.
# Sits on the car's `Body`. The mesh is generator output, outside git: without
# it the placeholder boxes of the scene stay, so a fresh clone still drives.
extends Node3D

## Put on other parts or colours.
signal dressed

const Finish := preload("res://cars/finish/car_finish.gd")
const PartMeshes := preload("res://cars/part_meshes.gd")
const KitMeshes := preload("res://cars/kit_meshes.gd")
const Neon := preload("res://cars/neon.gd")
const ExhaustFire := preload("res://cars/exhaust_fire.gd")
const CONTACT_SHADER := preload("res://cars/finish/contact.gdshader")
# The shader works in metres on a quad of this size.
const CONTACT_SIZE := Vector2(3.1, 5.2)
const WHEELS := ["WheelFL", "WheelFR", "WheelRL", "WheelRR"]
# What another wheel replaces; the tyre and the brake disc stay.
const WHEEL_FACE := ["rim_", "bolt_", "aroLiga_"]
# Mouth of the pipe under the rear bumper, exZ in hatch.js.
const PIPE := Vector3(-0.45, 0.248, 1.845)
const FACTORY_PIPE := ^"cromado_Pipe"
const PLATE_TEXT := "DU CORRE"
const PLATE_FRONT := Vector3(0.0, 0.35, -2.069)
const PLATE_REAR := Vector3(0.0, 0.368, 1.877)
const PLATE_COLOR := Color("ebf2fb")
## In the order of `lost` in DcCar.damage_report: mirrors, then the plates.
const LOOSE_PARTS := 4
const LOOSE_PLATES := 2
## On a mesh, its versions for far away: DcBodywork writes them back with dents.
const COARSE := &"coarse"
## Never drawn simpler: the glass lies so close over a dark plate that the plate
## would come through in patches.
const ALWAYS_WHOLE: PackedStringArray = ["vidroEscuro"]
## What comes off lies around this long, s.
const DEBRIS_LIFE_S := 45.0

## Looked up in order: from game/godot, then from a project assembled in
## generated/<name>/project (tools/avenue-drive).
const MODEL_PATHS: PackedStringArray = [
	"res://../../generated/lab/hatch-road.glb",
	"res://../../lab/hatch-road.glb",
]

@export var model_paths := MODEL_PATHS
@export var color := Color("df4225")
## Headlights and tail lamps.
@export var running_lights := false

## A model already read, to be copied: for many cars that share it. Set it before
## the car enters the tree.
var model: Node3D
## Water on the car, 0 to 1. Set it with set_weather().
var wetness := 0.0
## The last `DcGarage.look()` it was dressed with.
var look := {}
## Colour of the headlights on the road.
var beam := Finish.BEAMS[0]

var _car: Node3D
var _finish: Finish
var _lamp_state := []
var _dirt := 0.0
## Parts on the car, by slot, and what they are made of.
var _worn := {}
var _kit := {}
## Colour of the wheels, if they were painted.
var _rims: Variant
var _exhaust: MeshInstance3D
var _neon: Neon
var _fire: ExhaustFire
## A DcBodywork: draws the dents.
var _bodywork: RefCounted
var _plates: Array[Label3D] = []
var _lost := PackedInt32Array([0, 0, 0, 0])
var _hurt := false
var _drawing := false
var _crashed := false


func _ready() -> void:
	_car = get_parent() as Node3D
	var fresh := (model.duplicate() if model != null else read_model(model_paths)) as Node3D
	model = null
	if fresh != null:
		if _is_whole(fresh):
			_wear(fresh)
		fresh.free()
	set_process(_finish != null and _car.has_method("brake_light"))


func _process(_delta: float) -> void:
	if _hurt:
		_show_damage()
	if _drawing:
		_drawing = _bodywork.call("draw")
	var brake := snappedf(float(_car.call("brake_light")), 0.01)
	var high := _car.has_method("is_high_beam") and bool(_car.call("is_high_beam"))
	var state := [running_lights, brake, bool(_car.call("reverse_light")), high]
	if state == _lamp_state:
		return
	_lamp_state = state
	_finish.light(running_lights, brake, Finish.Turn.OFF, state[2], high)


## False while the placeholder boxes are showing.
func has_model() -> bool:
	return _finish != null


## Both go from 0 to 1.
func set_weather(water: float, dirt: float) -> void:
	wetness = water
	_dirt = dirt
	if _finish != null:
		_finish.paint(color, wetness, dirt)


## Shows the paint and the parts of a `DcGarage.look()`.
func dress(fresh: Dictionary) -> void:
	look = fresh
	var tints: Dictionary = look.get("tints", {})
	color = tints.get("body", color)
	set_weather(wetness, _dirt)
	if _finish == null:
		return
	_finish.wear(look)
	var styles: Dictionary = look.get("styles", {})
	_set_wheels(styles.get("wheels", ""), tints.get("wheels"))
	_exhaust.mesh = PartMeshes.exhaust(styles.get("exhaust", ""))
	var pipe := get_node_or_null(FACTORY_PIPE) as Node3D
	if pipe != null:
		pipe.visible = _exhaust.mesh == null
	for slot in KitMeshes.SLOTS:
		_set_piece(slot, styles.get(slot, ""))
	if _fire != null and styles.get("exhaust", "") != worn("exhaust"):
		_fire.leave_from(PartMeshes.mouths(styles.get("exhaust", "")))
	_neon.wear(styles.get("neon", ""), tints.get("neon", Color.WHITE))
	beam = Finish.beam_of(look)
	_worn = styles
	dressed.emit()


## The meshes of the part in a slot of KitMeshes.SLOTS.
func pieces_of(slot: String) -> Array:
	return _kit.get(slot, [])


## Style of the part in a slot; empty for the original.
func worn(slot: String) -> String:
	return _worn.get(slot, "")


## The lamps of a car nobody drives.
func stand(lit: bool) -> void:
	running_lights = lit
	if _finish != null:
		_finish.light(lit, 0.0, Finish.Turn.OFF, false)


## Lets the dents reach a mesh from somewhere else that stands in the car's own
## frame, such as the bonnet seen from the driver's seat.
func adopt(mesh: MeshInstance3D) -> void:
	if _bodywork != null:
		_bodywork.call("adopt", mesh)
		_drawing = true


## A material of the painted body, by the name the generator gives it.
func finish_material(key: String) -> Material:
	return _finish.material(key) if _finish != null else null


func _on_damaged(crash: bool) -> void:
	# A crash lasts a few steps: draw it once per frame.
	_hurt = true
	_crashed = _crashed or crash


func _show_damage() -> void:
	_hurt = false
	var report: Dictionary = _car.call("damage_report")
	var lost: PackedInt32Array = report["lost"]
	if _crashed:
		for which in LOOSE_PARTS:
			if lost[which] == 1 and _lost[which] == 0:
				_drop(_bodywork.call("piece", which))
	_crashed = false
	_lost = lost
	_bodywork.call("show", _car)
	_drawing = true
	_finish.break_glass(report["lamps_out"], report["cracks"])
	for i in _plates.size():
		var plate := _plates[i]
		var rest: Vector3 = [PLATE_FRONT, PLATE_REAR][i]
		plate.position = rest + _car.call("damage_shift", rest)
		plate.visible = lost[LOOSE_PLATES + i] == 0


# Leaves a piece of the car on the road.
func _drop(piece: Dictionary) -> void:
	if piece.is_empty():
		return
	var mesh: Mesh = piece["mesh"]
	var box := BoxShape3D.new()
	box.size = mesh.get_aabb().size.max(Vector3.ONE * 0.03)
	var shape := CollisionShape3D.new()
	shape.shape = box
	var look := MeshInstance3D.new()
	look.mesh = mesh
	var body := RigidBody3D.new()
	body.mass = 0.8
	body.collision_layer = 0
	body.add_child(shape)
	body.add_child(look)
	_car.get_parent().add_child(body)
	var center: Vector3 = piece["center"]
	body.global_transform = _car.global_transform * Transform3D(Basis.IDENTITY, center)
	var away := _car.global_basis * Vector3(center.x, 0.6, center.z).normalized()
	body.linear_velocity = (_car as RigidBody3D).linear_velocity * 0.8 + away * 2.2
	body.angular_velocity = Vector3(center.z, center.x, 1.0) * 6.0
	body.reset_physics_interpolation()
	get_tree().create_timer(DEBRIS_LIFE_S, false).timeout.connect(body.queue_free)


# Puts a part of the body on, in place of the one that was there.
func _set_piece(slot: String, style: String) -> void:
	if style == worn(slot):
		return
	for old: MeshInstance3D in _kit.get(slot, []):
		remove_child(old)
		old.queue_free()
	var pieces: Array[MeshInstance3D] = []
	for mesh: ArrayMesh in KitMeshes.pieces(slot, style):
		var piece := MeshInstance3D.new()
		piece.name = "Kit%s%d" % [slot.capitalize(), pieces.size()]
		piece.mesh = mesh
		piece.layers = _layers()
		_finish.dress(piece)
		add_child(piece)
		pieces.append(piece)
		adopt(piece)
	_kit[slot] = pieces


# Those of the rest of the body: the garage and the player's car set their own.
func _layers() -> int:
	return _exhaust.layers


func _set_wheels(style: String, painted: Variant) -> void:
	if style == worn("wheels") and painted == _rims:
		return
	_rims = painted
	var mesh := PartMeshes.wheel(style)
	var tyre := PartMeshes.tyre(style)
	for wheel: String in WHEELS:
		var holder := _car.get_node_or_null(wheel)
		if holder == null:
			continue
		for part in holder.get_children():
			var is_face := func(prefix: String) -> bool: return part.name.begins_with(prefix)
			if WHEEL_FACE.any(is_face):
				(part as Node3D).visible = mesh == null
			elif part.name.begins_with("pneu_"):
				(part as Node3D).visible = tyre == null
		var own := holder.get_node("PlayerWheel") as MeshInstance3D
		own.mesh = mesh
		if mesh != null:
			own.set_surface_override_material(0, PartMeshes.rim_paint(style, painted))
		var rubber := holder.get_node("PlayerTyre") as MeshInstance3D
		rubber.mesh = tyre
		if tyre != null:
			rubber.set_surface_override_material(0, _finish.material("pneu"))


## The mesh of the car as the generator wrote it, or null without one.
static func read_model(paths: PackedStringArray) -> Node3D:
	for path in paths:
		var full := ProjectSettings.globalize_path(path)
		if not FileAccess.file_exists(full):
			continue
		var document := GLTFDocument.new()
		var state := GLTFState.new()
		if document.append_from_file(full, state) != OK:
			push_warning("CarModel: could not read %s" % full)
			continue
		var fresh := document.generate_scene(state) as Node3D
		_simplify(fresh)
		return fresh
	return null


# Gives each mesh versions with fewer triangles, which the engine picks by how big
# it is on the screen. A car has 90,000 and in a chase there are ten.
static func _simplify(fresh: Node3D) -> void:
	for node: MeshInstance3D in fresh.find_children("*", "MeshInstance3D", true, false):
		if node.mesh.get_surface_count() != 1 or node.name in ALWAYS_WHOLE:
			continue
		var arrays := node.mesh.surface_get_arrays(0)
		var maker := ImporterMesh.new()
		maker.add_surface(Mesh.PRIMITIVE_TRIANGLES, arrays)
		maker.generate_lods(60.0, 25.0, [])
		var coarse := {}
		for step in maker.get_surface_lod_count(0):
			coarse[maker.get_surface_lod_size(0, step)] = maker.get_surface_lod_indices(0, step)
		var mesh := ArrayMesh.new()
		mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays, [], coarse)
		mesh.surface_set_material(0, node.mesh.surface_get_material(0))
		mesh.set_meta(COARSE, coarse)
		node.mesh = mesh


func _is_whole(fresh: Node3D) -> bool:
	var finish := Finish.new()
	if _has_parts(fresh) and finish.bind(fresh):
		_finish = finish
		return true
	push_warning("CarModel: the generated car does not follow the contract")
	return false


func _has_parts(fresh: Node3D) -> bool:
	return (["Body"] + WHEELS).all(func(part: String) -> bool: return fresh.has_node(part))


func _wear(fresh: Node3D) -> void:
	_replace_children(self, fresh.get_node("Body"))
	for wheel: String in WHEELS:
		var holder := _car.get_node_or_null(wheel)
		if holder != null:
			_replace_children(holder, fresh.get_node(wheel))
			for own: String in ["PlayerWheel", "PlayerTyre"]:
				var other := MeshInstance3D.new()
				other.name = own
				# They are drawn for the right side.
				other.rotation.y = PI if wheel.ends_with("L") else 0.0
				holder.add_child(other)
	_exhaust = MeshInstance3D.new()
	_exhaust.name = "PlayerExhaust"
	_exhaust.position = PIPE
	add_child(_exhaust)
	if _car.has_signal("popped"):
		_fire = ExhaustFire.new(_car)
		_fire.position = PIPE
		_fire.leave_from(PartMeshes.mouths(""))
	_add_plate(PLATE_FRONT, PI)
	_add_plate(PLATE_REAR, 0.0)
	set_weather(0.0, 0.0)
	_follow_damage()
	# After the dents took over what is made of metal: they would wipe its material.
	_add_contact_shadow()
	if _fire != null:
		add_child(_fire)


func _follow_damage() -> void:
	if not _car.has_signal("damaged") or not ClassDB.class_exists("DcBodywork"):
		return
	_bodywork = ClassDB.instantiate("DcBodywork")
	for part in get_children():
		# The calipers follow the wheels, and the plates' text moves by itself.
		if part is MeshInstance3D and not part.name.begins_with("Caliper"):
			adopt(part)
	_car.connect("damaged", _on_damaged)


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
	_neon = Neon.new()
	shadow.add_child(_neon)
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
	_plates.append(plate)
