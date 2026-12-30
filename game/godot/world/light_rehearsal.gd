# The shaders of the whole city change with the kinds of light in sight: one that
# throws a picture, like a headlight, and one that shines as an area, like a shop
# window. The graphics card draws the walls black while it builds the ones it lacks,
# so the mixes the game has are lit once, behind the curtain. Leaves by itself.
extends Node3D

## The headlight and the shop window of each mix. Windows are never lit without
## headlights: both wait for the dark.
const MIXES := [[false, false], [true, true], [true, false]]
## Frames for the streets to fill before the first, and for each of them.
const SETTLE := 15
const EACH := 5
const AHEAD_M := 6.0

## Whoever has lights of these kinds goes dark meanwhile.
var others: Array[Node3D] = []
## Answers whether something is still missing from the streets: nothing is lit before.
var is_early := Callable()

var _lit: Array[Light3D] = []
var _shown: Array[Node3D] = []
var _frame := 0


func _ready() -> void:
	# The settings change the graphics with the game paused.
	process_mode = Node.PROCESS_MODE_ALWAYS
	var beam := SpotLight3D.new()
	beam.light_projector = GradientTexture2D.new()
	var window := AreaLight3D.new()
	_lit = [beam, window]
	for light in _lit:
		light.position.z = -AHEAD_M
		light.visible = false
		add_child(light)


func _process(_delta: float) -> void:
	var camera := get_viewport().get_camera_3d()
	if camera == null or (is_early.is_valid() and bool(is_early.call())):
		return
	global_transform = camera.global_transform
	var step := (_frame - SETTLE) / float(EACH)
	_frame += 1
	if step < 0.0 or step != floorf(step):
		return
	if step == 0.0:
		_shown = others.filter(func(one: Node3D) -> bool: return one.visible)
		for one in _shown:
			one.visible = false
	if step >= MIXES.size():
		_bring_back()
		queue_free()
		return
	for kind in _lit.size():
		_lit[kind].visible = MIXES[int(step)][kind]


func _exit_tree() -> void:
	_bring_back()


func _bring_back() -> void:
	for one in _shown:
		if is_instance_valid(one):
			one.visible = true
	_shown.clear()
