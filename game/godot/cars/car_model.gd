# Dresses a DcCar with a generated road mesh (contract in
# ag/references/carro.md, "Montagem V08") and drives its paint and lamps.
# Sits on the car's `Body`. The mesh is generator output, outside git: without
# it the placeholder boxes of the scene stay, so a fresh clone still drives.
# `dress` can also bring another car: then everything here is put together again.
extends Node3D

## Put on other parts or colours.
signal dressed

const Models := preload("res://cars/models.gd")
const Finish := preload("res://cars/finish/car_finish.gd")
const PartMeshes := preload("res://cars/part_meshes.gd")
const KitMeshes := preload("res://cars/kit_meshes.gd")
const Neon := preload("res://cars/neon.gd")
const ExhaustFire := preload("res://cars/exhaust_fire.gd")
const Boombox := preload("res://cars/boombox.gd")
const CONTACT_SHADER := preload("res://cars/finish/contact.gdshader")
# The shader works in metres on a quad of this size.
const CONTACT_SIZE := Vector2(3.1, 5.2)
const WHEELS := ["WheelFL", "WheelFR", "WheelRL", "WheelRR"]
# What another wheel replaces; the tyre and the brake disc stay.
const WHEEL_FACE := ["rim_", "bolt_", "aroLiga_", "aroAco_"]
const FACTORY_PIPE := ^"cromado_Pipe"
const PLATE_TEXT := "DU CORRE"
## Where the plates and the mouth of the pipe are in a file that does not say it, as
## the one of the Hatch 03 (exZ in hatch.js).
const SPOTS := {
	"PlateFront": Vector3(0.0, 0.35, -2.069),
	"PlateRear": Vector3(0.0, 0.368, 1.877),
	"Pipe": Vector3(-0.45, 0.248, 1.845),
}
## Bumpers that leave everything else at the front in place.
const OPEN_FRONTS: PackedStringArray = ["", "lip", "bullbar"]
const OPEN_REARS: PackedStringArray = ["", "apron"]
## End of the name of each plate, front and rear, where a car says that a bumper hides it.
const PLATES: PackedStringArray = ["_PlateF", "_PlateR"]
const FACTORY_WING := "_Wing"
const PLATE_COLOR := Color("ebf2fb")
## In the order of `lost` in DcCar.damage_report: mirrors, then the plates.
const LOOSE_PARTS := 4
const LOOSE_PLATES := 2
## What comes off lies around this long, s.
const DEBRIS_LIFE_S := 45.0

## By car, what room_of read.
static var _rooms := {}

## Which car it is, by the name of its sheet. Set it before the car enters the tree,
## or let `dress` bring another.
@export var car_id := Models.STOCK
## Other files to look for the mesh in, instead of the car's own.
@export var model_paths := PackedStringArray()
@export var color := Color("df4225")
## Headlights and tail lamps.
@export var running_lights := false
## Detail finer than this stays out of the body, m. Set it before the car enters the
## tree, on cars that nobody stands next to: each dent costs them less.
@export var simple_m := 0.0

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
## The loudspeakers outside, on a car that ever had them.
var _boombox: Boombox
## A DcBodywork: draws the dents.
var _bodywork: RefCounted
var _plates: Array[Label3D] = []
var _spots := SPOTS.duplicate()
## How far the plates lean back, in radians: on a pickup they follow the tailgate.
var _leans := {}
## What Models.measures says about this car.
var _measures := Models.MEASURES
## The shapes the scene gave the car, for a file that brings none.
var _own_hulls := {}
## Plates under a new bumper, front and rear.
var _plate_covered: Array[bool] = [false, false]
var _lost := PackedInt32Array([0, 0, 0, 0])
var _hurt := false
var _drawing := false
var _crashed := false


func _ready() -> void:
	_car = get_parent() as Node3D
	_build(_bring(car_id))


func _bring(id: String) -> Node3D:
	return Models.bring(Models.paths(id, "road") if model_paths.is_empty() else model_paths)


func _build(fresh: Node3D) -> void:
	if fresh != null:
		if _is_whole(fresh):
			_wear(fresh)
		fresh.free()
	set_process(_finish != null and _car.has_method("brake_light"))


