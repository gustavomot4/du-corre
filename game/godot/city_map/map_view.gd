# The whole city seen from above, north up: streets, parks, famous buildings,
# names and points. Each name and each point has one place in the world and one
# size on screen, and name_plan.gd says from which zoom it shows, once, before
# the map opens. Each is painted once too: going around only moves them, and the
# lines are moved by their shader. Everything here is in window pixels.
extends Control

const SideWork := preload("res://shared/side_work.gd")
const Vao := preload("res://shared/ui/vao.gd")
const Kinds := preload("res://hud/map/map_kinds.gd")
const StreetLines := preload("res://hud/map/street_lines.gd")
const StreetNames := preload("res://hud/map/street_names.gd")
const NamePlan := preload("res://city_map/name_plan.gd")
const LINES := preload("res://hud/map/street_lines.gdshader")
const OUTSIDE := Color("0b0e13")
const LAND := Color("161c25")
const SHORE := Color("2b3544")
const TINTS := {"green": Color("1b3329"), "water": Color("17344c"), "building": Color("33435a")}
const MAIN := Color("56677f")
const SIDE := Color("2f3b4b")
const EDGE := Color("10151c")
const MAIN_NAME := Color("d6dde8")
const SIDE_NAME := Color("b0bbc9")
const DISTRICT_NAME := Color("aebccf")
## Sizes of the writing, frame pixels, and the air between the letters of a
## district, which tells it from a street before it is read.
const MAIN_SIZE := 23
const SIDE_SIZE := 19
const POINT_SIZE := 20
const DISTRICT_SIZE := 26
const DISTRICT_AIR := 6
const HALO := 9
## Half a chip: what calls the player, and what is just there.
const LOUD_CHIP := 19.0
const QUIET_CHIP := 14.0
## From this rank up a point is loud: it shows from afar and names give way.
const LOUD_RANK := 65
## From this one up it shows even on top of others.
const ALWAYS_RANK := 80
## Frame pixels per metre from which each thing may show, if there is room.
const PLACE_FROM := {"landmark": 0.3, "metro": 0.36, "police": 0.36, "park": 0.5}
const SIDE_FROM := 0.6
const TITLE_FROM := 0.72
## Side streets rise out of the ground between these two.
const SIDE_ZOOM := Vector2(0.24, 0.62)
## Who gives way to whom when the points of the moment come in; the points use
## their rank.
const ALWAYS_WORTH := 1000
const CAR_WORTH := 62
const DISTRICT_WORTH := 60
const AVENUE_WORTH := 45
const MAIN_WORTH := 15
const TITLE_WORTH := 10
const SIDE_WORTH := 5
## An avenue at least this long is a landmark itself: its name comes before the
## points beside it, and looks for a gap between them, in steps of so much, m.
const LONG_M := 900.0
const STEP_M := 55.0
const STEPS := 3
## A name stays this close to the middle of its street, frame pixels.
const OFF_STREET := 7.0
const WAY_WIDE := 7.0
const REACH := 26.0
const CAR_REACH := 24.0
## How long something takes to come in or go away, s.
const FADE_S := 0.16
## Names reach this far out of their place, frame pixels.
const MARGIN := 260.0

## World metres in the middle of the view, window pixels per metre, where in the
## window the middle is and window pixels per frame pixel.
var middle := Vector2.ZERO
var zoom := 0.5
var center := Vector2.ZERO
var ui := 1.0:
	set(value):
		if value != ui:
			ui = value
			if _task == null:
				_forget_paint()
## The closest look there will be, frame pixels per metre.
var closest := 2.6
## {kind, at, name, about}, and the rows of the legend that are off.
var points: Array[Dictionary] = []
var muted := {}
## Where the player is going, if anywhere, what is under the cursor and the point
## the player asked to see, which shows even where there is no room.
var target := Vector2.INF
var hover := -1
var focus := -1
## Where a point is being put, in world metres, and the cross that stands for the
## cursor without a mouse, in window pixels.
var placing := Vector2.INF
var aim := Vector2.INF

var _pieces: Array[ShaderMaterial] = []
var _side_look: ShaderMaterial
var _ways: Dictionary[String, Array] = {}
var _names: Node2D
var _chips: Node2D
var _ring: Node2D
var _you: Node2D
var _spot: Node2D
var _cross: Node2D
var _district_font: FontVariation

