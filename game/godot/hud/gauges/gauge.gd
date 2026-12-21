# Base of the speedometers. Each one draws in a 1920 x 1080 frame that the HUD
# scales and pins to the bottom of the window.
extends Control

const Vao := preload("res://shared/ui/vao.gd")
const DriveState := preload("res://hud/drive_state.gd")

## Where the frame is pinned when the window is not 16:9.
var centered := false
## How far the box maps rise to clear this gauge, in frame pixels.
var map_lift := 0.0
## Distance from the middle to the window's edge, in frame pixels.
var half_width := 960.0

var _shown := []


## Shows the state, drawing again only when `_key(state)` changed.
func show_state(state: DriveState) -> void:
	_move(state)
	var key := _key(state)
	if key != _shown:
		_shown = key
		_redraw(state)


func _key(_state: DriveState) -> Array:
	return []


## Cheap per-frame motion, such as a needle angle.
func _move(_state: DriveState) -> void:
	pass


func _redraw(_state: DriveState) -> void:
	pass
