# The whole track from above with everybody on it, each in their colour, for the quarter of
# the window that three people leave free.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const RaceMap := preload("res://party/race_map.gd")
const STEP_M := 8.0

## The shape of the track and who is on it: `{at: Node3D, tint: Color, number: int}`.
var racers: Array[Dictionary] = []

var _line := PackedVector2Array()
var _box := Rect2()


func _init() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE


## `track` has `length` and `point_at`, as circuit_builder.gd.
func trace(track: Node3D) -> void:
	_line.clear()
	var length: float = track.call("length")
	for i in int(length / STEP_M):
		_line.append(_flat(track.call("point_at", i * STEP_M)))
	_line.append(_line[0])
	_box = Rect2(_line[0], Vector2.ZERO)
	for point in _line:
		_box = _box.expand(point)


## Where it goes in the window.
func settle(area: Rect2) -> void:
	position = area.position
	size = area.size


func _process(_delta: float) -> void:
	if is_visible_in_tree():
		queue_redraw()


static func _flat(at: Vector3) -> Vector2:
	return Vector2(at.x, at.z)


func _draw() -> void:
	if _line.is_empty():
		return
	var small := minf(size.x, size.y)
	var room := small * 0.84
	var share := room / maxf(_box.size.length() * 0.78, 1.0)
	var way := PackedVector2Array()
	for point in _line:
		way.append(_place(point, share))
	draw_polyline(way, Color(Vao.SHADE, 0.9), small * 0.045, true)
	draw_polyline(way, Vao.BESIDE, small * 0.02, true)
	var dot := small * 0.024
	var spots := PackedVector2Array()
	for racer in racers:
		spots.append(_place(_flat((racer["at"] as Node3D).global_position), share))
	spots = RaceMap.apart(spots, dot * 1.9)
	for i in range(racers.size() - 1, -1, -1):
		draw_circle(spots[i], dot * 1.4, Vao.SHADE, true, -1.0, true)
		draw_circle(spots[i], dot, racers[i]["tint"], true, -1.0, true)


func _place(point: Vector2, share: float) -> Vector2:
	return size * 0.5 + (point - _box.get_center()) * share
