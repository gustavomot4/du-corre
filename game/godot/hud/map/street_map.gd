# Minimap in three looks: a cup pod, the slanted Lâmina box, or streets laid
# on the ground. Shows only streets the current track really has.
extends Control

const SideWork := preload("res://shared/side_work.gd")
const Vao := preload("res://shared/ui/vao.gd")
const StreetMesh := preload("res://hud/map/street_mesh.gd")
const StreetLines := preload("res://hud/map/street_lines.gd")
const StreetNames := preload("res://hud/map/street_names.gd")
const Kinds := preload("res://hud/map/map_kinds.gd")
const STREETS := preload("res://hud/map/streets.gdshader")
const LINES := preload("res://hud/map/street_lines.gdshader")
const POD := preload("res://hud/gauges/pod.gdshader")
const POD_CENTER := Vector2(264, 858)
const POD_RADIUS := 168.0
const POD_RIM := 14.0
const BOX_ORIGIN := Vector2(146, 996)
const BOX_SIZE := Vector2(330, 236)
const WAY_WIDTH_M := 9.0
const WAY_END_M := 11.0
const OWN_WIDTH_M := 7.0
## Half the size of a mark, frame pixels, and how far from the edge it stays.
const CHIP := 21.0
const CHIP_EDGE := 26.0
## Frame pixels per metre, as in streets.gdshader.
const SCALE := 1.4
const GROUND_CAR := Vector2(296, 912)
## Police cars: size on the map, m, and how far from the player one can be drawn;
## further away those that chase wait at the edge.
const DOT_M := 11.0
const ROUND_DOT_M := 8.0
const DOT_REACH_M := 92.0
## What one of them sees, as drawn: reach, m, and half the angle, rad.
const LOOKOUT := Vector2(66.0, 0.62)
const RED := Color("ff1136")
const BLUE := Color("176aff")
## Flashes per second of who is after the player, and of the edge of the map.
const BEAT_HZ := 1.9
const RING_M := 6.0
const RING_STEPS := 48
const GATE_M := 13.0
const ESCAPE_WIDTH_M := 7.0
## A closed street: how thick its bar is and how far it sticks out, m.
const BAR_M := Vector2(7.0, 3.0)
## The name shows while the car is on the street or just beside it.
const NAME_REACH_M := 5.0
## The street is looked up this often, and a new one has to last this long: a
## crossing is not a change of street, s.
const NAME_EVERY_S := 0.08
const NAME_HOLD_S := 0.4
const NAME_SIZE := 33
## Room for one line of name inside the cup, frame pixels.
const NAME_ROOM := 214.0
## The least a street measures here, frame pixels: main and side.
const LEAST := Vector2(9.0, 6.0)
## A mark comes in and goes away over these last pixels before the edge.
const CHIP_FADE := 22.0


## The streets as lines, and with their real width for who asks for that. Drawn on another
## thread, and good even if the map is gone by then.
class Sheet:
	extends RefCounted
	var lines: Mesh
	var whole: Mesh


var style := "cup"
## Frame pixels to rise so the gauge below stays clear.
var lift := 0.0

## Finds the street's name when the map is too big to search from here.
var finder := Callable()

var _streets: Array = []
var _roads: MeshInstance2D
var _material: ShaderMaterial
## The streets themselves, when they are lines; null when they are a mesh of
## their own look, as laid on the ground.
var _line_look: ShaderMaterial
## The mesh for `streets_mesh`, made in another thread: it is long work for
## something that is looked at only when the pager opens.
var _sheet: Sheet
var _drawing: SideWork.Work
var _way: MeshInstance2D
var _way_material: ShaderMaterial
## The way the player traced on the big map.
var _own: MeshInstance2D
## Marks of the big map around here, each painted once and then only moved.
var _points: Array[Dictionary] = []
var _chips: Array[Control] = []
var _overlay: Control
var _name := ""
## The street that wants to be the next name, for how long, and when it was
## looked for last.
var _next_name := ""
var _next_age := 0.0
var _name_age := INF
var _police: Array[Node3D] = []
## Patrols that are not after the player: places and headings, m.
var _rounds := PackedVector2Array()
var _round_ways := PackedVector2Array()
var _dots: Array[MeshInstance2D] = []
var _round_dots: Array[MeshInstance2D] = []
## The circle where they are looking: its area and its edge.
var _area: MeshInstance2D
var _ring: MeshInstance2D
var _ring_radius := 0.0
## The way out of there, the streets that are free and the ones that are not.
var _escape: MeshInstance2D
var _gates: MeshInstance2D
var _watched: MeshInstance2D
## Streets they closed with cars.
var _closed: MeshInstance2D
var _shown_bars := PackedVector2Array()
var _shown_ways := [PackedVector2Array(), PackedVector2Array(), PackedVector2Array()]
var _alarm: Control
var _alarmed := false
var _clock := 0.0


