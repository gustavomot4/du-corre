# Bumpers, skirts, flares, bonnets, wings, roof and trunk parts of the workshop, as
# art/cars/hatch-v3/kit.cjs draws them over the body of each car. The mesh is generator
# output, outside git: without it the car keeps the body it left the factory with.
extends RefCounted

const Models := preload("res://cars/models.gd")
const Kept := preload("res://shared/kept.gd")
const SLOTS: PackedStringArray = [
	"front", "rear", "skirts", "flares", "hood", "wing", "roof", "trunk", "louver"
]

## By car, the meshes of each part.
static var _pieces := Kept.new()


## The meshes of a part of a car, one per material, or an empty list if there is none.
## The material each one was drawn for is on its first surface.
static func pieces(car: String, slot: String, style: String) -> Array:
	return _of(car).get("%s_%s" % [slot, style], [])


static func is_there(car: String) -> bool:
	return not _of(car).is_empty()


static func _of(car: String) -> Dictionary:
	return _pieces.take(car, _read.bind(car))


static func _read(car: String) -> Dictionary:
	var found := {}
	var model := Models.bring(Models.paths(car, "kit"))
	if model == null:
		return found
	for group in model.get_children():
		var meshes := []
		for part: MeshInstance3D in group.find_children("*", "MeshInstance3D", true, false):
			meshes.append(part.mesh)
		found[str(group.name)] = meshes
	model.free()
	return found
