# The window cut in up to four, each piece a viewport over the same world. The main one
# stops drawing in three dimensions while this is in the tree.
extends CanvasLayer

const MOST := 4
const GAP_PX := 4.0
const NIGHT := Color("0b0d12")

## One for each person, there from the start. What a person sees goes inside: their camera
## and the sheets of their screen.
var screens: Array[SubViewport] = []

var _boxes: Array[SubViewportContainer] = []
var _count := MOST
var _back := ColorRect.new()


func _init() -> void:
	layer = -1
	_back.color = NIGHT
	_back.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(_back)
	for i in MOST:
		var box := SubViewportContainer.new()
		box.name = "Box%d" % (i + 1)
		box.stretch = true
		box.mouse_filter = Control.MOUSE_FILTER_IGNORE
		var screen := SubViewport.new()
		screen.name = "Screen"
		screen.handle_input_locally = false
		screen.audio_listener_enable_3d = true
		box.add_child(screen)
		add_child(box)
		_boxes.append(box)
		screens.append(screen)


func _enter_tree() -> void:
	var main := get_viewport()
	for screen in screens:
		screen.world_3d = main.find_world_3d()
		screen.screen_space_aa = main.screen_space_aa
	main.disable_3d = true
	main.size_changed.connect(_place)


func _ready() -> void:
	_place()


func _exit_tree() -> void:
	get_viewport().disable_3d = false
	get_viewport().size_changed.disconnect(_place)


## Shows the first `count` screens. Two people get one above the other, because a track is
## wide; three leave the last quarter free, which `cell(3)` tells.
func arrange(count: int) -> void:
	_count = clampi(count, 1, MOST)
	_place()


## The part of the window of a screen, and of the quarter that three people leave.
func cell(index: int) -> Rect2:
	var whole := get_viewport().get_visible_rect().size
	if _count == 1:
		return Rect2(Vector2.ZERO, whole)
	if _count == 2:
		var half := Vector2(whole.x, (whole.y - GAP_PX) * 0.5)
		return Rect2(Vector2(0.0, index * (half.y + GAP_PX)), half)
	var quarter := (whole - Vector2.ONE * GAP_PX) * 0.5
	var at := Vector2(index % 2, floorf(index * 0.5)) * (quarter + Vector2.ONE * GAP_PX)
	return Rect2(at, quarter)


## Whether a screen is on the right half of the window.
func on_the_right(index: int) -> bool:
	return _count > 2 and index % 2 == 1


func _place() -> void:
	_back.size = get_viewport().get_visible_rect().size
	for i in MOST:
		var box := _boxes[i]
		box.visible = i < _count
		if box.visible:
			var area := cell(i)
			box.position = area.position.round()
			box.size = area.size.round()