func setup(id: String, streets: Array, blocks: Array, raise: float) -> void:
	_drawing = null
	style = id
	lift = raise
	# The shader puts the streets where the car is this frame, and the marks have
	# to be there with them.
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	_streets = streets
	for child in get_children():
		child.queue_free()
	if style == "cup":
		_add_pod(false)
	else:
		Vao.layer(self, _paint_back)
	_material = ShaderMaterial.new()
	_material.shader = STREETS
	_apply_look()
	_roads = MeshInstance2D.new()
	_line_look = null
	if style in ["cup", "blade"] and blocks.is_empty():
		_line_look = _look_of_lines()
		_roads.material = _line_look
		_sheet = Sheet.new()
		_drawing = SideWork.begin(_draw_sheet.bind(_sheet, streets, blocks))
	else:
		_roads.mesh = StreetMesh.build(streets, blocks)
		_roads.material = _material
	add_child(_roads)
	_way_material = _material.duplicate()
	_way = MeshInstance2D.new()
	_way.material = _way_material
	add_child(_way)
	_dots.clear()
	_round_dots.clear()
	_police.clear()
	_rounds.clear()
	_ring_radius = 0.0
	_shown_ways = [PackedVector2Array(), PackedVector2Array(), PackedVector2Array()]
	_shown_bars.clear()
	# The last one added lies at the bottom.
	_closed = _add_mark(Vao.DANGER)
	_watched = _add_mark(Vao.DANGER)
	_gates = _add_mark(Vao.FREE)
	_escape = _add_mark(Vao.FREE)
	_ring = _add_mark(Color(RED, 0.85))
	_area = _add_mark(Color(RED, 0.17))
	_own = _add_mark(Vao.OWN)
	_points.clear()
	_chips.clear()
	# The meshes are placed by their shader, so their own bounds say nothing.
	for piece: MeshInstance2D in [_roads, _way]:
		_never_cull(piece)
	_overlay = Vao.layer(self, _paint_overlay)
	if style == "cup":
		_add_pod(true)
	_alarm = Vao.layer(self, _paint_alarm)
	_alarm.visible = false


## Draws a way over the streets, in world metres, or none without points.
func show_way(points: PackedVector2Array, color: Color) -> void:
	_way.visible = points.size() > 1
	if _way.visible:
		_way.mesh = StreetMesh.build_way(points, WAY_WIDTH_M, WAY_END_M)
		_way_material.set_shader_parameter("main_color", color)


## The same for the way the player traced, under everything else.
func show_own_way(points: PackedVector2Array) -> void:
	_own.visible = points.size() > 1
	if _own.visible:
		_own.mesh = StreetMesh.build_way(points, OWN_WIDTH_M, OWN_WIDTH_M)


## Marks, `{kind, at}` in world metres. Those that call the player wait at the
## edge when they are further away.
func show_points(points: Array[Dictionary]) -> void:
	if points == _points:
		return
	_points = points
	while _chips.size() < points.size():
		var chip := Control.new()
		chip.mouse_filter = Control.MOUSE_FILTER_IGNORE
		chip.draw.connect(_paint_chip.bind(chip))
		add_child(chip)
		move_child(chip, _overlay.get_index())
		_chips.append(chip)
	for i in _chips.size():
		_chips[i].visible = false
		if i < points.size():
			_chips[i].set_meta("kind", points[i]["kind"])
			_chips[i].queue_redraw()


func _paint_chip(chip: Control) -> void:
	Kinds.paint(chip, chip.get_meta("kind"), Vector2.ZERO, CHIP)


func _place_chips(at: Vector2, yaw: float) -> void:
	for i in mini(_chips.size(), _points.size()):
		var gap := ((_points[i]["at"] as Vector2) - at).rotated(yaw)
		var waits: bool = Kinds.KINDS[_points[i]["kind"]]["rank"] >= Kinds.CALLS
		var place := _on_map(gap, waits)
		_chips[i].visible = place.z > 0.0
		if _chips[i].visible:
			_chips[i].position = Vector2(place.x, place.y)
			_chips[i].modulate.a = minf(place.z / CHIP_FADE, 1.0)