## Ways that came while nobody looked: `[line, tone]`.
var _due := {}
var _task: SideWork.Work
var _plan: NamePlan
var _lines := {}
## What goes with each line of the plan: `{kind, name, size, tone, point}`, its
## painting, how much of it shows now and the point it belongs to, or -1.
var _things: Array[Dictionary] = []
var _painted: Array[RID] = []
var _nodes: Array[Node2D] = []
var _level := PackedFloat32Array()
var _on := PackedByteArray()
var _point_of := PackedInt32Array()
## Things that never change come first; the points of the moment go after them.
var _fixed := 0
var _fixed_points := {}
var _item_of := PackedInt32Array()
var _title_of := PackedInt32Array()
var _spare: Array[Node2D] = []


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	# Everything is put in its place by hand each frame, with the streets. Smoothed
	# between steps of the physics, names would trail behind them.
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	draw.connect(func() -> void: draw_rect(Rect2(Vector2.ZERO, size), OUTSIDE))
	set_process(false)


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE:
		if _task != null:
			SideWork.wait(_task)
			_task = null
		_forget_paint()


## Builds what does not change. `world` is the DcWorld. The long sums go to
## another thread, and whoever opens the map first waits for them.
func setup(world: Node3D) -> void:
	_district_font = FontVariation.new()
	_district_font.base_font = Vao.font()
	_district_font.spacing_glyph = DISTRICT_AIR
	var squares: Array = world.call("map_squares")
	var ground := PackedVector2Array()
	for square: Rect2 in squares:
		var end := square.end
		var top := Vector2(end.x, square.position.y)
		var low := Vector2(square.position.x, end.y)
		ground.append_array([square.position, top, end, square.position, end, low])
	_lines = {"shore": StreetLines.new(), "streets": StreetLines.new(), "mains": StreetLines.new()}
	_add_ground(ground, LAND)
	var outlines: Array = world.call("map_outlines")
	var rims := {"shore": ground}
	for kind: String in TINTS:
		var corners := PackedVector2Array()
		for outline: Dictionary in outlines:
			if outline["kind"] == kind:
				corners.append_array(outline["corners"])
		if not corners.is_empty():
			_add_ground(corners, TINTS[kind])
			_lines[kind] = StreetLines.new()
			rims[kind] = corners
	_plan = NamePlan.new(closest)
	var labels: Array = world.call("map_labels")
	var places: Array = world.call("map_places")
	var streets: Array = world.call("map_streets")
	_task = SideWork.begin(_prepare.bind(rims, streets, labels, places))


func set_car(car: Node3D) -> void:
	var ahead := -car.global_basis.z
	_you.set_meta("at", Vector2(car.global_position.x, car.global_position.z))
	_you.rotation = atan2(ahead.x, -ahead.z)


## `which` is "own" or "job"; no points for none.
func show_way(which: String, line: PackedVector2Array, tone: Color) -> void:
	_due[which] = [line, tone]


## Takes the points to show in and makes room for them.
func show_points(list: Array[Dictionary]) -> void:
	var before := {}
	for k in range(_fixed, _things.size()):
		before[_key(_things[k])] = _level[k]
		if _nodes[k] != null:
			_nodes[k].visible = false
			_spare.append(_nodes[k])
		if _painted[k].is_valid():
			RenderingServer.free_rid(_painted[k])
	_plan.restore()
	_cut(_fixed)
	points = list
	hover = -1
	focus = -1
	_point_of.fill(-1)
	_item_of.resize(points.size())
	_item_of.fill(-1)
	_title_of.resize(points.size())
	_title_of.fill(-1)
	var order: Array[int] = []
	for i in points.size():
		var place: Dictionary = points[i]
		var known: int = _fixed_points.get(_place_key(place["kind"], place["at"]), -1)
		if known < 0:
			order.append(i)
			continue
		_item_of[i] = known
		_point_of[known] = i
		# Its name is the next thing.
		if known + 1 < _fixed and _things[known + 1]["kind"] == "point_name":
			_title_of[i] = known + 1
			_point_of[known + 1] = i
	var rank := func(i: int) -> int: return Kinds.KINDS[points[i]["kind"]]["rank"]
	order.sort_custom(func(a: int, b: int) -> bool: return rank.call(a) > rank.call(b))
	# The arrow of the car keeps the names off it and is never in the way.
	var here: Vector2 = _you.get_meta("at")
	var car := _add_thing({"kind": "car"}, here, Vector2.ONE * CAR_REACH, Vector2.RIGHT, CAR_WORTH)
	_plan.squeeze_in(car)
	_plan.from[car] = NamePlan.NEVER
	for i in order:
		_come_in(i)
	for k in range(_fixed, _things.size()):
		_level[k] = before.get(_key(_things[k]), 0.0)


