# What the player's car mirrors: the street around it, taken from the middle of the
# car, without the car. The traffic close by borrows the same picture.
extends ReflectionProbe

## STILL shows the sky only. SLOW draws one side of the street in each frame and starts
## over. LIVE draws all six in every frame.
enum Pace { STILL, SLOW, LIVE }

## The player's car is only on this layer: every camera sees it, the mirror does not.
const CAR_LAYER := 1 << 1
## Who else may use the picture, on top of the layer it already is on.
const SHINY_LAYER := 1 << 2
## With several people at one computer each car has a layer of its own from here on, so
## that a screen can leave one out; no mirror sees any of them.
const FIRST_SEAT_LAYER := 1 << 8
const SEAT_LAYERS := 0xFFF00
const HEIGHT_M := 0.95
const REACH_M := 130.0
## Cars this far around use it too, m.
const SHARED_M := 26.0
## Frames between two drawings of SLOW: six sides, and some to blur them.
const EVERY := 14
## Moving the probe is what makes it draw again. Too little to be seen, m.
const NUDGE_M := 0.002

var pace := Pace.STILL:
	set(value):
		pace = value
		visible = pace != Pace.STILL
		update_mode = UPDATE_ALWAYS if pace == Pace.LIVE else UPDATE_ONCE

var _wait := 0


func _ready() -> void:
	position = Vector3.UP * HEIGHT_M
	size = Vector3(SHARED_M, 12.0, SHARED_M)
	blend_distance = 4.0
	max_distance = REACH_M
	mesh_lod_threshold = 6.0
	cull_mask = 0xFFFFF & ~(CAR_LAYER | SEAT_LAYERS)
	reflection_mask = CAR_LAYER | SHINY_LAYER | SEAT_LAYERS
	# The streets have their own light: this is only for what shines.
	ambient_mode = AMBIENT_DISABLED
	_claim(get_parent())
	get_parent().child_entered_tree.connect(_claim)


func _process(_delta: float) -> void:
	if pace != Pace.SLOW:
		return
	_wait -= 1
	if _wait <= 0:
		_wait = EVERY
		position.y = HEIGHT_M + (NUDGE_M if position.y < HEIGHT_M + NUDGE_M * 0.5 else 0.0)


# Meshes that sit on another layer on purpose, such as the cabin's, stay there.
func _claim(part: Node) -> void:
	for node: Node in part.find_children("*", "GeometryInstance3D", true, false) + [part]:
		var shape := node as GeometryInstance3D
		if shape != null and shape.layers == 1:
			shape.layers = CAR_LAYER
