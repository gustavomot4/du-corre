# One card of a PhotoStrip: a picture that leans like the brand's band, with a name.
# The one in turn grows, gets its colours back and wears the blue band. The strip sets
# `grown`; the card only draws itself. It is a plain button for clicks, focus and screen
# readers.
extends Button

const Vao := preload("res://shared/ui/vao.gd")
## Size at rest and in turn, on the design frame.
const SMALL := Vector2(248, 236)
const BIG := Vector2(540, 340)
## A swatch of a colour chart is narrower at rest.
const CHIP := Vector2(116, 200)
const BIG_CHIP := Vector2(470, 280)
const BAND := 92.0
const EDGE := 6.0
const TITLE := Vector2i(32, 60)
const NOTE := Vector2i(25, 38)
const LEAST_TITLE := 23
## How much of the picture's light is left at rest.
const REST := 0.62
## Something cut out, such as a wheel: its side at rest and in turn, and how far it
## sticks out of the top.
const CUTOUT := Vector2(164, 330)
const CUTOUT_TOP := Vector2(14, -66)
const PLATE_TOP := Color("39465c")
const PLATE_REST := Color("252b36")
const PLATE_ON := Color("24405f")

var title := ""
## A Texture2D, a painter `(on: CanvasItem, area: Rect2)`, a Color, or null.
var picture: Variant
## The part of the picture that must stay in sight when it is cropped, 0..1.
var focus := Vector2(0.5, 0.5)
## How much closer than the whole picture.
var zoom := 1.0
## Whether the picture is a thing on nothing instead of a scene.
var cutout := false
var chip := false
## The colour of its band in turn: `Vao.DANGER` is for races and risks.
var band_tone := Vao.PRIMARY
## Something small over the picture of the card in turn: a painter
## `(on: CanvasItem, area: Rect2, share: float)`, or nothing.
var over := Callable()
## Something with light of its own, such as an instrument, stays bright at rest.
var glows := false
## What it gives up at rest for all of its strip to fit.
var narrower := 0.0
## What `note` says about it: `{text, tone, on}`. `on` marks what the car has now.
var note := {}
## Turns the value of the card with up and down; empty for the ones that only open.
var turn := Callable()
var grown := 0.0:
	set(value):
		if not is_equal_approx(value, grown):
			grown = value
			queue_redraw()


func _init() -> void:
	# The name is painted; the text stays for screen readers.
	clip_text = true
	for state: String in ["normal", "hover", "pressed", "focus", "disabled", "hover_pressed"]:
		add_theme_stylebox_override(state, StyleBoxEmpty.new())
	for tint: String in [
		"font_color",
		"font_hover_color",
		"font_pressed_color",
		"font_focus_color",
		"font_hover_pressed_color"
	]:
		add_theme_color_override(tint, Color.TRANSPARENT)


func rest_size() -> Vector2:
	return CHIP if chip else SMALL - Vector2(narrower, 0.0)


func full_size() -> Vector2:
	return BIG_CHIP if chip else BIG


func _has_point(point: Vector2) -> bool:
	var lean := (size.y - point.y) * Vao.SLANT
	return (
		Rect2(Vector2.ZERO, size).has_point(point)
		and (point.x >= lean and point.x <= size.x - size.y * Vao.SLANT + lean)
	)


func _draw() -> void:
	var inset := EDGE * grown
	if grown > 0.0:
		Vao.plate(self, Vector2.ZERO, size, Color(Vao.INK, grown))
	var margin := Vector2(inset * (1.0 + Vao.SLANT), inset)
	var area := Rect2(margin, size - margin * 2.0)
	_paint_ground(area)
	_paint_picture(area)
	if over.is_valid() and grown > 0.0:
		over.call(self, area, grown)
	if not chip:
		_paint_fade(area)
	_paint_name(area)
	# The clipped edge of a picture is a staircase; a dark line hides it.
	if grown < 1.0:
		var lean := size.y * Vao.SLANT
		var tone := Color(Vao.SHADE, 0.9 * (1.0 - grown))
		draw_line(Vector2(lean, 0), Vector2(0, size.y), tone, 2.5, true)
		draw_line(Vector2(size.x, 0), Vector2(size.x - lean, size.y), tone, 2.5, true)


