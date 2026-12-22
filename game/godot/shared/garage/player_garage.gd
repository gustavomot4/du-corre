# The player's garage: one DcGarage for the whole game, kept in
# user://garage.toml. Every rule lives in Rust (dc-tuning); this only opens and
# saves the file.
extends RefCounted

signal changed

const FILE := "user://garage.toml"

static var _shared: RefCounted

## The DcGarage, or null when the extension is missing.
var garage: RefCounted

var _path: String
var _opening := true


## An empty path keeps everything in memory.
func _init(path := FILE) -> void:
	_path = path
	if not ClassDB.class_exists("DcGarage"):
		return
	garage = ClassDB.instantiate("DcGarage")
	garage.connect("changed", _on_changed)
	if not _path.is_empty() and FileAccess.file_exists(_path):
		if not bool(garage.call("restore", FileAccess.get_file_as_string(_path))):
			_set_aside()
	_opening = false


## The instance every scene uses.
static func shared() -> RefCounted:
	if _shared == null:
		_shared = new()
	return _shared


## Replaces the shared instance. Tests pass one without a file, so they drive
## the car as it left the factory and never touch the player's.
static func use(other: RefCounted) -> void:
	_shared = other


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
		_save()
	changed.emit()


func _save() -> void:
	if _path.is_empty():
		return
	var file := FileAccess.open(_path, FileAccess.WRITE)
	if file == null:
		push_warning("garage: could not write %s" % _path)
		return
	file.store_string(garage.call("saved"))


# A file this version cannot read may still matter to the player.
func _set_aside() -> void:
	var kept := _path + ".old"
	DirAccess.copy_absolute(
		ProjectSettings.globalize_path(_path), ProjectSettings.globalize_path(kept)
	)
	push_warning("garage: %s could not be read; kept as %s" % [_path, kept])