func to_window(at: Vector2) -> Vector2:
	return center + (at - middle) * zoom


func to_world(at: Vector2) -> Vector2:
	return middle + (at - center) / zoom


## Puts everything in its place after `middle`, `zoom` or what is shown changed.
## `now` is for the first look: nothing comes in slowly.
func refresh(now := false) -> void:
	for which: String in _due:
		_draw_way(which, _due[which][0], _due[which][1])
	_due.clear()
	for look in _pieces:
		look.set_shader_parameter("middle", middle)
		look.set_shader_parameter("scale", zoom)
		look.set_shader_parameter("center", center)
		look.set_shader_parameter("ui", ui)
	var level := zoom / ui
	var rise := smoothstep(SIDE_ZOOM.x, SIDE_ZOOM.y, level)
	_side_look.set_shader_parameter("side_color", LAND.lerp(SIDE, lerpf(0.28, 1.0, rise)))
	_arrange(1.0 if now else 0.0)
	_place(_you, _you.get_meta("at"))
	_ring.visible = false
	for i in points.size():
		var is_there := (points[i]["at"] as Vector2).distance_to(target) < 1.0
		if is_there and points[i]["kind"] != "target" and _shows(i):
			_ring.visible = true
			_place(_ring, target)
	_spot.visible = placing.is_finite()
	if _spot.visible:
		_place(_spot, placing)
	_cross.visible = aim.is_finite() and not _spot.visible
	if _cross.visible:
		_cross.position = aim
		_cross.scale = Vector2(ui, ui)


## The point that shows nearest to a place of the window, or -1.
func point_near(at: Vector2) -> int:
	var best := -1
	var nearest := REACH * ui
	for i in points.size():
		var away := to_window(points[i]["at"]).distance_to(at)
		if away < nearest and _shows(i):
			nearest = away
			best = i
	return best


## What is on the window now, for tests: `{kind, name, at, alpha}`.
func written() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	var window := Rect2(Vector2.ZERO, size)
	for k in _things.size():
		if _on[k] == 1 and window.has_point(to_window(_plan.at[k])):
			var thing := _things[k]
			var about := {"kind": thing["kind"], "name": thing["name"], "at": _plan.at[k]}
			about["alpha"] = _level[k]
			out.append(about)
	return out


func _process(delta: float) -> void:
	_arrange(delta / FADE_S)


# --- The plan


