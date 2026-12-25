# A whole menu over a live scene: the names of the pages on top, the strip of pictures
# along the bottom and what the buttons do under it. The owner fills them and paints
# what is its own through `painter`.
extends Control

## The page beside was asked for, by a click, by Q and E or by the shoulder buttons.
signal turned(key: String)

const Vao := preload("res://shared/ui/vao.gd")
const PhotoStrip := preload("res://shared/ui/photo_strip.gd")
const PageTabs := preload("res://shared/ui/page_tabs.gd")
const HintBar := preload("res://shared/ui/hint_bar.gd")

var strip := PhotoStrip.new()
var tabs := PageTabs.new()
var hints := HintBar.new()
## Draws `(on: Control)` between the scene and the strip.
var painter := Callable()
## How dark the top and the bottom of the scene get.
var shade := 1.0


func _init() -> void:
	size = Vao.FRAME
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	for piece: Control in [tabs, strip, hints]:
		add_child(piece)
	tabs.picked.connect(func(key: String) -> void: turned.emit(key))


func _ready() -> void:
	get_viewport().size_changed.connect(_fit)
	_fit()


## Whether `event` asked for the page beside this one.
func turn_page(event: InputEvent) -> bool:
	var side := PageTabs.side_of(event)
	if side == 0 or tabs.get_child_count() < 2:
		return false
	turned.emit(tabs.beside(side))
	return true


func _fit() -> void:
	Vao.fit(self)
	# Glyphs are drawn for the size they have on screen.
	for piece: Control in [tabs, strip, hints]:
		piece.queue_redraw()
		for child: CanvasItem in piece.get_children():
			child.queue_redraw()


func _draw() -> void:
	if shade > 0.0:
		Vao.shade(self, position / scale, shade)
	if painter.is_valid():
		painter.call(self)
