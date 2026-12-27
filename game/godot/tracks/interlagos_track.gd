# The track of Interlagos as a race wants it: the same questions as circuit_builder.gd,
# answered from `race.json`, which tools/osm-import writes beside the map (see
# src/autodrome/race.rs). It draws nothing: the asphalt is in the blocks of the map.
extends Node3D

const FILE := "race.json"
## The bots keep this far from the edge, to have room for each other, m.
const ROOM_M := 3.6

## Folder of the map, as in DcWorld.
@export var folder := "res://../../generated/world/interlagos"

## Centre line, closed, from the start of the measure.
var curve := Curve3D.new()
## The file as it is: line, grid, sectors, pit and corners.
var facts := {}

var _along := PackedFloat32Array()


func _ready() -> void:
	read()


## False when the map was not made.
func read() -> bool:
	if not facts.is_empty():
		return true
	var path := ProjectSettings.globalize_path(folder).path_join(FILE)
	if not FileAccess.file_exists(path):
		return false
	facts = JSON.parse_string(FileAccess.get_file_as_string(path))
	curve.bake_interval = 2.0
	var line: Array = facts["line"]
	var so_far := 0.0
	for i in line.size() + 1:
		var here := _middle(i)
		curve.add_point(here)
		_along.append(so_far)
		so_far += here.distance_to(_middle(i + 1))
	if has_node("StartLine"):
		var at := point_at(from_measure(facts["start"]))
		($StartLine as Node3D).global_position = at
	return true


## Distance along the centre line nearest to a point in global coordinates.
func offset_of(global_point: Vector3) -> float:
	return curve.get_closest_offset(to_local(global_point))


## Centre line point at a distance along the track, wrapped, global.
func point_at(offset: float) -> Vector3:
	return to_global(curve.sample_baked(fposmod(offset, curve.get_baked_length())))


## Where cars go one after the other, global, in driving order, for
## `DcCar.follow_route`: the line of the racing drivers, away from the edges.
func route_points() -> PackedVector3Array:
	return _line(ROOM_M)


## The line of the racing drivers as it was measured.
func racing_points() -> PackedVector3Array:
	return _line(0.0)


func map_streets() -> Array:
	var points := PackedVector2Array()
	for row: Array in facts["line"]:
		points.append(Vector2(row[0], row[2]))
	var pit := PackedVector2Array()
	for row: Array in facts["pit"]["lane"]:
		pit.append(Vector2(row[0], row[2]))
	return [
		{"points": points, "width": 14.0, "main": true, "closed": true},
		{"points": pit, "width": 7.0, "main": false, "closed": false},
	]


func map_blocks() -> Array:
	return []


func length() -> float:
	return curve.get_baked_length()


## Shape of the track seen from above, m.
func outline() -> PackedVector2Array:
	read()
	var points := PackedVector2Array()
	var line: Array = facts.get("line", [])
	for i in range(0, line.size(), 3):
		points.append(Vector2(line[i][0], line[i][2]))
	if not points.is_empty():
		points.append(points[0])
	return points


## Places of the starting grid, the pole first, on the ground.
func grid() -> Array[Transform3D]:
	return _places(facts["grid"])


## Where each team stops in the pits.
func pit_boxes() -> Array[Transform3D]:
	return _places(facts["pit"]["boxes"])


## The lane of the pits, from the entry to the exit.
func pit_points() -> PackedVector3Array:
	var points := PackedVector3Array()
	for row: Array in facts["pit"]["lane"]:
		points.append(to_global(Vector3(row[0], row[1], row[2])))
	return points


## Distances where the three parts of the lap end: the last one is the finish.
func sectors() -> PackedFloat32Array:
	var ends := PackedFloat32Array()
	for at: float in facts["sectors"]:
		ends.append(from_measure(at))
	ends.append(from_measure(facts["finish"]))
	return ends


## Half of the road at a distance along it, m.
func half_width(offset: float) -> float:
	var line: Array = facts["line"]
	return line[_row(offset)][3]


## The name of the corner or straight at a distance along the track.
func place_name(offset: float) -> String:
	var found := ""
	var best := INF
	for corner: Dictionary in facts["corners"]:
		var behind := fposmod(offset - from_measure(corner["at"]) + 40.0, length())
		if behind < best:
			best = behind
			found = corner["name"]
	return found


## From the distances of the file, measured flat, to those of the curve.
func from_measure(flat: float) -> float:
	return flat / float(facts["length"]) * curve.get_baked_length()


func _middle(i: int) -> Vector3:
	var line: Array = facts["line"]
	var row: Array = line[i % line.size()]
	return Vector3(row[0], row[1], row[2])


func _row(offset: float) -> int:
	var at := fposmod(offset, curve.get_baked_length())
	return clampi(_along.bsearch(at) - 1, 0, (facts["line"] as Array).size() - 1)


func _line(room: float) -> PackedVector3Array:
	var points := PackedVector3Array()
	var count := (facts["line"] as Array).size()
	for i in count:
		var row: Array = facts["line"][i]
		var way := (_middle(i + 1) - _middle(i + count - 1)).normalized()
		var right := way.cross(Vector3.UP).normalized()
		var most := maxf(float(row[3]) - room, 0.0)
		var aside := clampf(row[4], -most, most)
		var down := Vector3.DOWN * float(row[5]) * aside
		points.append(to_global(_middle(i) + right * aside + down))
	return points


func _places(rows: Array) -> Array[Transform3D]:
	var places: Array[Transform3D] = []
	for row: Array in rows:
		var turn := Basis(Vector3.UP, row[3])
		places.append(global_transform * Transform3D(turn, Vector3(row[0], row[1], row[2])))
	return places
