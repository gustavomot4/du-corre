# The whole city seen from above, north up: streets, parks, famous buildings,
# the names that fit and the points. The lines are the same mesh of the small
# map, moved by its shader, so going around costs nothing. Only what is written
# is painted again. Everything here is in window pixels.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const Kinds := preload("res://hud/map/map_kinds.gd")
const StreetMesh := preload("res://hud/map/street_mesh.gd")
const STREETS := preload("res://hud/map/streets.gdshader")
const OUTSIDE := Color("0a0d11")
const LAND := Color("151b23")
const TINTS := {"green": Color("1c3629"), "water": Color("173650"), "building": Color("41536d")}
const MAIN := Color("66778f")
const SIDE := Color("354253")
const MAIN_NAME := Color("c3ccd9")
const SIDE_NAME := Color("97a2b1")
const SHORT := {
	"AVENIDA ": "AV. ",
	"RUA ": "R. ",
	"ALAMEDA ": "AL. ",
	"PRAÇA ": "PÇA. ",
	"TRAVESSA ": "TV. ",
	"VIADUTO ": "VD. ",
	"PRESIDENTE ": "PRES. ",
	"DOUTOR ": "DR. ",
	"BRIGADEIRO ": "BRIG. ",
	"PROFESSOR ": "PROF. ",
	"ENGENHEIRO ": "ENG. ",
}
## Sizes of the writing and of the chips, frame pixels.
const MAIN_SIZE := 22
const SIDE_SIZE := 19
const DISTRICT_SIZE := 40
const POINT_SIZE := 21
const CHIP := Vector2(12.0, 19.0)
## Frame pixels per metre: the chips are small at the first and full at the other,
## the districts step back, the side streets and the points get their names.
const CHIP_ZOOM := Vector2(0.28, 0.8)
const DISTRICT_GONE := 1.0
const SIDE_NAMES := 0.55
const POINT_NAMES := 0.62
## The same street says its name again this far, frame pixels.
const AGAIN := 560.0
## Whatever is written keeps the others out of cells of this size, frame pixels.
const CELL := 20.0
const WAY_PIXELS := 7.0
const REACH := 26.0
## From these ranks up, a point shows on top of others, and before the districts.
const ALWAYS_RANK := 80
const FIRST_RANK := 60
## From afar the main streets are drawn at least this wide, m: fully at the first
## zoom, not at all at the other, frame pixels per metre.
const FAR_WIDE_M := 15.0
const FAR_ZOOM := Vector2(0.34, 0.55)

## World metres in the middle of the view, window pixels per metre, where in the
## window the middle is and window pixels per frame pixel.
var middle := Vector2.ZERO
var zoom := 0.5
var center := Vector2.ZERO
var ui := 1.0
## {kind, at, name, about}, and the rows of the legend that are off.
var points: Array[Dictionary] = []
var muted := {}
## Where the player is going, if anywhere, and what is under the cursor.
var target := Vector2.INF
var hover := -1
## Where a point is being put, in world metres, and the cross that stands for the
## cursor without a mouse, in window pixels.
var placing := Vector2.INF
var aim := Vector2.INF

## Tells whether a place of the window, in pixels, is in sight.
var in_sight := Callable()

var _car := Vector2.ZERO
var _heading := Vector2.UP
var _pieces: Array[MeshInstance2D] = []
var _far_streets: MeshInstance2D
var _ways: Dictionary[String, MeshInstance2D] = {}
var _lines := {}
var _built_for := {}
var _labels: Array = []
var _districts: Array[Dictionary] = []
var _marks: Control
var _taken := {}
## Points painted last time: index in `points` and where.
var _shown: Array[Dictionary] = []


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	draw.connect(func() -> void: draw_rect(Rect2(Vector2.ZERO, size), OUTSIDE))


