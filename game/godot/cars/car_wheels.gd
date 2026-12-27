# The wheels a car stands on: the ones it came with or the player's, how wide the ones of
# each axle are and what the tyres have on. It hangs in the four holders that DcCar moves.
extends RefCounted

const WheelMeshes := preload("res://cars/wheel_meshes.gd")

const HOLDERS: PackedStringArray = ["WheelFL", "WheelFR", "WheelRL", "WheelRR"]
## What leaves with the wheel of the factory, by the start of its name.
const FACES: PackedStringArray = ["rim_", "bolt_", "aroLiga_", "aroAco_"]
const TYRE := "pneu_"
## Stays as it is behind a wider wheel.
const BRAKES: PackedStringArray = ["cubo_", "freio_"]
const WHITE_WALL := "white-wall"

var _holders: Array[Node3D] = []
var _finish: RefCounted
var _measures: Vector3
var _on := []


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
		for own: String in ["PlayerWheel", "PlayerTyre", "PlayerBand"]:
			var mesh := MeshInstance3D.new()
			mesh.name = own
			# They are drawn for the right side.
			mesh.rotation.y = PI if name.ends_with("L") else 0.0
			holder.add_child(mesh)


## Puts on the wheels of a `DcGarage.look()`.
func wear(look: Dictionary) -> void:
	var styles: Dictionary = look.get("styles", {})
	var style: String = styles.get("wheels", "")
	var painted: Variant = (look.get("tints", {}) as Dictionary).get("wheels")
	var widths: Vector2 = look.get("wheel_widths", Vector2.ONE)
	var banded: bool = styles.get("fitment", "") == WHITE_WALL
	var asked := [style, painted, widths, banded]
	if asked == _on:
		return
	_on = asked
	var fit := WheelMeshes.fit(style, _measures)
	for holder in _holders:
		var wide := Vector3(widths.x if holder.name.begins_with("WheelF") else widths.y, 1.0, 1.0)
		_set_wheel(holder, style, painted, fit * wide)
		_leave_factory(holder, style, wide)
		var band := holder.get_node("PlayerBand") as MeshInstance3D
		band.mesh = WheelMeshes.band(style, _measures) if banded else null
		band.scale = fit * wide if style in WheelMeshes.BIG else wide


func _set_wheel(holder: Node3D, style: String, painted: Variant, size: Vector3) -> void:
	var own := holder.get_node("PlayerWheel") as MeshInstance3D
	own.mesh = WheelMeshes.wheel(style)
	own.scale = size
	if own.mesh != null:
		own.set_surface_override_material(0, WheelMeshes.rim_paint(style, painted))
	var rubber := holder.get_node("PlayerTyre") as MeshInstance3D
	rubber.mesh = WheelMeshes.tyre(style)
	rubber.scale = size
	if rubber.mesh != null:
		rubber.set_surface_override_material(0, _finish.call("material", TYRE.trim_suffix("_")))


# Shows what the car came with where nothing took its place.
func _leave_factory(holder: Node3D, style: String, wide: Vector3) -> void:
	var is_own := WheelMeshes.wheel(style) != null
	var has_tyre := WheelMeshes.tyre(style) != null
	for part: Node3D in holder.get_children():
		var starts := func(prefix: String) -> bool: return part.name.begins_with(prefix)
		if part.name.begins_with("Player") or Array(BRAKES).any(starts):
			continue
		part.scale = wide
		if Array(FACES).any(starts):
			part.visible = not is_own
		elif part.name.begins_with(TYRE):
			part.visible = not has_tyre