# Where something `gap` metres from the car shows and, in z, how many pixels it
# is from the edge: nothing or less is outside. What waits is never outside.
func _on_map(gap: Vector2, waits: bool) -> Vector3:
	var car := _car_at()
	match style:
		"cup":
			var pod := POD_CENTER - Vector2(0, lift)
			var room := POD_RADIUS - POD_RIM - CHIP_EDGE
			var from := car + gap * SCALE - pod
			var inside := CHIP_FADE if waits else room - from.length()
			var at := pod + from.limit_length(room)
			return Vector3(at.x, at.y, inside)
		"blade":
			var foot := BOX_ORIGIN - Vector2(0, lift)
			var up := Vector2(car + gap * SCALE) - foot
			up.x += up.y * Vao.SLANT
			var room := Rect2(0, -BOX_SIZE.y, BOX_SIZE.x, BOX_SIZE.y).grow(-CHIP_EDGE)
			var gaps := (up - room.position).min(room.end - up)
			var inside := CHIP_FADE if waits else minf(gaps.x, gaps.y)
			up = up.clamp(room.position, room.end)
			var at := foot + up - Vector2(up.y * Vao.SLANT, 0)
			return Vector3(at.x, at.y, inside)
	# Laid on the ground, as the shader does it.
	var depth := maxf(130.0 - gap.y, 20.0)
	var flat := Vector2(gap.x * 250.0 / depth, -215.0 * (1.0 - 130.0 / depth))
	var reach := (flat + Vector2(0, 56)) / Vector2(200, 112)
	var inside := CHIP_FADE if waits else (0.9 - reach.length()) * 112.0
	if reach.length() > 0.9:
		flat = reach.normalized() * 0.9 * Vector2(200, 112) - Vector2(0, 56)
	return Vector3(car.x + flat.x, car.y + flat.y, inside)


## The cars after the player, and `status` as DcPolice tells it: who else is on
## patrol and, during a search, where they are looking and the ways out.
func show_police(cars: Array, status: Dictionary) -> void:
	_police.assign(cars)
	_rounds = status.get("rounds", PackedVector2Array())
	_round_ways = status.get("round_ways", PackedVector2Array())
	_alarmed = status.get("phase", "calm") != "calm"
	_grow(_dots, cars.size(), DOT_M)
	_grow(_round_dots, _rounds.size(), ROUND_DOT_M)
	for dot in _round_dots:
		_tint(dot, BLUE.lightened(0.25))
	var searching: bool = status.get("phase", "calm") == "search"
	var spot: Vector3 = status.get("center", Vector3.ZERO)
	var center := Vector2(spot.x, spot.z)
	_circle(center, float(status["radius"]) if searching else 0.0)
	var none := PackedVector2Array()
	var way: PackedVector2Array = status.get("way_out", none)
	if way != _shown_ways[0]:
		_shown_ways[0] = way
		_escape.visible = way.size() > 1
		if _escape.visible:
			_escape.mesh = StreetMesh.build_way(way, ESCAPE_WIDTH_M, 0.1)
	var bars: PackedVector2Array = status.get("closed", none)
	if bars != _shown_bars:
		_shown_bars = bars.duplicate()
		_closed.visible = not bars.is_empty()
		if _closed.visible:
			_closed.mesh = StreetMesh.build_bars(bars, BAR_M.x, BAR_M.y)
	for i in 2:
		var gates: PackedVector2Array = status.get("gates" if i == 0 else "watched", none)
		var mark := _gates if i == 0 else _watched
		if gates == _shown_ways[i + 1]:
			continue
		_shown_ways[i + 1] = gates
		mark.visible = not gates.is_empty()
		if mark.visible:
			mark.mesh = StreetMesh.build_gates(gates, center, GATE_M * (1.0 if i == 0 else 0.7))


func _circle(center: Vector2, radius: float) -> void:
	_ring.visible = radius > 0.0
	_area.visible = _ring.visible
	if not _ring.visible or absf(radius - _ring_radius) < 1.0:
		return
	_ring_radius = radius
	var line := PackedVector2Array()
	for i in RING_STEPS + 1:
		line.append(Vector2.from_angle(TAU * i / RING_STEPS) * radius)
	_ring.mesh = StreetMesh.build_way(line, RING_M, RING_M * 0.5)
	_area.mesh = StreetMesh.build_disc(radius)
	for piece: MeshInstance2D in [_ring, _area]:
		(piece.material as ShaderMaterial).set_shader_parameter("mark_at", center)