## Builds what does not change. `world` is the DcWorld and `streets` the mesh of
## the small map.
func setup(world: Node3D, streets: Mesh) -> void:
	_add(StreetMesh.build([], world.call("map_squares")), LAND, LAND)
	var outlines: Array = world.call("map_outlines")
	for kind: String in TINTS:
		var corners := PackedVector2Array()
		for outline: Dictionary in outlines:
			if outline["kind"] == kind:
				corners.append_array(outline["corners"])
		if not corners.is_empty():
			_add(_patch(corners), TINTS[kind], TINTS[kind])
	_add(streets, MAIN, SIDE)
	_far_streets = _add(_widened(world.call("map_streets")), MAIN, MAIN)
	for way: String in ["own", "job"]:
		_ways[way] = _add(null, Vao.OWN, Vao.OWN)
		_ways[way].visible = false
	_labels = world.call("map_labels")
	for label: Dictionary in _labels:
		label["text"] = _shorten(label["name"])
		label["wide"] = Vao.width(label["text"], 100) / 100.0
	for place: Dictionary in world.call("map_places"):
		if place["kind"] == "district":
			_districts.append(place)
	_marks = Control.new()
	_marks.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_marks.draw.connect(_paint)
	add_child(_marks)
	_marks.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


func set_car(car: Node3D) -> void:
	_car = Vector2(car.global_position.x, car.global_position.z)
	var ahead := -car.global_basis.z
	_heading = Vector2(ahead.x, ahead.z).normalized()


## `which` is "own" or "job"; no points for none.
func show_way(which: String, line: PackedVector2Array, tone: Color) -> void:
	_lines[which] = line
	_built_for.erase(which)
	_ways[which].visible = line.size() > 1
	(_ways[which].material as ShaderMaterial).set_shader_parameter("main_color", tone)


func to_window(at: Vector2) -> Vector2:
	return center + (at - middle) * zoom


func to_world(at: Vector2) -> Vector2:
	return middle + (at - center) / zoom


## Puts everything in its place after `middle`, `zoom` or what is shown changed.
func refresh() -> void:
	var far := clampf(inverse_lerp(FAR_ZOOM.y, FAR_ZOOM.x, zoom / ui), 0.0, 1.0)
	_far_streets.visible = far > 0.0
	var far_look := _far_streets.material as ShaderMaterial
	far_look.set_shader_parameter("main_color", Color(MAIN, far))
	for piece in _pieces:
		var material := piece.material as ShaderMaterial
		material.set_shader_parameter("car", middle)
		material.set_shader_parameter("scale", zoom)
		material.set_shader_parameter("center", center)
	for which in _ways:
		var line: PackedVector2Array = _lines.get(which, PackedVector2Array())
		# The line keeps its width on screen, near enough.
		var made: float = _built_for.get(which, 0.0)
		if line.size() > 1 and absf(made / zoom - 1.0) > 0.12:
			_built_for[which] = zoom
			var wide := WAY_PIXELS * ui / zoom
			_ways[which].mesh = StreetMesh.build_way(line, wide, wide * 0.5)
	_marks.queue_redraw()


## The point painted under a place of the window, or -1.
func point_near(at: Vector2) -> int:
	var best := -1
	var closest := REACH * ui
	for mark in _shown:
		var away := (mark["place"] as Vector2).distance_to(at)
		if away < closest:
			closest = away
			best = mark["index"]
	return best


func _add(mesh: Mesh, main: Color, side: Color) -> MeshInstance2D:
	var material := ShaderMaterial.new()
	material.shader = STREETS
	material.set_shader_parameter("style", 1)
	material.set_shader_parameter("slant", 0.0)
	material.set_shader_parameter("box", Vector4(-1e4, -1e4, 4e4, 4e4))
	material.set_shader_parameter("main_color", main)
	material.set_shader_parameter("side_color", side)
	material.set_shader_parameter("block_color", main)
	var piece := MeshInstance2D.new()
	piece.mesh = mesh
	piece.material = material
	add_child(piece)
	# Placed by the shader, so its own bounds say nothing.
	RenderingServer.canvas_item_set_custom_rect(
		piece.get_canvas_item(), true, Rect2(-1e4, -1e4, 4e4, 4e4)
	)
	_pieces.append(piece)
	return piece


static func _widened(streets: Array) -> Mesh:
	var out := []
	for street: Dictionary in streets:
		if bool(street.get("main", false)):
			var wide := maxf(street["width"], FAR_WIDE_M)
			out.append({"points": street["points"], "width": wide, "main": true})
	return StreetMesh.build(out, []) if not out.is_empty() else null


