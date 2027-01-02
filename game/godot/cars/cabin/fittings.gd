# What the workshop sells for the inside and is the same in every car: wheels, knobs and
# seats. They come in one file (art/cars/coachwork/common.cjs), each one at the origin.
# Here too is what the diet takes out of the mesh of a car and what shows up under it.
extends RefCounted

const Models := preload("res://cars/models.gd")
const ID := "common"
const SEAT := "Seat"
const SEATS: PackedStringArray = ["SeatDriver", "SeatMate"]

## The nodes each diet takes out, and the ones that were under them.
const TAKEN := {
	"strip": ["SeatRear", "Carpet", "Headliner"],
	"panels": ["SeatRear", "Carpet", "Headliner", "SeatMate", "DoorCards"],
	"bones": ["SeatRear", "Carpet", "Headliner", "SeatMate", "DoorCards"],
}
const LAID_BARE := {
	"strip": ["BareFloor", "BareRoof"],
	"panels": ["BareFloor", "BareRoof", "DoorPanels"],
	"bones": ["BareFloor", "BareRoof", "DoorPanels", "Cage"],
}


## One of those pieces, or null where its file is not there or does not have it.
static func take(piece: String) -> Node3D:
	if piece.ends_with("_"):
		return null
	var all := Models.bring(Models.paths(ID, "cabin"), false)
	if all == null:
		return null
	var found := all.get_node_or_null(piece) as Node3D
	if found != null:
		all.remove_child(found)
		found.owner = null
		for mesh in found.get_children():
			mesh.owner = null
	all.free()
	return found


## Shows and hides the nodes of `model` as a car on this diet has them.
static func strip(model: Node3D, diet: String) -> void:
	for table: Dictionary in [TAKEN, LAID_BARE]:
		for nodes: Array in table.values():
			for part: String in nodes:
				if model.has_node(part):
					(model.get_node(part) as Node3D).visible = table == TAKEN
	for part: String in TAKEN.get(diet, []):
		if model.has_node(part):
			(model.get_node(part) as Node3D).visible = false
	for part: String in LAID_BARE.get(diet, []):
		if model.has_node(part):
			(model.get_node(part) as Node3D).visible = true