# Becomes another car, bare as it leaves the factory. One without a mesh changes nothing.
func _become(id: String) -> void:
	var fresh := _bring(id)
	if fresh == null:
		return
	car_id = id
	var layers := _layers() if _exhaust != null else 1
	if _bodywork != null:
		_car.disconnect("damaged", _on_damaged)
	_bodywork = null
	_finish = null
	_plates.clear()
	_plate_covered = [false, false]
	_kit.clear()
	_boombox = null
	_worn = {}
	_rims = null
	_lamp_state = []
	_lost = PackedInt32Array([0, 0, 0, 0])
	_build(fresh)
	for holder: Node in [self] + WHEELS.map(_car.get_node_or_null):
		if holder == null:
			continue
		for part: GeometryInstance3D in holder.find_children(
			"*", "GeometryInstance3D", true, false
		):
			part.layers = layers
	if _car.has_method("find_body_parts"):
		_car.call("find_body_parts")
	if _bodywork != null:
		_on_damaged(false)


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
	var id: String = look.get("car", car_id)
	if id != car_id:
		_become(id)
	var tints: Dictionary = look.get("tints", {})
	color = tints.get("body", color)
	set_weather(wetness, _dirt)
	if _finish == null:
		return
	_finish.wear(look)
	var styles: Dictionary = look.get("styles", {})
	_set_wheels(styles.get("wheels", ""), tints.get("wheels"))
	_set_exhaust(styles)
	var pipe := get_node_or_null(FACTORY_PIPE) as Node3D
	if pipe != null:
		pipe.visible = _exhaust.mesh == null
	for slot in KitMeshes.SLOTS:
		_set_piece(slot, styles.get(slot, ""))
	_uncover(styles)
	_neon.wear(styles.get("neon", ""), tints.get("neon", Color.WHITE))
	beam = Finish.beam_of(look)
	_worn = styles
	_set_speakers(look.get("speakers", 0.0), tints.get("neon"))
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
		var rest: Vector3 = [_spots["PlateFront"], _spots["PlateRear"]][i]
		plate.position = rest + _car.call("damage_shift", rest)
		plate.visible = lost[LOOSE_PLATES + i] == 0 and not _plate_covered[i]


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
	for mesh: ArrayMesh in KitMeshes.pieces(car_id, slot, style):
		var piece := MeshInstance3D.new()
		piece.name = "Kit%s%d" % [slot.capitalize(), pieces.size()]
		piece.mesh = mesh
		piece.layers = _layers()
		_finish.dress(piece)
		add_child(piece)
		pieces.append(piece)
		adopt(piece)
	_kit[slot] = pieces


# The lamps of the loudspeakers have the colour of the neon, when there is one.
func _set_speakers(speakers: float, tint: Variant) -> void:
	if _boombox == null and speakers <= 0.0:
		return
	if _boombox == null:
		_boombox = Boombox.new(_car)
		_boombox.name = "Boombox"
		add_child(_boombox)
	var lamps := _finish.material(Boombox.LAMP) as StandardMaterial3D
	if lamps != null and tint != null:
		lamps.emission = tint
	_boombox.carry(pieces_of("trunk"), _finish.material(Boombox.CONE), lamps, speakers)


# What the car came with gives way to the parts that take its place.
func _uncover(styles: Dictionary) -> void:
	var closed: Array[bool] = [
		styles.get("front", "") not in OPEN_FRONTS, styles.get("rear", "") not in OPEN_REARS
	]
	var covered: Array = _measures["covered"]
	for i in PLATES.size():
		_plate_covered[i] = closed[i] and PLATES[i] in covered
	for i in _plates.size():
		_plates[i].visible = not _plate_covered[i] and _lost[LOOSE_PLATES + i] == 0
	for part: Node in get_children():
		if not part is MeshInstance3D:
			continue
		var ends := func(tail: String) -> bool: return part.name.contains(tail)
		if part.name.contains(FACTORY_WING):
			(part as Node3D).visible = str(styles.get("wing", "")).is_empty()
		elif covered.any(ends):
			(part as Node3D).visible = not closed[int(part.name.contains(PLATES[1]))]


# The pipes go under the bumper and the skirts of the moment.
func _set_exhaust(styles: Dictionary) -> void:
	var style: String = styles.get("exhaust", "")
	var room := room_of(car_id)
	room.merge({"rear": styles.get("rear", ""), "skirts": styles.get("skirts", "")})
	var mesh := PartMeshes.exhaust(style, _spots["Pipe"], _exit(), room)
	if mesh == _exhaust.mesh and style == worn("exhaust"):
		return
	_exhaust.mesh = mesh
	if _fire == null:
		return
	if mesh == null:
		_fire.leave_from([Transform3D(Basis.IDENTITY, Vector3(0.0, 0.0, 0.03))])
	else:
		_fire.leave_from(PartMeshes.mouths(style, _spots["Pipe"], _exit(), room))


