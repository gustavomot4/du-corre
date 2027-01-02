# Keeps the game at 60 frames a second where the graphics card cannot draw the chosen level
# of GRÁFICOS: first with fewer points than the level asks for, never below those of the
# screen, then with a mirror of the street that no longer draws all its sides at once. It
# gives them back where there is room again.
extends RefCounted

## What each step leaves of the extra points per side, and whether the mirror stays live.
const STEPS: Array[Vector2] = [
	Vector2(1.0, 1.0), Vector2(0.5, 1.0), Vector2(0.0, 1.0), Vector2.ZERO
]
const FRAME_MS := 1000.0 / 60.0
## Later than this on average and it is not the clock of the screen any more, ms.
const LATE_MS := FRAME_MS + 0.9
## Less than this part of a late frame spent by the card, and it is the game that weighs:
## a plainer picture would not help.
const CARD_SHARE := 0.6
## The next step up has to fit in this much, or the picture would go back and forth, ms.
const ROOM_MS := 13.5
## Drawing with other measures costs a frame: soon when it is late, seldom otherwise, s.
const DOWN_S := 1.5
const UP_S := 8.0
const MOST_UP_S := 120.0
## A single long frame is a hitch, not the weight of the picture, ms.
const HITCH_MS := 80.0

var step := 0

var _late := 0.0
var _easy := 0.0
var _frame := FRAME_MS
var _card := 0.0
## How long it has to be easy. Longer after each step down: a street that only just fits
## would have the picture change all the time.
var _wait := UP_S


## How many points per side to draw, of a level that asks for `full` for each of the screen.
func pixels(full: float) -> float:
	return full if full <= 1.0 else lerpf(1.0, full, STEPS[step].x)


func is_mirror_live() -> bool:
	return STEPS[step].y > 0.0


func reset() -> void:
	step = 0
	_wait = UP_S
	_forget()


## Takes one more frame: how long it took and how much of it was the card's, ms. `full` is
## what the level asks for. True when the step has changed.
func follow(frame_ms: float, card_ms: float, full: float) -> bool:
	if frame_ms > HITCH_MS:
		return false
	_frame = lerpf(_frame, frame_ms, 0.06)
	_card = lerpf(_card, card_ms, 0.06)
	var last := STEPS.size() - 1
	var late := _frame > LATE_MS and _card > _frame * CARD_SHARE
	_late = _late + frame_ms / 1000.0 if late else 0.0
	_easy = _easy + frame_ms / 1000.0 if step > 0 and _next_card_ms(full) < ROOM_MS else 0.0
	if _late > DOWN_S and step < last:
		step += 1
		_wait = minf(_wait * 2.0, MOST_UP_S)
	elif _easy > _wait:
		step -= 1
	else:
		return false
	_forget()
	return true


# What the card would take one step up, if all its work were points.
func _next_card_ms(full: float) -> float:
	var wide := lerpf(1.0, full, STEPS[step - 1].x) / pixels(full)
	return _card * wide * wide


func _forget() -> void:
	_late = 0.0
	_easy = 0.0
	_frame = FRAME_MS
