# Pictures drawn by dc-surfaces for the whole game, piled in one texture. They are drawn
# once, on other threads, and kept for whoever comes next.
extends RefCounted

const SideWork := preload("res://shared/side_work.gd")

var _start: Callable
var _sheets: Texture2DArray
var _drawing: DcSurfaces
var _piling: SideWork.Work


## `start` gets a DcSurfaces and tells it what to draw.
func _init(start: Callable) -> void:
	_start = start


## Starts to draw them.
func begin() -> void:
	if _sheets == null and _drawing == null and _piling == null:
		_drawing = DcSurfaces.new()
		_start.call(_drawing)


## Whether they are done. Each time it asks, the work goes one step further, away from
## the main thread. Without a `begin` they never are.
func is_ready() -> bool:
	if _drawing != null and _drawing.is_drawn():
		_piling = SideWork.begin(_pile.bind(_drawing.take()))
		_drawing = null
	return _piling != null and _piling.is_done()


## All of them in one texture. Waits for what is still being drawn.
func all() -> Texture2DArray:
	begin()
	if _drawing != null:
		_piling = SideWork.begin(_pile.bind(_drawing.take()))
		_drawing = null
	SideWork.wait(_piling)
	return _sheets


func _pile(pictures: Array[Image]) -> void:
	var made := Texture2DArray.new()
	if made.create_from_images(pictures) == OK:
		_sheets = made