# In another thread: the lines and who shows from which zoom.
func _prepare(rims: Dictionary, streets: Array, labels: Array, places: Array) -> void:
	var wides := {}
	for label: Dictionary in labels:
		var title := StreetNames.shorten(label["name"])
		label["text"] = title
		if not wides.has(title):
			wides[title] = Vao.width(title, 100) / 100.0
		label["wide"] = wides[title]
	for place: Dictionary in places:
		var title: String = (place["name"] as String).to_upper()
		place["text"] = title
		var is_district: bool = place["kind"] == "district"
		place["wide"] = _wide(title, DISTRICT_SIZE if is_district else POINT_SIZE, is_district)
	for kind: String in rims:
		(_lines[kind] as StreetLines).add_rim(rims[kind])
	var by_name := {}
	for street: Dictionary in streets:
		var is_main: bool = street["main"]
		var line: PackedVector2Array = street["points"]
		(_lines["mains" if is_main else "streets"] as StreetLines).add(
			line, street["width"], is_main
		)
		var title: String = street["name"]
		if not by_name.has(title):
			by_name[title] = PackedVector2Array()
		var pieces: PackedVector2Array = by_name[title]
		for i in line.size() - 1:
			pieces.append(line[i])
			pieces.append(line[i + 1])
		by_name[title] = pieces
	for place: Dictionary in places:
		if place["kind"] == "district":
			var half := Vector2(float(place["wide"]) + DISTRICT_SIZE, DISTRICT_SIZE) * 0.5
			var thing := {"kind": "district", "name": place["text"], "size": DISTRICT_SIZE}
			thing["tone"] = DISTRICT_NAME
			_settle(_add_thing(thing, place["at"], half, Vector2.RIGHT, DISTRICT_WORTH))
	var known: Array = places.filter(func(p: Dictionary) -> bool: return PLACE_FROM.has(p["kind"]))
	var rank := func(p: Dictionary) -> int: return Kinds.KINDS[p["kind"]]["rank"]
	known.sort_custom(
		func(a: Dictionary, b: Dictionary) -> bool: return rank.call(a) > rank.call(b)
	)
	for place: Dictionary in known:
		var item := _add_chip(place)
		_fixed_points[_place_key(place["kind"], place["at"])] = item
		_add_title(place, item)
	var is_long := func(label: Dictionary) -> bool:
		return label["main"] and label["length"] > LONG_M
	var avenues := {}
	for label: Dictionary in labels:
		if is_long.call(label):
			avenues[label["name"]] = true
	var chips := _fixed_points.values()
	_settle_streets(
		labels.filter(func(l: Dictionary) -> bool: return avenues.has(l["name"])), by_name, chips
	)
	for item: int in chips:
		_settle(item)
	labels = labels.filter(func(l: Dictionary) -> bool: return not avenues.has(l["name"]))
	_settle_streets(labels.filter(func(l: Dictionary) -> bool: return l["main"]), by_name)
	# Names of places after the avenues, before the side streets.
	for item: int in _fixed_points.values():
		if item + 1 < _things.size() and _things[item + 1]["kind"] == "point_name":
			_plan.from[item + 1] = maxf(_plan.from[item + 1], _plan.from[item])
			_settle(item + 1)
	_settle_streets(labels.filter(func(l: Dictionary) -> bool: return not l["main"]), by_name)
	_plan.keep()


func _settle(item: int) -> void:
	_plan.fit(item)
	_plan.settle(item)


# With `minding`, each name also tries the places a little further along.
func _settle_streets(labels: Array, by_name: Dictionary, minding: Array = []) -> void:
	var groups := {}
	for label: Dictionary in labels:
		var main: bool = label["main"]
		var size_px := MAIN_SIZE if main else SIDE_SIZE
		var wide: float = label["wide"] * size_px
		var half := Vector2(wide, size_px * 0.8) * 0.5
		var worth := MAIN_WORTH if main else SIDE_WORTH
		var tries := 0 if minding.is_empty() else STEPS
		for k in range(-tries, tries + 1):
			var at: Vector2 = label["at"] + label["along"] * STEP_M * k
			var pieces: PackedVector2Array = by_name.get(label["name"], PackedVector2Array())
			var first := _on_street_from(at, label, pieces, wide)
			if first > closest:
				continue
			var thing := {"kind": "street", "name": label["text"], "size": size_px}
			thing["tone"] = MAIN_NAME if main else SIDE_NAME
			var least := maxf(first, 0.0 if main else SIDE_FROM)
			var item := _add_thing(thing, at, half, label["along"], worth, least)
			if not groups.has(label["text"]):
				groups[label["text"]] = []
			groups[label["text"]].append(item)
	for title: String in groups:
		var first := _plan.settle_name(groups[title], minding)
		if not minding.is_empty():
			_plan.weight[first] = AVENUE_WORTH


# The zoom from which a name lies on its street from one end to the other.
func _on_street_from(
	at: Vector2, label: Dictionary, pieces: PackedVector2Array, wide: float
) -> float:
	var first := wide * 1.05 / maxf(label["length"], 1.0)
	var along: Vector2 = label["along"]
	var near := PackedVector2Array()
	var span := wide * 0.5 / first + 40.0
	for i in range(0, pieces.size(), 2):
		var spot := Geometry2D.get_closest_point_to_segment(at, pieces[i], pieces[i + 1])
		if spot.distance_to(at) < span:
			near.append(pieces[i])
			near.append(pieces[i + 1])
	while first <= closest:
		var fits := true
		for share: float in [0.0, -1.0, 1.0, -0.5, 0.5]:
			var spot := at + along * wide * 0.5 * share / first
			var away := INF
			for i in range(0, near.size(), 2):
				var on := Geometry2D.get_closest_point_to_segment(spot, near[i], near[i + 1])
				away = minf(away, on.distance_squared_to(spot))
			if away > pow(OFF_STREET / first, 2.0):
				fits = false
				break
		if fits:
			return first
		first *= 1.2
	return NamePlan.NEVER


