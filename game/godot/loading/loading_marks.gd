# What is written over the film of the loading screen: where the player is going, whose car
# that is, a rev counter that follows the song while the game loads and the credits that
# the map's licences ask for. Drawn on the design frame, like every other screen.
extends Control

const Vao := preload("res://shared/ui/vao.gd")

const LOADING := "CARREGANDO"
## A rev counter of leaning bars: how many, the size of each and where the red starts.
const BARS := 22
const BAR := Vector2(17, 30)
const BAR_STEP := 21.0
const RED_FROM := 17
## How long the name of a car takes to come in, beats.
const NAME_IN := 0.35

## Beat of the film, where the player is going and the name of the car on the screen.
var beat := 0.0
var title := ""
var star := ""
var star_from := 0.0
var credits := PackedStringArray()
## What takes long, when something does.
var notice := ""
## Key and button that leave the film.
var hint := PackedStringArray()


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func follow(now: float) -> void:
	beat = now
	queue_redraw()


func _draw() -> void:
	var share := minf(size.x / Vao.FRAME.x, size.y / Vao.FRAME.y)
	var over := (size / share - Vao.FRAME) * 0.5
	draw_set_transform((size - Vao.FRAME * share) * 0.5, 0.0, Vector2(share, share))
	_shade(over)
	_paint_place()
	_paint_star()
	_paint_credits()


# Dark at the foot, where the words go.
func _shade(over: Vector2) -> void:
	var low := Vao.FRAME.y + over.y
	var wide := Vector2(-over.x, Vao.FRAME.x + over.x)
	for band: Array in [[700.0, 900.0, 0.0, 0.62], [900.0, low, 0.62, 0.86]]:
		var above := Color(Vao.SHADE, band[2])
		var below := Color(Vao.SHADE, band[3])
		draw_polygon(
			PackedVector2Array(
				[
					Vector2(wide.x, band[0]),
					Vector2(wide.y, band[0]),
					Vector2(wide.y, band[1]),
					Vector2(wide.x, band[1])
				]
			),
			PackedColorArray([above, above, below, below])
		)


func _paint_place() -> void:
	Vao.text(self, title.to_upper(), Vector2(96, 912), 76, Vao.INK)
	Vao.text(self, LOADING, Vector2(98, 964), 27, Vao.SOFT)
	var from := 98.0 + Vao.width(LOADING, 27) + 26.0
	# The needle jumps on the beat and falls until the next one.
	var level := 0.34 + 0.66 * exp(-fposmod(beat, 1.0) * 2.1)
	level -= 0.05 * fposmod(beat * 8.0, 1.0)
	for i in BARS:
		var on := float(i) / BARS < level
		var tone := Vao.HOT if i >= RED_FROM else Vao.PRIMARY
		var at := Vector2(from + i * BAR_STEP, 939)
		Vao.plate(self, at, BAR, tone if on else Color(Vao.INK, 0.13))
	if not notice.is_empty():
		Vao.text(self, notice, Vector2(98, 1004), 23, Vao.MUTED)


func _paint_star() -> void:
	var right := HORIZONTAL_ALIGNMENT_RIGHT
	if not star.is_empty():
		var share := smoothstep(0.0, NAME_IN, beat - star_from)
		var wide := Vao.width(star, 40) + 58.0
		var at := Vector2(1824.0 - wide + (1.0 - share) * 90.0, 862)
		Vao.plate(self, at, Vector2(wide, 58), Color(Vao.PRIMARY, share))
		Vao.text(self, star, at + Vector2(31, 43), 40, Color(Vao.ON_PRIMARY, share))
	if hint.size() == 3:
		var x := 1824.0 - Vao.width(hint[2], 25)
		Vao.text(self, hint[2], Vector2(1824, 964), 25, Vao.INK, right)
		x -= Vao.key_wide(hint[1], true) + 12.0
		Vao.key_cap(self, hint[1], Vector2(x, 938), true)
		x -= Vao.key_wide(hint[0]) + 8.0
		Vao.key_cap(self, hint[0], Vector2(x, 938))


func _paint_credits() -> void:
	var font := Vao.body()
	var y := 1056.0
	for i in range(credits.size() - 1, -1, -1):
		var wide := font.get_string_size(credits[i], HORIZONTAL_ALIGNMENT_LEFT, -1, 15).x
		draw_string(
			font,
			Vector2(98, y),
			credits[i],
			HORIZONTAL_ALIGNMENT_LEFT,
			minf(wide + 1.0, 1724.0),
			15,
			Vao.MUTED
		)
		y -= 20.0