func _paint_ground(area: Rect2) -> void:
	var top := PLATE_REST.lerp(PLATE_TOP, grown)
	if note.get("on", false):
		top = PLATE_ON.lerp(PLATE_TOP, grown * 0.5)
	_quad(area, 0.0, 1.0, top, Vao.CARD)


func _paint_picture(area: Rect2) -> void:
	var light := lerpf(0.95 if glows else REST, 1.0, grown)
	if picture is Color:
		var tone: Color = picture
		_quad(area, 0.0, 1.0, tone.lerp(Color.WHITE, 0.12), tone)
		if tone.get_luminance() < 0.05:
			Vao.outline(self, area, Color(Vao.MUTED, 0.5))
	elif picture is Callable:
		var lean := area.size.y * Vao.SLANT
		var inside := area.grow_individual(-lean * 0.6, -14.0, -lean * 0.6, 0.0)
		inside.size.y = area.size.y - lerpf(66.0, BAND, grown) - 18.0
		(picture as Callable).call(self, inside)
	elif picture is Texture2D and cutout:
		var side := lerpf(CUTOUT.x, CUTOUT.y, grown)
		var at := Vector2((size.x - side) * 0.5, lerpf(CUTOUT_TOP.x, CUTOUT_TOP.y, grown))
		draw_texture_rect(picture, Rect2(at, Vector2(side, side)), false)
	elif picture is Texture2D:
		_paint_photo(area, Color(light, light, light))


# Fills the leaning shape with the middle of the picture, however it is cropped.
func _paint_photo(area: Rect2, tone: Color) -> void:
	var photo: Texture2D = picture
	var whole := photo.get_size()
	if whole.x < 1.0 or whole.y < 1.0:
		return
	var scale_up := maxf(area.size.x / whole.x, area.size.y / whole.y) * zoom
	var seen := area.size / scale_up / whole
	var from := (Vector2.ONE - seen) * focus
	var shape := _leaning(area, 0.0, 1.0)
	var uvs := PackedVector2Array()
	for point in shape:
		uvs.append(from + (point - area.position) / area.size * seen)
	draw_colored_polygon(shape, tone, uvs, photo)


# The dark that carries the name of a card at rest.
func _paint_fade(area: Rect2) -> void:
	if grown >= 1.0:
		return
	var strong := Color(Vao.NIGHT, 0.94 * (1.0 - grown))
	_quad(area, 0.4, 0.82, Color(Vao.NIGHT, 0.0), strong)
	_quad(area, 0.82, 1.0, strong, strong)


func _paint_name(area: Rect2) -> void:
	var small := clampf(1.0 - grown * 2.4, 0.0, 1.0)
	if small > 0.0 and not chip:
		_paint_rest(small)
	if small > 0.0 and chip and note.get("on", false):
		var at := Vector2(area.position.x + 14.0, area.end.y - 26.0)
		Vao.plate(self, at, Vector2(area.size.x - area.size.y * Vao.SLANT - 18.0, 9), Vao.INK)
	var big := clampf(grown * 2.4 - 1.4, 0.0, 1.0)
	if grown <= 0.0:
		return
	var tall := BAND * grown
	var from := (area.size.y - tall) / area.size.y
	_quad(area, from, 1.0, Color(band_tone, grown), Color(band_tone, grown))
	if big <= 0.0:
		return
	var words := str(note.get("text", ""))
	var lean := BAND * Vao.SLANT
	var middle := area.position.x + (area.size.x - area.size.y * Vao.SLANT + lean) * 0.5
	var room := area.size.x - area.size.y * Vao.SLANT - lean - 40.0
	if turn.is_valid():
		room -= 70.0
	var gap := 24.0 if not words.is_empty() else 0.0
	var sizes := TITLE
	var said := NOTE
	while (
		Vao.width(title, sizes.y) + gap + Vao.width(words, said.y) > room
		and sizes.y > LEAST_TITLE + 5
	):
		sizes.y -= 2
		said.y = mini(said.y, maxi(int(sizes.y * 0.68), LEAST_TITLE))
	var wide := Vao.width(title, sizes.y) + gap + Vao.width(words, said.y)
	var base := area.end.y - BAND * 0.5 + sizes.y * 0.35
	var at := Vector2(middle - wide * 0.5, base)
	var tone := Color(Vao.ON_PRIMARY, big)
	Vao.text(self, title, at, sizes.y, tone)
	Vao.text(self, words, at + Vector2(wide - Vao.width(words, said.y), 0), said.y, tone)
	if turn.is_valid():
		for side: float in [-1.0, 1.0]:
			_paint_turn(Vector2(middle + side * (wide * 0.5 + 36.0), base), side, tone)


