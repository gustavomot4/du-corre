# The career being played: one DcCareer and the car that goes with it, kept
# together in user://career.toml. Every rule lives in Rust (dc-career); this only
# opens and saves the file. In the free mode there is no career, and the car is
# the one of player_garage.gd's own file.
extends RefCounted

const GameSettings := preload("res://shared/settings/game_settings.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const SaveFile := preload("res://shared/save_file.gd")

## Tests point this at a file of their own.
static var file := "user://career.toml"
static var _active: RefCounted

## The DcCareer.
var life: RefCounted
## The PlayerGarage with the career's car.
var store: RefCounted

var _path: String
var _opening := true


func _init(path: String) -> void:
	_path = path
	life = ClassDB.instantiate("DcCareer")
	store = PlayerGarage.new("")
	var text := SaveFile.read(_path)
	if not text.is_empty() and not bool(life.call("restore", text, store.get("garage"))):
		SaveFile.set_aside(_path)
	life.connect("changed", _save)
	store.connect("changed", _save)
	_opening = false


## The career under way, or null in the free mode.
static func active() -> RefCounted:
	return _active


## Opens or leaves the career, as the player's settings say, and hands every
## scene the right car.
static func follow_settings() -> void:
	var wanted: bool = GameSettings.shared().call("value", GameSettings.MODE) == "career"
	if wanted == (_active != null) or not ClassDB.class_exists("DcCareer"):
		return
	_active = new(file) if wanted else null
	PlayerGarage.use(_active.get("store") if wanted else null)


## How the player stands with a car, as in DcCareer.car(). In the free mode all of them
## are at hand.
static func stand_with(garage: RefCounted, car: String) -> Dictionary:
	if _active == null:
		return {"owned": true, "cents": 0, "swap": false, "yard_cents": 0}
	return (_active.get("life") as RefCounted).call("car", garage, car)


## Puts the player in this car, paying for it or for the yard. Returns how many cents
## were missing, and then nothing changed.
static func take_car(garage: RefCounted, car: String) -> int:
	var before := str(garage.call("driving"))
	if car == before:
		return 0
	var swap: bool = stand_with(garage, car)["swap"]
	if _active != null:
		var missing: int = (_active.get("life") as RefCounted).call("take_car", garage, car)
		if missing > 0:
			return missing
	garage.call("drive", car)
	if swap:
		garage.call("forget", before)
	return 0


## Forgets what is open without touching the file. For tests.
static func close() -> void:
	_active = null


func _save() -> void:
	if not _opening:
		SaveFile.write(_path, life.call("saved", store.get("garage")))
