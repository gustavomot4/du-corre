# Gets the graphics card ready to draw the streets, behind the curtain. Leaves by itself.
#
# Whoever is drawn before its shaders are built holds the main thread until they are, and
# so does whoever asks for something from the threads that build them: the first time after
# a new version of the game, single frames took 20 s. So the streets are looked at for one
# frame, and not again until the card has built all that this frame asked for, over and
# over until a look asks for nothing new. In between only the film is drawn.
#
# The first looks see nothing: with the streets in the tree, that is enough for the engine
# to ask for most of it. Then come the kinds of light, for the shaders of the whole city
# change with those in sight: one that throws a picture, like a headlight, and one that
# shines as an area, like a shop window. The mirror of the car's paint has shaders of its
# own, so it goes last, and blind first too.
extends Node3D

const ShaderQueue := preload("res://shared/graphics/shader_queue.gd")
## What each look is for: whether the camera sees, whether the mirrors draw and see, and
## the headlight and the shop window that are lit. Windows are never lit without
## headlights: both wait for the dark.
const STEPS := [
	{"sees": false},
	{"sees": true},
	{"sees": true, "beam": true, "window": true},
	{"sees": true, "beam": true},
	{"sees": true, "mirror": true},
	{"sees": true, "mirror": true, "mirror_sees": true},
]
## A mirror draws one of its six sides in each frame, and then blurs them.
const MIRROR_FRAMES := 9
const AHEAD_M := 6.0
## Looks at the same thing, at most: something may ask for more in every frame.
const LOOKS := 5
const QUIET_FRAMES := 2

## Whoever has lights of these kinds goes dark meanwhile.
var others: Array[Node3D] = []
## Reflection probes on the same streets: they only see when the camera does.
var mirrors: Array[Node3D] = []
## Answers whether something is still missing from the streets: nothing is lit before.
var is_early := Callable()

var _shaders := ShaderQueue.new()
var _lit: Array[Light3D] = []
var _shown: Array[Node3D] = []
# What each eye saw before it was blinded.
var _saw := {}
var _step := 0
var _looks := 0
var _asked := 0
# Frames left of this look.
var _looking := 0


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
	_shaders.quiet_frames = QUIET_FRAMES
	_draw(false)


func _process(_delta: float) -> void:
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	global_transform = camera.global_transform
	if _looking > 0:
		_looking -= 1
		if _looking > 0:
			return
		_draw(false)
		_looks += 1
		if ShaderQueue.asked_so_far() == _asked or _looks >= LOOKS:
			_looks = 0
			_step += 1
		return
	if (is_early.is_valid() and bool(is_early.call())) or not _shaders.is_empty():
		return
	if _step >= STEPS.size():
		queue_free()
		return
	var step: Dictionary = STEPS[_step]
	_let_see(camera, step["sees"])
	_go_dark()
	_lit[0].visible = step.has("beam")
	_lit[1].visible = step.has("window")
	for mirror in mirrors:
		_let_see(mirror, step.has("mirror_sees"))
		mirror.visible = step.has("mirror")
	_asked = ShaderQueue.asked_so_far()
	_looking = MIRROR_FRAMES if step.has("mirror") and not mirrors.is_empty() else 1
	_draw(true)


func _exit_tree() -> void:
	_shaders.leave()
	for eye: Variant in _saw:
		if is_instance_valid(eye):
			(eye as Node3D).set("cull_mask", _saw[eye])
	for one in _shown + mirrors:
		if is_instance_valid(one):
			one.visible = true
	_draw(true)


func _draw(on: bool) -> void:
	get_viewport().disable_3d = not on
	if not on:
		for mirror in mirrors:
			mirror.visible = false


func _let_see(eye: Node3D, on: bool) -> void:
	if not _saw.has(eye):
		_saw[eye] = eye.get("cull_mask")
	eye.set("cull_mask", _saw[eye] if on else 0)


func _go_dark() -> void:
	for one in others:
		if one.visible:
			one.visible = false
			_shown.append(one)
