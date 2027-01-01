# Player choices kept between sessions in user://settings.cfg. Screens read and
# change values by key; whoever shows them listens to `changed`. Ids are stable
# because they are what the file stores (docs/padroes.md).
extends RefCounted

signal changed(key: String)

const MODE := "game/mode"
const DAMAGE := "game/damage"
const POLICE := "game/police"
## How much work the picture gets (shared/graphics/graphics.gd).
const GRAPHICS := "video/graphics"
## Whether the wet street mirrors the whole city (world/street_mirror.gd).
const REFLECTION := "video/reflection"
## Whether the game takes the whole screen (game_window.gd).
const WINDOW := "video/window"
## Frames per second in the corner of the screen (shared/frame_counter.gd).
const FRAMES := "video/frames"
const SPEEDOMETER := "hud/speedometer"
const MAP := "hud/map"
const SIZE := "hud/size"
## What says how much the police wants the player.
const WANTED := "hud/wanted"
const VOLUME := "sound/volume"
const MUSIC := "sound/music"
## Valid ids per key. The first one is the default, unless DEFAULTS says other.
const OPTIONS := {
	MODE: ["career", "free"],
	DAMAGE: ["full", "looks", "off"],
	POLICE: ["on", "off"],
	GRAPHICS: ["light", "normal", "high", "top"],
	REFLECTION: ["off", "on"],
	WINDOW: ["full", "framed"],
	FRAMES: ["off", "on", "full"],
	SPEEDOMETER: ["cup", "blade", "closing"],
	MAP: ["cup", "blade", "closing"],
	SIZE: ["normal", "large"],
	WANTED: ["skulls", "stars", "sirens"],
	VOLUME: ["0", "20", "40", "60", "80", "100"],
	MUSIC: ["0", "20", "40", "60", "80", "100"],
}
const DEFAULTS := {GRAPHICS: "normal", VOLUME: "80", MUSIC: "60"}
## Scales: stepping past an end stays there instead of wrapping around.
const SCALES := [GRAPHICS, VOLUME, MUSIC]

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
		_values[key] = stored if valid.has(stored) else DEFAULTS.get(key, valid[0])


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


## Moves to the next or previous option. Lists wrap around, scales do not.
func step(key: String, direction: int) -> void:
	var valid: Array = OPTIONS[key]
	var next := valid.find(_values[key]) + direction
	if SCALES.has(key):
		next = clampi(next, 0, valid.size() - 1)
	choose(key, valid[posmod(next, valid.size())])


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