func _grow(dots: Array[MeshInstance2D], count: int, size: float) -> void:
	while dots.size() < count:
		var dot := _add_mark(Vao.DANGER)
		dot.mesh = StreetMesh.build_lookout(LOOKOUT.x, LOOKOUT.y, size)
		dots.append(dot)


func _tint(mark: MeshInstance2D, color: Color) -> void:
	(mark.material as ShaderMaterial).set_shader_parameter("main_color", color)


func _add_mark(color: Color) -> MeshInstance2D:
	var mark := MeshInstance2D.new()
	mark.material = _material.duplicate()
	(mark.material as ShaderMaterial).set_shader_parameter("main_color", color)
	mark.visible = false
	add_child(mark)
	# Under the arrow of the player and the glass.
	move_child(mark, _way.get_index() + 1)
	_never_cull(mark)
	return mark


func _never_cull(piece: MeshInstance2D) -> void:
	RenderingServer.canvas_item_set_custom_rect(
		piece.get_canvas_item(), true, Rect2(Vector2.ZERO, Vao.FRAME)
	)


## The streets for other sheets drawn with streets.gdshader.
func streets_mesh() -> Mesh:
	if _line_look == null:
		return _roads.mesh
	if _drawing != null:
		SideWork.wait(_drawing)
		_hang_sheet()
	return _sheet.whole


# A callable does not keep its object, but it keeps what is bound to it.
static func _draw_sheet(sheet: Sheet, streets: Array, blocks: Array) -> void:
	var thin := StreetLines.new()
	thin.add_streets(streets)
	sheet.lines = thin.build()
	sheet.whole = StreetMesh.build(streets, blocks)


# Whoever is thrown away before its streets are drawn does not wait for them.
func _hang_sheet() -> void:
	if _drawing != null and _drawing.is_done():
		_drawing = null
		_roads.mesh = _sheet.lines


func follow(car: Node3D) -> void:
	if _material == null:
		return
	_hang_sheet()
	var pose := car.get_global_transform_interpolated()
	var at := Vector2(pose.origin.x, pose.origin.z)
	var ahead := -pose.basis.z
	var yaw := atan2(-ahead.x, -ahead.z)
	_material.set_shader_parameter("car", at)
	_material.set_shader_parameter("yaw", yaw)
	if _line_look != null:
		_line_look.set_shader_parameter("middle", at)
		_line_look.set_shader_parameter("yaw", yaw)
	for piece: MeshInstance2D in [_way, _own, _ring, _area, _escape, _gates, _watched, _closed]:
		if piece.visible:
			var material := piece.material as ShaderMaterial
			material.set_shader_parameter("car", at)
			material.set_shader_parameter("yaw", yaw)
	_place_chips(at, yaw)
	var delta := get_process_delta_time()
	_clock += delta
	var flash := fposmod(_clock * BEAT_HZ, 1.0) < 0.5
	for i in _dots.size():
		_dots[i].visible = i < _police.size() and is_instance_valid(_police[i])
		if _dots[i].visible:
			var place := _police[i].get_global_transform_interpolated()
			var gap := (Vector2(place.origin.x, place.origin.z) - at).limit_length(DOT_REACH_M)
			_put(_dots[i], gap, Vector2(-place.basis.z.x, -place.basis.z.z), yaw)
			_tint(_dots[i], RED if flash == (i % 2 == 0) else BLUE)
	for i in _round_dots.size():
		_round_dots[i].visible = i < _rounds.size()
		if _round_dots[i].visible:
			_put(_round_dots[i], _rounds[i] - at, _round_ways[i], yaw)
	_alarm.visible = _alarmed
	if _alarmed:
		_alarm.queue_redraw()
	_follow_name(at, delta)


# Changes the name once the car has really changed street.
func _follow_name(at: Vector2, delta: float) -> void:
	_name_age += delta
	if _name_age < NAME_EVERY_S:
		return
	var street := street_at(at)
	if street == _name or street != _next_name:
		_next_age = 0.0
	else:
		_next_age += _name_age
	_next_name = street
	_name_age = 0.0
	if street != _name and (_name.is_empty() or _next_age >= NAME_HOLD_S):
		_name = street
		_overlay.queue_redraw()


