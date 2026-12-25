# Bumpers, skirts, flares, bonnets, wings and roof parts of the workshop, as
# art/cars/hatch-v3/kit.cjs draws them over the body. The mesh is generator
# output, outside git: without it the car keeps the body it left the factory with.
extends RefCounted

const SLOTS: PackedStringArray = ["front", "rear", "skirts", "flares", "hood", "wing", "roof"]
## Looked up in order, like CarModel.MODEL_PATHS.
const PATHS: PackedStringArray = [
	"res://../../generated/lab/hatch-kit.glb",
	"res://../../lab/hatch-kit.glb",
]

static var _pieces := {}
static var _read := false


## The meshes of a part, one per material, or an empty list if there is none. The
## material each one was drawn for is on its first surface.
static func pieces(slot: String, style: String) -> Array:
	if not _read:
		_read_file()
	return _pieces.get("%s_%s" % [slot, style], [])


static func is_there() -> bool:
	if not _read:
		_read_file()
	return not _pieces.is_empty()


static func _read_file() -> void:
	_read = true
	var model := (load("res://cars/car_model.gd") as GDScript).call("read_model", PATHS) as Node3D
	if model == null:
		return
	for group in model.get_children():
		var found := []
		for part: MeshInstance3D in group.find_children("*", "MeshInstance3D", true, false):
			found.append(part.mesh)
		_pieces[str(group.name)] = found
	model.free()