func _add_thing(
	thing: Dictionary, at: Vector2, half: Vector2, along: Vector2, worth := 0, first := 0.0
) -> int:
	if not thing.has("name"):
		thing["name"] = ""
	if not thing.has("shift"):
		thing["shift"] = Vector2.ZERO
	_things.append(thing)
	_painted.append(RID())
	_nodes.append(null)
	_level.append(0.0)
	_on.append(0)
	_point_of.append(-1)
	return _plan.add(at, half, along, thing["shift"], first, worth)


func _add_chip(point: Dictionary) -> int:
	var kind: String = point["kind"]
	var rank: int = Kinds.KINDS[kind]["rank"]
	var half := LOUD_CHIP if rank >= LOUD_RANK else QUIET_CHIP
	var thing := {"kind": "point", "name": kind + " " + point["name"], "icon": kind, "size": half}
	var first: float = PLACE_FROM.get(kind, 0.0)
	var box := Vector2(half * (1.0 + Kinds.LEAN), half)
	return _add_thing(thing, point["at"], box, Vector2.RIGHT, rank, first)


# Under the chip, once there is room for it. Has to come right after it.
func _add_title(point: Dictionary, chip: int) -> int:
	var title: String = (point["name"] as String).to_upper()
	if title.is_empty():
		return -1
	var thing := {"kind": "point_name", "name": title, "size": POINT_SIZE, "tone": Vao.INK}
	thing["shift"] = Vector2(0, float(_things[chip]["size"]) + POINT_SIZE * 0.5 + 9.0)
	var wide: float = point.get("wide", 0.0)
	if wide <= 0.0:
		wide = _wide(title, POINT_SIZE)
	var half := Vector2(wide, POINT_SIZE * 0.8) * 0.5
	var first := maxf(TITLE_FROM, _plan.from[chip])
	return _add_thing(thing, point["at"], half, Vector2.RIGHT, TITLE_WORTH, first)


# A point that was not there when the plan was made.
func _come_in(i: int) -> void:
	var rank: int = Kinds.KINDS[points[i]["kind"]]["rank"]
	var item := _add_chip(points[i])
	_item_of[i] = item
	_point_of[item] = i
	if rank >= ALWAYS_RANK:
		_plan.weight[item] = ALWAYS_WORTH
	_plan.squeeze_in(item)
	var title := _add_title(points[i], item)
	if title >= 0:
		_plan.squeeze_in(title)
		_title_of[i] = title
		_point_of[title] = i


func _cut(count: int) -> void:
	_things.resize(count)
	_painted.resize(count)
	_nodes.resize(count)
	_level.resize(count)
	_on.resize(count)
	_point_of.resize(count)


## Has to come before anything is shown. Waits for the other thread, which at
## the start of the game takes a moment.
func wake() -> void:
	if _task == null:
		return
	SideWork.wait(_task)
	_task = null
	_fixed = _things.size()
	_add_lines("shore", SHORE, SHORE, 1.6)
	for kind: String in TINTS:
		_add_lines(kind, TINTS[kind], TINTS[kind], 1.2)
	_side_look = _add_lines("streets", SIDE, SIDE, 1.3)
	_add_lines("mains", EDGE, EDGE, 2.6, 1.5)
	_add_lines("mains", MAIN, MAIN, 2.6)
	_lines.clear()
	for way: String in ["own", "job"]:
		_ways[way] = [
			_add_piece(null, Vao.NIGHT, WAY_WIDE, 2.0), _add_piece(null, Vao.OWN, WAY_WIDE)
		]
	_names = _layer(Callable())
	_ring = _layer(
		func(on: Node2D) -> void: on.draw_circle(Vector2.ZERO, 34.0, Vao.OWN, false, 4.0, true)
	)
	_chips = _layer(Callable())
	_you = _layer(_paint_car)
	_you.set_meta("at", Vector2.ZERO)
	_spot = _layer(_paint_spot)
	_cross = _layer(_paint_cross)


# --- What is painted once


func _add_ground(corners: PackedVector2Array, tone: Color) -> void:
	var colors := PackedColorArray()
	colors.resize(corners.size())
	colors.fill(Color.WHITE)
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = corners
	arrays[Mesh.ARRAY_COLOR] = colors
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	var piece := _add_piece(mesh, tone, 0.0)
	(piece.material as ShaderMaterial).set_shader_parameter("flat_ground", true)