# A car on the map, `gap` metres from the player's and heading `ahead`.
func _put(mark: MeshInstance2D, gap: Vector2, ahead: Vector2, yaw: float) -> void:
	var material := mark.material as ShaderMaterial
	material.set_shader_parameter("car", Vector2.ZERO)
	material.set_shader_parameter("yaw", yaw)
	material.set_shader_parameter("mark_at", gap)
	material.set_shader_parameter("mark_turn", atan2(ahead.x, -ahead.y))


## Name of the street under a point, or empty when there is none.
func street_at(at: Vector2) -> String:
	if finder.is_valid():
		return finder.call(at)
	var best := ""
	var closest := INF
	for street: Dictionary in _streets:
		var title := String(street.get("name", ""))
		if title.is_empty():
			continue
		var points: PackedVector2Array = street["points"]
		var reach := float(street["width"]) * 0.5 + NAME_REACH_M
		for i in points.size() - 1:
			var near := Geometry2D.get_closest_point_to_segment(at, points[i], points[i + 1])
			var away := near.distance_to(at)
			if away <= reach and away < closest:
				closest = away
				best = title
	return best


func _car_at() -> Vector2:
	match style:
		"cup":
			return POD_CENTER + Vector2(0, 42 - lift)
		"blade":
			return BOX_ORIGIN + Vector2(BOX_SIZE.x * 0.5 + 17, -BOX_SIZE.y * 0.36 - lift)
	return GROUND_CAR + Vector2(0, 0.0 if lift > 0.0 else 44.0)


func _apply_look() -> void:
	_material.set_shader_parameter("center", _car_at())
	match style:
		"cup":
			_material.set_shader_parameter("style", 0)
			_material.set_shader_parameter("radius", POD_RADIUS - POD_RIM - 1.0)
			var at := POD_CENTER - Vector2(0, lift)
			_material.set_shader_parameter("box", Vector4(at.x, at.y, 0, 0))
			_look("7a899e", "4d5a6b", "2a3441")
		"blade":
			_material.set_shader_parameter("style", 1)
			var at := BOX_ORIGIN - Vector2(0, BOX_SIZE.y + lift)
			# The box leans, so its top edge starts further right.
			var top := Vector2(at.x + BOX_SIZE.y * Vao.SLANT, at.y)
			_material.set_shader_parameter("box", Vector4(top.x, top.y, BOX_SIZE.x, BOX_SIZE.y))
			_look("8492a6", "5a6779", "323d4b")
		_:
			_material.set_shader_parameter("style", 2)
			_look("c3cddb", "8996a8", "3a4452", 0.55)


# The same place and colours as `_apply_look`, for the lines.
func _look_of_lines() -> ShaderMaterial:
	var look := ShaderMaterial.new()
	look.shader = LINES
	for key: String in ["center", "box", "radius", "main_color", "side_color"]:
		look.set_shader_parameter(key, _material.get_shader_parameter(key))
	look.set_shader_parameter("scale", SCALE)
	look.set_shader_parameter("glass", 1 if style == "cup" else 2)
	look.set_shader_parameter("main_least", LEAST.x)
	look.set_shader_parameter("side_least", LEAST.y)
	return look


func _look(main: String, side: String, block: String, block_alpha := 1.0) -> void:
	_material.set_shader_parameter("main_color", Color(main))
	_material.set_shader_parameter("side_color", Color(side))
	_material.set_shader_parameter("block_color", Color(block, block_alpha))


func _add_pod(glass: bool) -> void:
	var at := POD_CENTER - Vector2(0, lift)
	var material := Vao.disc(self, POD, at, POD_RADIUS if glass else POD_RADIUS + 64.0)
	material.set_shader_parameter("radius", POD_RADIUS)
	material.set_shader_parameter("rim", POD_RIM)
	material.set_shader_parameter("glass", glass)


func _paint_back(on: Control) -> void:
	if style == "blade":
		Vao.glow(on, Rect2(-210, 640 - lift, 1040, 800), Color(Vao.SHADE, 0.6))
		var origin := BOX_ORIGIN - Vector2(0, lift)
		on.draw_set_transform_matrix(Transform2D(Vector2(1, 0), Vector2(-Vao.SLANT, 1), origin))
		var shape := PackedVector2Array(
			[
				Vector2.ZERO,
				Vector2(0, -BOX_SIZE.y),
				Vector2(BOX_SIZE.x, -BOX_SIZE.y),
				Vector2(BOX_SIZE.x, 0)
			]
		)
		Vao.fill(on, shape, Color("151b23", 0.94))
	else:
		var at := _car_at()
		Vao.glow(on, Rect2(at.x - 330, at.y - 290, 660, 470), Color(Vao.SHADE, 0.85))