static func _patch(corners: PackedVector2Array) -> ArrayMesh:
	var colors := PackedColorArray()
	colors.resize(corners.size())
	colors.fill(StreetMesh.MAIN)
	var across := PackedVector2Array()
	across.resize(corners.size())
	across.fill(Vector2(0.5, 0.5))
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = corners
	arrays[Mesh.ARRAY_COLOR] = colors
	arrays[Mesh.ARRAY_TEX_UV] = across
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh


static func _shorten(name: String) -> String:
	var out := name.to_upper()
	for long: String in SHORT:
		out = out.replace(long, SHORT[long])
	return out


# Who gets the room first: the player and what matters to them, the districts
# from afar, the other points and at last the streets.
func _paint() -> void:
	_taken.clear()
	_shown.clear()
	var level := zoom / ui
	var window := Rect2(Vector2.ZERO, size)
	var here := to_window(_car)
	_claim([here], 1)
	var order: Array[int] = []
	for i in points.size():
		var place := to_window(points[i]["at"])
		var wanted := not muted.has(Kinds.row_of(points[i]["kind"]))
		if wanted and _sees(place):
			order.append(i)
	order.sort_custom(func(a: int, b: int) -> bool: return _rank(a) > _rank(b))
	var half := (
		lerpf(CHIP.x, CHIP.y, clampf(inverse_lerp(CHIP_ZOOM.x, CHIP_ZOOM.y, level), 0.0, 1.0)) * ui
	)
	var late: Array[int] = []
	for i in order:
		if _rank(i) >= FIRST_RANK:
			_show_point(i, half)
		else:
			late.append(i)
	_paint_districts(level, window)
	for i in late:
		_show_point(i, half)
	for mark in _shown:
		_name_point(mark, half, level)
	_paint_streets(level, window)
	# The least important at the bottom.
	for k in range(_shown.size() - 1, -1, -1):
		_paint_point(_shown[k], half)
	_paint_car(here)
	if placing.is_finite():
		var spot := to_window(placing)
		_marks.draw_circle(spot, 30.0 * ui, Vao.NIGHT, false, 9.0 * ui, true)
		_marks.draw_circle(spot, 30.0 * ui, Vao.OWN, false, 5.0 * ui, true)
		_marks.draw_circle(spot, 7.0 * ui, Vao.OWN, true, -1.0, true)
	elif aim.is_finite():
		_paint_cross()


func _rank(i: int) -> int:
	return 1000 if i == hover else int(Kinds.KINDS[points[i]["kind"]]["rank"])


func _show_point(i: int, half: float) -> void:
	var place := to_window(points[i]["at"])
	if not _claim([place], ceili(half / (CELL * ui) - 0.5)) and _rank(i) < ALWAYS_RANK:
		return
	_shown.append({"index": i, "place": place, "name": ""})


# Under the chip, once there is room for it.
func _name_point(mark: Dictionary, half: float, level: float) -> void:
	var point: Dictionary = points[mark["index"]]
	var title: String = (point["name"] as String).to_upper()
	if title.is_empty() or (level < POINT_NAMES and mark["index"] != hover):
		return
	var under: Vector2 = mark["place"] + Vector2(0, half + POINT_SIZE * 1.05 * ui)
	var wide := Vao.width(title, POINT_SIZE) * ui
	if (
		_claim(_along(under - Vector2(0, 7.0 * ui), Vector2.RIGHT, wide), 0)
		or mark["index"] == hover
	):
		mark["name"] = title


func _paint_point(mark: Dictionary, half: float) -> void:
	var point: Dictionary = points[mark["index"]]
	var place: Vector2 = mark["place"]
	var over: bool = mark["index"] == hover
	if (point["at"] as Vector2).distance_to(target) < 1.0 and point["kind"] != "target":
		_marks.draw_circle(place, half * 1.9, Vao.OWN, false, 4.0 * ui, true)
	Kinds.paint(_marks, point["kind"], place, half * (1.3 if over else 1.0))
	if not (mark["name"] as String).is_empty():
		var under := place + Vector2(0, half + POINT_SIZE * 1.05 * ui)
		_write(mark["name"], under, 0.0, POINT_SIZE, Vao.INK, 1.0)