func _add_lines(
	which: String, main: Color, side: Color, least: float, border := 0.0
) -> ShaderMaterial:
	if not _lines.has(which):
		return null
	var mesh := (_lines[which] as StreetLines).build()
	var look := _add_piece(mesh, main, least, border).material as ShaderMaterial
	look.set_shader_parameter("side_color", side)
	return look


func _draw_way(which: String, points_m: PackedVector2Array, tone: Color) -> void:
	var lines := StreetLines.new()
	lines.add(points_m, 0.0)
	var mesh := lines.build()
	for piece: MeshInstance2D in _ways[which]:
		piece.mesh = mesh
		piece.visible = mesh != null
	var inside := _ways[which][1] as MeshInstance2D
	(inside.material as ShaderMaterial).set_shader_parameter("main_color", tone)


func _add_piece(mesh: Mesh, tone: Color, least: float, border := 0.0) -> MeshInstance2D:
	var look := ShaderMaterial.new()
	look.shader = LINES
	look.set_shader_parameter("main_color", tone)
	look.set_shader_parameter("side_color", tone)
	look.set_shader_parameter("main_least", least)
	look.set_shader_parameter("side_least", least)
	look.set_shader_parameter("border", border)
	var piece := MeshInstance2D.new()
	piece.mesh = mesh
	piece.material = look
	add_child(piece)
	# Placed by the shader, so its own bounds say nothing.
	RenderingServer.canvas_item_set_custom_rect(
		piece.get_canvas_item(), true, Rect2(-1e4, -1e4, 4e4, 4e4)
	)
	_pieces.append(look)
	return piece


func _layer(painter: Callable) -> Node2D:
	var node := Node2D.new()
	if painter.is_valid():
		node.draw.connect(painter.bind(node))
	add_child(node)
	return node


func _wide(title: String, size_px: int, is_district := false) -> float:
	if not is_district:
		return Vao.width(title, size_px)
	var left := HORIZONTAL_ALIGNMENT_LEFT
	return _district_font.get_string_size(title, left, -1, size_px).x - DISTRICT_AIR


func _write(k: int) -> RID:
	var thing := _things[k]
	var is_district: bool = thing["kind"] == "district"
	var font: Font = _district_font if is_district else Vao.font()
	var size_px: int = thing["size"]
	var title: String = thing["name"]
	var start := Vector2(-_wide(title, size_px, is_district) * 0.5, size_px * 0.36)
	start += thing["shift"] as Vector2
	var tone: Color = thing["tone"]
	var item := RenderingServer.canvas_item_create()
	RenderingServer.canvas_item_set_parent(item, _names.get_canvas_item())
	RenderingServer.canvas_item_set_interpolated(item, false)
	var left := HORIZONTAL_ALIGNMENT_LEFT
	if thing["kind"] == "street":
		# Between two words the street itself would read as a dash.
		var end := Vector2(start.x + 2.0, 0.0)
		RenderingServer.canvas_item_add_line(
			item, end, -end, Color(LAND, 0.92), size_px * 0.6, true
		)
	font.draw_string_outline(
		item, start, title, left, -1, size_px, HALO, Color(LAND, 0.92), 3, 0, 0, ui
	)
	font.draw_string(item, start, title, left, -1, size_px, tone, 3, 0, 0, ui)
	return item


func _take_node(k: int) -> Node2D:
	var node: Node2D
	if _spare.is_empty():
		node = Node2D.new()
		node.draw.connect(_paint_chip.bind(node))
		_chips.add_child(node)
	else:
		node = _spare.pop_back()
	node.set_meta("icon", _things[k]["icon"])
	node.set_meta("half", _things[k]["size"])
	# The least important at the bottom.
	node.set_meta("worth", _plan.weight[k])
	var under := 0
	for other in _chips.get_children():
		if other != node and int(other.get_meta("worth")) <= _plan.weight[k]:
			under += 1
	_chips.move_child(node, under)
	node.queue_redraw()
	return node


func _paint_chip(on: Node2D) -> void:
	Kinds.paint(on, on.get_meta("icon"), Vector2.ZERO, on.get_meta("half"))


