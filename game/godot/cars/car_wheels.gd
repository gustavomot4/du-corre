# The wheels a car stands on: the ones it came with or the player's, how wide the ones of
# each axle are, their tyres and the brakes behind them. It hangs in the four holders that
# DcCar moves, but for the calipers, which are in the body and do not turn.
extends RefCounted

const WheelMeshes := preload("res://cars/wheel_meshes.gd")
const TyreMeshes := preload("res://cars/tyre_meshes.gd")
const BrakeMeshes := preload("res://cars/brake_meshes.gd")
const Shapes := preload("res://cars/shapes.gd")

const HOLDERS: PackedStringArray = ["WheelFL", "WheelFR", "WheelRL", "WheelRR"]
const TYRE := "pneu_"
const DISC := "freio_"
## Stays as it is behind a wider wheel. A cover that is part of the look of the factory
## wheel, further out than this, leaves with it.
const BACK := "cubo_"
const BACK_M := 0.02
const WHITE_WALL := "white-wall"
## Where the stand goes when a wheel is off, from the middle of the wheel, m.
const STAND := Vector3(0.24, 0.0, 0.40)
const STAND_TALL := 0.17
const NEAR := 16.0

var _holders: Array[Node3D] = []
var _finish: RefCounted
var _measures: Vector3
var _on := []
var _look := {}
## By holder, the caliper in the body and the mesh it came with.
var _calipers := {}
var _factory_calipers := {}
## The wheel that is off, and what holds the car meanwhile.
var _off: Node3D
var _stand: MeshInstance3D


## `finish` is the CarFinish of the car, and `measures` what Models.measures() says of its
## wheel: the radius of the tyre, the one of its hole and the width of the rim.
func _init(car: Node, finish: RefCounted, measures: Vector3) -> void:
	_finish = finish
	_measures = measures
	for name in HOLDERS:
		var holder := car.get_node_or_null(name) as Node3D
		if holder == null:
			continue
		_holders.append(holder)
		var caliper := (
			car.get_node_or_null("Body/" + name.replace("Wheel", "Caliper")) as MeshInstance3D
		)
		if caliper != null:
			_calipers[holder] = caliper
			_factory_calipers[holder] = caliper.mesh
		for own: String in ["PlayerWheel", "PlayerTyre", "PlayerBand", "PlayerDisc", "PlayerHub"]:
			var mesh := MeshInstance3D.new()
			mesh.name = own
			# They are drawn for the right side.
			mesh.rotation.y = PI if name.ends_with("L") else 0.0
			holder.add_child(mesh)
		var hub := holder.get_node("PlayerHub") as MeshInstance3D
		hub.mesh = BrakeMeshes.hub()
		hub.hide()


## Puts on the wheels of a `DcGarage.look()`.
func wear(look: Dictionary) -> void:
	_look = look
	var styles: Dictionary = look.get("styles", {})
	var tints: Dictionary = look.get("tints", {})
	var style: String = styles.get("wheels", "")
	var widths: Vector2 = look.get("wheel_widths", Vector2.ONE)
	var banded: bool = styles.get("fitment", "") == WHITE_WALL
	var tyre: String = styles.get("tires", "")
	var brakes: String = styles.get("brakes", "")
	var painted: Variant = tints.get("wheels")
	var asked := [style, painted, widths, banded, tyre, brakes, tints.get("calipers"), _off]
	if asked == _on:
		return
	_on = asked
	for holder in _holders:
		var wide := Vector3(widths.x if _is_front(holder) else widths.y, 1.0, 1.0)
		_set_wheel(holder, style, painted, WheelMeshes.fit(style, _measures) * wide)
		_set_tyre(holder, style, tyre, wide, banded)
		_leave_factory(holder, style, wide)
		_set_brake(holder, brakes, tints.has("calipers"))
		if holder == _off:
			_bare(holder)


## Takes a wheel off, by the name of its holder, and puts the car on a stand, or puts the
## wheel back for an empty name. Nobody drives meanwhile.
func take_off(which: StringName) -> void:
	var found: Node3D = null
	for holder in _holders:
		if holder.name == which:
			found = holder
	if found == _off:
		return
	_off = found
	if _stand != null:
		_stand.queue_free()
		_stand = null
	if _off != null:
		_stand = _make_stand(_off)
	wear(_look)


static func _is_front(holder: Node3D) -> bool:
	return holder.name.begins_with("WheelF")


func _set_wheel(holder: Node3D, style: String, painted: Variant, size: Vector3) -> void:
	var own := holder.get_node("PlayerWheel") as MeshInstance3D
	own.mesh = WheelMeshes.wheel(style)
	own.visible = true
	own.scale = size
	if own.mesh != null:
		own.set_surface_override_material(0, WheelMeshes.rim_paint(style, painted))