# The edge of the map flashes like the roof of a patrol car while they are after
# the player: red on the left, blue on the right.
func _paint_alarm(on: Control) -> void:
	for side in 2:
		var beat := fposmod(_clock * BEAT_HZ + side * 0.5, 1.0) * 4.0
		var level := 0.22 + 0.78 * (exp(-2.6 * fposmod(beat, 1.0)) if beat < 2.0 else 0.0)
		var tint := Color(RED if side == 0 else BLUE, level)
		match style:
			"cup":
				var pod := POD_CENTER - Vector2(0, lift)
				var from := PI * 0.5 if side == 0 else -PI * 0.5
				var inner := POD_RADIUS - POD_RIM * 0.5
				on.draw_arc(pod, inner, from + 0.05, from + PI - 0.05, 48, tint, POD_RIM, true)
			"blade":
				var foot := BOX_ORIGIN - Vector2(0, lift)
				foot.x += 0.0 if side == 0 else BOX_SIZE.x
				var top := foot + Vector2(BOX_SIZE.y * Vao.SLANT, -BOX_SIZE.y)
				on.draw_line(foot, top, tint, 9.0, true)
			_:
				var at := _car_at() + Vector2(-210.0 if side == 0 else 210.0, -40.0)
				Vao.glow(
					on, Rect2(at - Vector2(90, 130), Vector2(180, 260)), Color(tint, level * 0.6)
				)


func _paint_overlay(on: Control) -> void:
	var at := _car_at()
	var center := HORIZONTAL_ALIGNMENT_CENTER
	var size := 23.0
	var arrow := PackedVector2Array(
		[
			at + Vector2(0, -size),
			at + Vector2(size * 0.72, size * 0.8),
			at + Vector2(0, size * 0.42),
			at + Vector2(-size * 0.72, size * 0.8)
		]
	)
	var outline := arrow.duplicate()
	outline.append(arrow[0])
	outline.append(arrow[1])
	on.draw_polyline(outline, Vao.NIGHT, 7.0, true)
	# Concave, so it is painted as its two halves.
	for half: Array in [[0, 1, 2], [0, 2, 3]]:
		Vao.fill(on, PackedVector2Array([arrow[half[0]], arrow[half[1]], arrow[half[2]]]), Vao.INK)
	if _name.is_empty():
		return
	match style:
		"cup":
			var pod := POD_CENTER - Vector2(0, lift)
			var wide := func(words: String) -> float: return Vao.width(words, NAME_SIZE)
			var lines := StreetNames.lines(StreetNames.shorten(_name), NAME_ROOM, wide)
			_paint_name_strip(on, pod, 88.0 if lines.size() == 1 else 68.0)
			for i in lines.size():
				var line := Vao.shorten(
					lines[i], NAME_SIZE, 244.0 if i < lines.size() - 1 else NAME_ROOM
				)
				var low := 118.0 if lines.size() == 1 else 98.0 + 32.0 * i
				Vao.text(on, line, pod + Vector2(0, low), NAME_SIZE, Vao.INK, center)
		"blade":
			var under := BOX_ORIGIN + Vector2(-6, 30 - lift)
			Vao.text(on, _name, under, 33, Vao.INK, HORIZONTAL_ALIGNMENT_LEFT, 0.9)
		_:
			var below := Vector2(96, 1046) if lift > 0.0 else Vector2(at.x, at.y + 82)
			var side := HORIZONTAL_ALIGNMENT_LEFT if lift > 0.0 else center
			Vao.text(on, _name, below, 33, Vao.INK, side, 0.9)


## Dark lower segment of the pod, behind the street name.
func _paint_name_strip(on: Control, pod: Vector2, top: float) -> void:
	var inner := POD_RADIUS - POD_RIM - 1.0
	var from := asin(top / inner)
	var shape := PackedVector2Array()
	for i in 33:
		shape.append(pod + Vector2.from_angle(lerpf(from, PI - from, i / 32.0)) * inner)
	on.draw_colored_polygon(shape, Color("06080b", 0.92))