## Where the exhaust of a car can go, for PartMeshes.exhaust(): `fit`, what its kit file
## says, empty without one. The caller adds the styles the car has on.
static func room_of(car: String) -> Dictionary:
	if not _rooms.has(car):
		var kit := Models.bring(Models.paths(car, "kit"))
		var fit := kit.get_node_or_null("Fit") if kit != null else null
		_rooms[car] = fit.get_meta(&"extras", {}) if fit != null else {}
		if kit != null:
			kit.free()
	return {"car": car, "fit": _rooms[car]}


func _exit() -> Vector3:
	return Models.vector(_measures["exit"])


# Those of the rest of the body: the garage and the player's car set their own.
func _layers() -> int:
	return _exhaust.layers


func _set_wheels(style: String, painted: Variant) -> void:
	if style == worn("wheels") and painted == _rims:
		return
	_rims = painted
	var mesh := PartMeshes.wheel(style)
	var tyre := PartMeshes.tyre(style)
	var fit := PartMeshes.fit(style, Models.vector(_measures["wheel"]))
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
		own.scale = fit
		if mesh != null:
			own.set_surface_override_material(0, PartMeshes.rim_paint(style, painted))
		var rubber := holder.get_node("PlayerTyre") as MeshInstance3D
		rubber.mesh = tyre
		rubber.scale = fit
		if tyre != null:
			rubber.set_surface_override_material(0, _finish.material("pneu"))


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
	_measures = Models.measures(fresh.get_node("Body"))
	for spot: String in SPOTS:
		var own := fresh.get_node_or_null(spot) as Node3D
		_spots[spot] = own.position if own != null else SPOTS[spot]
		_leans[spot] = own.rotation.x if own != null else 0.0
	_finish.fit(_measures)
	_fit_hull()
	var hood := _car.get_node_or_null("HoodCamera") as Node3D
	if hood != null:
		hood.position = Models.vector(_measures["hood"])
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
	_exhaust.position = _spots["Pipe"]
	add_child(_exhaust)
	if _car.has_signal("popped"):
		_fire = ExhaustFire.new(_car)
		_fire.position = _spots["Pipe"]
		_fire.leave_from([Transform3D(Basis.IDENTITY, Vector3(0.0, 0.0, 0.03))])
	_add_plate("PlateFront", PI)
	_add_plate("PlateRear", 0.0)
	set_weather(wetness, _dirt)
	_follow_damage()
	# After the dents took over what is made of metal: they would wipe its material.
	_add_contact_shadow()
	if _fire != null:
		add_child(_fire)


# The shapes that bump into things, as big as the body.
func _fit_hull() -> void:
	for pair: Array in [["Collision", "lower"], ["CollisionCabin", "cabin"]]:
		var holder := _car.get_node_or_null(pair[0]) as CollisionShape3D
		if holder == null:
			continue
		if not _own_hulls.has(pair[0]):
			_own_hulls[pair[0]] = holder.shape
		var own := Models.hull(car_id, pair[1], _measures)
		holder.shape = own if own != null else _own_hulls[pair[0]]


func _follow_damage() -> void:
	if not _car.has_signal("damaged") or not ClassDB.class_exists("DcBodywork"):
		return
	_bodywork = ClassDB.instantiate("DcBodywork")
	_bodywork.call("of_car", car_id)
	_bodywork.call("keep_simple", simple_m)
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
	Models.tell(quad.material, _measures["shadow"])
	var shadow := MeshInstance3D.new()
	shadow.name = "ContactShadow"
	shadow.mesh = quad
	shadow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_neon = Neon.new()
	_neon.fit(_measures["shadow"])
	shadow.add_child(_neon)
	add_child(shadow)


func _add_plate(spot: String, yaw: float) -> void:
	var plate := Label3D.new()
	plate.text = PLATE_TEXT
	plate.font_size = 96
	plate.outline_size = 0
	plate.pixel_size = 0.00065
	plate.modulate = PLATE_COLOR
	plate.shaded = true
	plate.double_sided = false
	plate.position = _spots[spot]
	plate.basis = Basis(Vector3.RIGHT, _leans[spot]) * Basis(Vector3.UP, yaw)
	add_child(plate)
	_plates.append(plate)
