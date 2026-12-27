# The round map of one person: the track as it lies ahead of their car, and everybody else
# in their own colour. Whoever is out of reach waits at the rim, on their side. The same
# cup as the map of the streets, hud/map/street_map.gd, for a track that closes.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const StreetLines := preload("res://hud/map/street_lines.gd")
const POD := preload("res://hud/gauges/pod.gdshader")
const LINES := preload("res://hud/map/street_lines.gdshader")
const RADIUS := 100.0
const RIM := 8.0
const FACE := RADIUS - RIM - 1.0
## Sheet pixels per metre: it reaches some 220 m ahead.
const SCALE := 0.56
const STEP_M := 6.0
const TRACK_M := 22.0
## The car sits below the middle, to see more of what comes.
const CAR := Vector2(0, 34)
const DOT := 9.0

## Everybody on the track: `{at: Node3D, tint: Color, number: int}`.
var racers: Array[Dictionary] = []
## Which of them it follows.
var own := 0

var _looks: Array[ShaderMaterial] = []
var _overlay: Control
var _yaw := 0.0


func _init() -> void:
	size = Vector2.ONE * RADIUS * 2.0
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	# The shader puts the track where the car is this frame, and the dots go with it.
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF


## `track` has `length`, `point_at` and `offset_of`, as circuit_builder.gd.
func trace(track: Node3D) -> void:
	var line := PackedVector2Array()
	var length: float = track.call("length")
	for i in int(length / STEP_M):
		line.append(_flat(track.call("point_at", i * STEP_M)))
	line.append(line[0])
	_pod(false)
	for under: bool in [true, false]:
		var lines := StreetLines.new()
		lines.add(line, TRACK_M)
		var look := ShaderMaterial.new()
		look.shader = LINES
		look.set_shader_parameter("center", _middle() + CAR)
		look.set_shader_parameter("box", Vector4(_middle().x, _middle().y, 0, 0))
		look.set_shader_parameter("radius", FACE)
		look.set_shader_parameter("glass", 1)
		look.set_shader_parameter("scale", SCALE)
		look.set_shader_parameter("border", 4.0 if under else 0.0)
		look.set_shader_parameter("main_color", Vao.NIGHT if under else Color("9fb0c8"))
		var piece := MeshInstance2D.new()
		piece.mesh = lines.build()
		piece.material = look
		# Placed by the shader, so its own bounds say nothing.
		var bounds := Rect2(-1e5, -1e5, 2e5, 2e5)
		RenderingServer.canvas_item_set_custom_rect(piece.get_canvas_item(), true, bounds)
		add_child(piece)
		_looks.append(look)
	_overlay = Vao.layer(self, _paint)
	_pod(true)


func _process(_delta: float) -> void:
	if not is_visible_in_tree() or own >= racers.size():
		return
	var pose := (racers[own]["at"] as Node3D).get_global_transform_interpolated()
	_yaw = atan2(pose.basis.z.x, pose.basis.z.z)
	for look in _looks:
		look.set_shader_parameter("middle", _flat(pose.origin))
		look.set_shader_parameter("yaw", _yaw)
	_overlay.queue_redraw()


## Where a place in the world shows, from the middle of the cup.
func spot_of(place: Vector3) -> Vector2:
	var from := (racers[own]["at"] as Node3D).get_global_transform_interpolated().origin
	var gap := (_flat(place) - _flat(from)).rotated(_yaw) * SCALE
	return (CAR + gap).limit_length(FACE - DOT - 3.0)


## Moves dots that lie on top of each other until they are `least` apart, so that everybody
## shows in a tight pack. `fixed` stays where it is.
static func apart(spots: PackedVector2Array, least: float, fixed := -1) -> PackedVector2Array:
	for _again in 8:
		for i in spots.size():
			for j in i:
				var gap := spots[i] - spots[j]
				if gap.length() >= least:
					continue
				var way := gap.normalized() if gap.length() > 0.5 else Vector2.RIGHT
				var push := way * (least - gap.length())
				var share := 0.5 if fixed != i and fixed != j else (0.0 if fixed == i else 1.0)
				spots[i] += push * share
				spots[j] -= push * (1.0 - share)
	return spots


func _paint(on: Control) -> void:
	if own >= racers.size():
		return
	var spots := PackedVector2Array()
	for racer in racers:
		var car: Node3D = racer["at"]
		spots.append(spot_of(car.get_global_transform_interpolated().origin))
	spots = apart(spots, DOT * 1.9, own)
	for i in range(racers.size() - 1, -1, -1):
		if i != own:
			var at := _middle() + spots[i]
			on.draw_circle(at, DOT + 2.5, Vao.SHADE, true, -1.0, true)
			on.draw_circle(at, DOT, racers[i]["tint"], true, -1.0, true)
	var here := _middle() + CAR
	for grow: float in [18.0, 13.5]:
		var tone: Color = Vao.SHADE if grow > 15.0 else racers[own]["tint"]
		var foot := here + Vector2(0, grow * 0.42)
		for side: float in [-1.0, 1.0]:
			var tail := here + Vector2(side * grow * 0.78, grow * 0.86)
			Vao.fill(on, PackedVector2Array([here + Vector2(0, -grow), tail, foot]), tone)


func _middle() -> Vector2:
	return Vector2.ONE * RADIUS


func _pod(glass: bool) -> void:
	var material := Vao.disc(self, POD, _middle(), RADIUS if glass else RADIUS + 30.0)
	material.set_shader_parameter("radius", RADIUS)
	material.set_shader_parameter("rim", RIM)
	material.set_shader_parameter("glass", glass)


static func _flat(at: Vector3) -> Vector2:
	return Vector2(at.x, at.z)
