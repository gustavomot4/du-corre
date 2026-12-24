# The points of interest the player put on the map. They are the player's, not of
# a career, and live in one text file.
extends RefCounted

signal changed

const Kinds := preload("res://hud/map/map_kinds.gd")
const SaveFile := preload("res://shared/save_file.gd")
const FILE := "user://points.json"
const VERSION := 1
const MOST := 60
## Two points closer than this are the same one, m.
const SAME_M := 1.0

static var _shared: RefCounted

## {kind: String, at: Vector2 in world metres, name: String}, in the order they
## were made.
var list: Array[Dictionary] = []

var _path: String


## An empty path keeps nothing, for tests and photographs.
func _init(path := FILE) -> void:
	_path = path
	_read()


## The instance every scene uses.
static func shared() -> RefCounted:
	if _shared == null:
		_shared = new()
	return _shared


## Replaces the shared instance, so tests never touch the player's file.
static func use(points: RefCounted) -> void:
	_shared = points


## False when there is no room for another.
func add(kind: String, at: Vector2, name: String) -> bool:
	if list.size() >= MOST or not Kinds.own().has(kind) or not at.is_finite():
		return false
	remove(at)
	list.append({"kind": kind, "at": at.snapped(Vector2(0.1, 0.1)), "name": name})
	_write()
	return true


func remove(at: Vector2) -> bool:
	for i in list.size():
		if (list[i]["at"] as Vector2).distance_to(at) < SAME_M:
			list.remove_at(i)
			_write()
			return true
	return false


func _read() -> void:
	var text := SaveFile.read(_path)
	if text.is_empty():
		return
	var json := JSON.new()
	var known := json.parse(text) == OK and json.data is Dictionary
	if not known or int((json.data as Dictionary).get("version", 0)) != VERSION:
		SaveFile.set_aside(_path)
		return
	var points: Variant = (json.data as Dictionary).get("points", [])
	if not points is Array:
		return
	for point: Variant in points:
		var good := _read_point(point)
		if not good.is_empty() and list.size() < MOST:
			list.append(good)


# Whoever writes in the file by hand may get a line wrong: only that one goes.
func _read_point(point: Variant) -> Dictionary:
	if not point is Dictionary:
		return {}
	var kind := str(point.get("kind", ""))
	var x: Variant = point.get("x")
	var z: Variant = point.get("z")
	if not Kinds.own().has(kind) or not x is float or not z is float:
		return {}
	return {"kind": kind, "at": Vector2(x, z), "name": str(point.get("name", "")).left(60)}


func _write() -> void:
	var points := []
	for point in list:
		var at: Vector2 = point["at"]
		points.append({"kind": point["kind"], "name": point["name"], "x": at.x, "z": at.y})
	SaveFile.write(_path, JSON.stringify({"version": VERSION, "points": points}, "\t") + "\n")
	changed.emit()