# A big wheel needs a tyre with a thinner wall, which grows with it. The others are drawn
# for the wheel of this car.
func _set_tyre(holder: Node3D, style: String, tyre: String, wide: Vector3, banded: bool) -> void:
	var is_big := style in WheelMeshes.BIG
	var size := _measures * Vector3(1.0, 1.0, 0.5)
	if is_big:
		size = Vector3(WheelMeshes.TYRE, WheelMeshes.BIG_RIM - 0.004, WheelMeshes.TYRE_HALF)
	var rubber := holder.get_node("PlayerTyre") as MeshInstance3D
	var sold := TyreMeshes.tyre(tyre, size, not banded)
	rubber.mesh = sold if sold != null else WheelMeshes.tyre(style)
	rubber.visible = true
	rubber.scale = WheelMeshes.fit(style, _measures) * wide if is_big else wide
	if rubber.mesh != null:
		rubber.set_surface_override_material(0, _finish.call("material", TYRE.trim_suffix("_")))
	var band := holder.get_node("PlayerBand") as MeshInstance3D
	band.visible = banded
	band.scale = rubber.scale
	if banded:
		band.mesh = (TyreMeshes.band(size) if sold != null else WheelMeshes.band(style, _measures))


# Shows what the car came with where nothing took its place.
func _leave_factory(holder: Node3D, style: String, wide: Vector3) -> void:
	var is_own := WheelMeshes.wheel(style) != null
	var has_tyre := (holder.get_node("PlayerTyre") as MeshInstance3D).mesh != null
	for part: Node3D in holder.get_children():
		if part.name.begins_with("Player") or part.name.begins_with(DISC):
			continue
		if part.name.begins_with(BACK):
			part.visible = not (is_own and is_cover(holder, part))
			continue
		part.scale = wide
		# What is neither brake nor tyre is the wheel, down to its badge.
		part.visible = not (has_tyre if part.name.begins_with(TYRE) else is_own)


## Whether what is behind the factory wheel reaches so far out that it hides the brake.
static func is_cover(holder: Node3D, part: Node3D) -> bool:
	var mesh := part as MeshInstance3D
	if mesh == null or not part.name.begins_with(BACK):
		return false
	var box := mesh.get_aabb()
	return (box.end.x if _side(holder) > 0.0 else -box.position.x) > BACK_M


# Where the wheel looks along the car: 1 on the right.
static func _side(holder: Node3D) -> float:
	return -1.0 if holder.name.ends_with("L") else 1.0


func _set_brake(holder: Node3D, style: String, is_painted: bool) -> void:
	var front := _is_front(holder)
	var disc := holder.get_node("PlayerDisc") as MeshInstance3D
	disc.mesh = BrakeMeshes.disc(style, front, _measures.y)
	for part: Node3D in holder.get_children():
		if part.name.begins_with(DISC):
			part.visible = disc.mesh == null
	(holder.get_node("PlayerHub") as Node3D).hide()
	if not _calipers.has(holder):
		return
	var caliper: MeshInstance3D = _calipers[holder]
	var factory: Mesh = _factory_calipers[holder]
	var side := _side(holder)
	var at := signf(factory.get_aabb().get_center().z)
	var sold := BrakeMeshes.caliper(style, front, _measures.y, side, at)
	caliper.mesh = sold if sold != null else factory
	for i in caliper.mesh.get_surface_count():
		caliper.set_surface_override_material(i, null)
	if sold == null or is_painted:
		caliper.set_surface_override_material(0, _finish.call("material", "caliper"))


# Only the brake and what the wheel was bolted to.
func _bare(holder: Node3D) -> void:
	for part: GeometryInstance3D in holder.get_children():
		# From this near, with no version for far away.
		part.lod_bias = NEAR
		if part.name.begins_with(BACK):
			part.visible = not is_cover(holder, part)
		elif part.name != "PlayerDisc" and not part.name.begins_with(DISC):
			part.visible = part.name == "PlayerHub"


func _make_stand(holder: Node3D) -> MeshInstance3D:
	var red := Shapes.start()
	var steel := Shapes.start()
	for x: float in [-1.0, 1.0]:
		for z: float in [-1.0, 1.0]:
			Shapes.block(red, Vector3(x * 0.055, 0.012, z * 0.055), Vector3(0.05, 0.024, 0.05))
	Shapes.block(red, Vector3(0.0, 0.034, 0.0), Vector3(0.13, 0.022, 0.13))
	Shapes.block(red, Vector3(0.0, 0.082, 0.0), Vector3(0.07, 0.09, 0.07))
	Shapes.block(
		steel, Vector3(0.0, STAND_TALL * 0.8, 0.0), Vector3(0.036, STAND_TALL * 0.4, 0.036)
	)
	Shapes.block(steel, Vector3(0.0, STAND_TALL, 0.0), Vector3(0.05, 0.02, 0.10))
	var stand := MeshInstance3D.new()
	stand.name = "WheelStand"
	stand.mesh = ArrayMesh.new()
	Shapes.add(stand.mesh, red, Shapes.metal(Color("b3161a"), 0.4, 0.3))
	Shapes.add(stand.mesh, steel, Shapes.metal(Color("8b8f94"), 0.4, 0.8))
	var side := signf(holder.position.x)
	stand.position = holder.position + STAND * Vector3(-side, 0.0, 1.0)
	stand.position.y = holder.position.y - _measures.x
	stand.layers = (holder.get_node("PlayerHub") as MeshInstance3D).layers
	holder.get_parent().add_child(stand)
	return stand
