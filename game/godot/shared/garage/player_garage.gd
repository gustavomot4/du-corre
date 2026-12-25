# The player's garage: one DcGarage for the whole game, kept in
# user://garage.toml. Every rule lives in Rust (dc-tuning); this only opens and
# saves the file.
extends RefCounted

signal changed

const SaveFile := preload("res://shared/save_file.gd")

## The player's own file. Tests keep it empty, so that nothing they do reaches it.
static var file := "user://garage.toml"
static var _shared: RefCounted

## The DcGarage, or null when the extension is missing.
var garage: RefCounted

var _path: String
var _opening := true


## An empty path keeps everything in memory.
func _init(path: String) -> void:
	_path = path
	if not ClassDB.class_exists("DcGarage"):
		return
	garage = ClassDB.instantiate("DcGarage")
	garage.connect("changed", _on_changed)
	var text := SaveFile.read(_path)
	if not text.is_empty() and not bool(garage.call("restore", text)):
		SaveFile.set_aside(_path)
	_opening = false


## The instance every scene uses.
static func shared() -> RefCounted:
	if _shared == null:
		_shared = new(file)
	return _shared


## Replaces the shared instance, or goes back to the player's own file with
## null. Tests pass one without a file, so they drive the car as it left the
## factory and never touch the player's.
static func use(other: RefCounted) -> void:
	_shared = other


## A garage with somebody else's car: `car`, `parts`, `paint` and `tints` of a rival.
static func of(owner: Dictionary) -> RefCounted:
	var other := ClassDB.instantiate(&"DcGarage") as RefCounted
	other.call("drive", owner["car"])
	for part: String in owner["parts"]:
		other.call("install", part.get_slice("/", 0), part)
	other.call("set_paint", owner["paint"])
	var tints: Dictionary = owner["tints"]
	for key: String in tints:
		other.call("set_tint", key, tints[key])
	return other


## Puts the player's parts and paint on a parked car.
func dress(car: Node) -> void:
	if garage == null or not car.has_method("wear"):
		return
	car.call("wear", garage)
	var body := car.get_node_or_null("Body")
	if body != null and body.has_method("dress"):
		body.call("dress", garage.call("look"))


func _on_changed() -> void:
	if not _opening:
		SaveFile.write(_path, garage.call("saved"))
	changed.emit()
