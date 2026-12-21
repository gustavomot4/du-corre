# Player choices kept between sessions in user://settings.cfg. Screens read and
# change values by key; whoever shows them listens to `changed`. Ids are stable
# because they are what the file stores (docs/padroes.md).
extends RefCounted

signal changed(key: String)

const SPEEDOMETER := "hud/speedometer"
const MAP := "hud/map"
const SIZE := "hud/size"
## Valid ids per key. The first one is the default.
const OPTIONS := {
	SPEEDOMETER: ["cup", "blade", "closing"],
	MAP: ["cup", "blade", "closing"],
	SIZE: ["normal", "large"],
}

static var _shared: RefCounted

var _path: String
var _values := {}


func _init(path := "user://settings.cfg") -> void:
	_path = path
	var file := ConfigFile.new()
	var status := file.load(_path)
	if status != OK and status != ERR_FILE_NOT_FOUND:
		push_warning("settings: could not read %s (%s), using defaults" % [_path, status])
	for key: String in OPTIONS:
		var parts := key.split("/")
		var stored := str(file.get_value(parts[0], parts[1], ""))
		var valid: Array = OPTIONS[key]
		_values[key] = stored if valid.has(stored) else valid[0]


## The instance every scene uses.
static func shared() -> RefCounted:
	if _shared == null:
		_shared = new()
	return _shared


## Replaces the shared instance, so tests never touch the player's file.
static func use(settings: RefCounted) -> void:
	_shared = settings


func value(key: String) -> String:
	return _values[key]


func choose(key: String, id: String) -> bool:
	if not OPTIONS.has(key) or not (OPTIONS[key] as Array).has(id):
		return false
	if _values[key] == id:
		return true
	_values[key] = id
	_save()
	changed.emit(key)
	return true


## Moves to the next or previous option, wrapping around.
func step(key: String, direction: int) -> void:
	var valid: Array = OPTIONS[key]
	choose(key, valid[posmod(valid.find(_values[key]) + direction, valid.size())])


func _save() -> void:
	var file := ConfigFile.new()
	# Keep anything a newer version of the game may have written.
	file.load(_path)
	for key: String in _values:
		var parts := key.split("/")
		file.set_value(parts[0], parts[1], _values[key])
	var status := file.save(_path)
	if status != OK:
		push_warning("settings: could not write %s (%s)" % [_path, status])