func _paint_car(on: Node2D) -> void:
	Vao.glow(on, Rect2(-64, -64, 128, 128), Color(Vao.INK, 0.22))
	var tip := Vector2(0, -25)
	var left := Vector2(-18, 20)
	var right := Vector2(18, 20)
	var notch := Vector2(0, 10)
	on.draw_polyline(PackedVector2Array([tip, left, notch, right, tip, left]), Vao.NIGHT, 8.0, true)
	# Concave, so it is painted as its two halves.
	Vao.fill(on, PackedVector2Array([tip, left, notch]), Vao.INK)
	Vao.fill(on, PackedVector2Array([tip, notch, right]), Vao.INK)


func _paint_spot(on: Node2D) -> void:
	on.draw_circle(Vector2.ZERO, 30.0, Vao.NIGHT, false, 9.0, true)
	on.draw_circle(Vector2.ZERO, 30.0, Vao.OWN, false, 5.0, true)
	on.draw_circle(Vector2.ZERO, 7.0, Vao.OWN, true, -1.0, true)


func _paint_cross(on: Node2D) -> void:
	for wide: float in [7.0, 3.0]:
		var tone := Vao.NIGHT if wide > 5.0 else Vao.INK
		for i in 4:
			var out := Vector2.from_angle(PI * 0.5 * i)
			on.draw_line(out * 14.0, out * 32.0, tone, wide, true)


func _forget_paint() -> void:
	for k in _painted.size():
		if _painted[k].is_valid():
			RenderingServer.free_rid(_painted[k])
			_painted[k] = RID()
			_on[k] = 0


# --- Every frame that something moves


func _place(node: Node2D, at: Vector2) -> void:
	node.position = to_window(at)
	node.scale = Vector2(ui, ui)


func _shows(i: int) -> bool:
	if muted.has(Kinds.row_of(points[i]["kind"])):
		return false
	return i == focus or _plan.from[_item_of[i]] <= zoom / ui


# Moves what is on the window and brings things in and out by `step`, from 0 to
# 1. Off the window there is nobody to see it, so it is done at once.
func _arrange(step: float) -> void:
	var level := zoom / ui
	var offset := center - middle * zoom
	var window := Rect2(Vector2.ZERO, size).grow(MARGIN * ui)
	var from := _plan.from
	var places := _plan.at
	var ways := _plan.way
	var unsettled := false
	for k in _things.size():
		var goal := 1.0 if from[k] <= level else 0.0
		var shown := _level[k]
		if goal == 0.0 and shown == 0.0 and _point_of[k] < 0:
			continue
		var spot := places[k] * zoom + offset
		var i := _point_of[k]
		if i >= 0:
			if i == hover or i == focus:
				goal = 1.0
			if muted.has(Kinds.row_of(points[i]["kind"])):
				goal = 0.0
		if not window.has_point(spot):
			_level[k] = goal
			if _on[k] == 1:
				_switch(k, false)
			continue
		if shown != goal:
			shown = move_toward(shown, goal, step)
			_level[k] = shown
			unsettled = unsettled or shown != goal
		if shown <= 0.0:
			if _on[k] == 1:
				_switch(k, false)
			continue
		if _things[k].has("icon"):
			if _nodes[k] == null:
				_nodes[k] = _take_node(k)
			var node := _nodes[k]
			node.position = spot
			var big := ui * (1.25 if i == hover else 1.0)
			node.scale = Vector2(big, big)
			node.modulate.a = shown
		elif _things[k].has("size"):
			if not _painted[k].is_valid():
				_painted[k] = _write(k)
			var along := ways[k] * ui
			RenderingServer.canvas_item_set_transform(
				_painted[k], Transform2D(along, along.orthogonal() * -1.0, spot)
			)
			RenderingServer.canvas_item_set_modulate(_painted[k], Color(1, 1, 1, shown))
		if _on[k] == 0:
			_switch(k, true)
	set_process(unsettled)


func _switch(k: int, on: bool) -> void:
	_on[k] = 1 if on else 0
	if _nodes[k] != null:
		_nodes[k].visible = on
	elif _painted[k].is_valid():
		RenderingServer.canvas_item_set_visible(_painted[k], on)


func _key(thing: Dictionary) -> String:
	return "%s %s" % [thing["kind"], thing["name"]]


static func _place_key(kind: String, at: Vector2) -> String:
	return "%s %.1f %.1f" % [kind, at.x, at.y]