# Up on the left, down on the right: what the arrows do to the value.
func _paint_turn(at: Vector2, side: float, tone: Color) -> void:
	var middle := at - Vector2(0, TITLE.y * 0.34)
	var tip := middle + Vector2(0, side * 9.0)
	var back := middle - Vector2(0, side * 7.0)
	Vao.fill(self, PackedVector2Array([tip, back - Vector2(12, 0), back + Vector2(12, 0)]), tone)


func _paint_rest(alpha: float) -> void:
	var lean := size.y * Vao.SLANT
	var middle := (size.x - lean) * 0.5 + 6.0
	var room := size.x - lean - 26.0
	var words := str(note.get("text", ""))
	var center := HORIZONTAL_ALIGNMENT_CENTER
	var base := size.y - 24.0
	if not words.is_empty():
		var fit := NOTE.x
		while fit > 20 and Vao.width(words, fit) > room:
			fit -= 1
		var tone: Color = note.get("tone", Vao.MUTED)
		Vao.text(self, words, Vector2(middle, size.y - 18.0), fit, Color(tone, alpha), center)
		base -= 28.0
	var ink := Color(Vao.INK, alpha)
	var rows := _rows(room)
	for i in rows.size():
		var up := (rows.size() - 1 - i) * 29.0
		var lift := up * Vao.SLANT
		var fit := TITLE.x if rows.size() == 1 else 27
		while fit > LEAST_TITLE and Vao.width(rows[i], fit) > room:
			fit -= 1
		Vao.text(
			self,
			Vao.shorten(rows[i], fit, room),
			Vector2(middle + lift, base - up),
			fit,
			ink,
			center
		)


# The name, in two lines when one is too narrow.
func _rows(room: float) -> PackedStringArray:
	var words := title.split(" ", false)
	if words.size() < 2 or Vao.width(title, LEAST_TITLE + 3) <= room:
		return PackedStringArray([title])
	var best := PackedStringArray([title])
	var least := INF
	for i in range(1, words.size()):
		var rows := PackedStringArray([" ".join(words.slice(0, i)), " ".join(words.slice(i))])
		var wide := maxf(Vao.width(rows[0], 27), Vao.width(rows[1], 27))
		if wide < least:
			least = wide
			best = rows
	return best


func _leaning(area: Rect2, from: float, to: float) -> PackedVector2Array:
	var lean := area.size.y * Vao.SLANT
	var top := area.position.y + area.size.y * from
	var low := area.position.y + area.size.y * to
	return PackedVector2Array(
		[
			Vector2(area.position.x + lean * (1.0 - from), top),
			Vector2(area.end.x - lean * from, top),
			Vector2(area.end.x - lean * to, low),
			Vector2(area.position.x + lean * (1.0 - to), low)
		]
	)


# A slice of the card, `from` and `to` of its height, from one colour to another.
func _quad(area: Rect2, from: float, to: float, above: Color, below: Color) -> void:
	draw_polygon(_leaning(area, from, to), PackedColorArray([above, above, below, below]))