func _paint_districts(level: float, window: Rect2) -> void:
	var alpha := clampf(inverse_lerp(DISTRICT_GONE, DISTRICT_GONE * 0.6, level), 0.0, 1.0)
	if alpha < 0.2:
		return
	for district in _districts:
		var place := to_window(district["at"])
		if not window.has_point(place):
			continue
		var title: String = (district["name"] as String).to_upper()
		var size_px := int(
			lerpf(DISTRICT_SIZE * 0.72, DISTRICT_SIZE, clampf(level / 0.6, 0.0, 1.0))
		)
		var wide := Vao.width(title, size_px) * ui
		if _claim(_along(place - Vector2(0, size_px * 0.35 * ui), Vector2.RIGHT, wide), 1):
			_write(title, place, 0.0, size_px, Color(Vao.SOFT, alpha * 0.92), 1.0)


func _paint_streets(level: float, window: Rect2) -> void:
	var written := {}
	for label: Dictionary in _labels:
		var main: bool = label["main"]
		if not main and level < SIDE_NAMES:
			return
		var place := to_window(label["at"])
		if not window.has_point(place):
			continue
		var size_px := MAIN_SIZE if main else SIDE_SIZE
		var wide: float = label["wide"] * size_px * ui
		if float(label["length"]) * zoom < wide * 1.05:
			continue
		var again: Array = written.get(label["name"], [])
		if again.any(func(at: Vector2) -> bool: return at.distance_to(place) < AGAIN * ui):
			continue
		var along: Vector2 = label["along"]
		if not _claim(_along(place, along, wide), 0):
			continue
		written[label["name"]] = again + [place]
		var base := place + along.orthogonal() * -size_px * 0.36 * ui
		_write(label["text"], base, along.angle(), size_px, MAIN_NAME if main else SIDE_NAME, 0.8)


# Text centred on its base line, which may lean along a street.
func _write(
	title: String, base: Vector2, turn: float, size_px: int, tone: Color, halo: float
) -> void:
	_marks.draw_set_transform(base, turn, Vector2(ui, ui))
	Vao.text(
		_marks, title, Vector2.ZERO, size_px, tone, HORIZONTAL_ALIGNMENT_CENTER, halo * tone.a, LAND
	)
	_marks.draw_set_transform(Vector2.ZERO)


func _paint_car(at: Vector2) -> void:
	var side := _heading.orthogonal()
	var tip := at + _heading * 24.0 * ui
	var left := at + (side * 17.0 - _heading * 19.0) * ui
	var right := at + (-side * 17.0 - _heading * 19.0) * ui
	var notch := at - _heading * 10.0 * ui
	var outline := PackedVector2Array([tip, left, notch, right, tip, left])
	_marks.draw_polyline(outline, Vao.NIGHT, 7.0 * ui, true)
	# Concave, so it is painted as its two halves.
	Vao.fill(_marks, PackedVector2Array([tip, left, notch]), Vao.INK)
	Vao.fill(_marks, PackedVector2Array([tip, notch, right]), Vao.INK)


func _paint_cross() -> void:
	for pass_wide: float in [7.0, 3.0]:
		var tone := Vao.NIGHT if pass_wide > 5.0 else Vao.INK
		for i in 4:
			var out := Vector2.from_angle(PI * 0.5 * i)
			_marks.draw_line(
				aim + out * 14.0 * ui, aim + out * 32.0 * ui, tone, pass_wide * ui, true
			)


func _sees(place: Vector2) -> bool:
	if not Rect2(Vector2.ZERO, size).has_point(place):
		return false
	return not in_sight.is_valid() or bool(in_sight.call(place))


# The places a line of text covers, or none when a part of it would not be seen.
func _along(place: Vector2, way: Vector2, wide: float) -> Array:
	var out := []
	var steps := maxi(ceili(wide / (CELL * ui * 0.8)), 1)
	for i in steps + 1:
		out.append(place + way * wide * (float(i) / steps - 0.5))
	return out if _sees(out[0]) and _sees(out[-1]) else []


# Takes the cells under these places and `around` more to each side, unless any
# of them belongs to somebody else.
func _claim(places: Array, around: int) -> bool:
	if places.is_empty():
		return false
	var cells := {}
	for place: Vector2 in places:
		var cell := Vector2i((place / (CELL * ui)).floor())
		for x in range(-around, around + 1):
			for y in range(-around, around + 1):
				cells[cell + Vector2i(x, y)] = true
	for cell: Vector2i in cells:
		if _taken.has(cell):
			return false
	_taken.merge(cells)
	return true
