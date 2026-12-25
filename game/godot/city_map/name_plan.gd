# Who shows from which zoom on the big map. Everything written there has one place
# in the world and keeps its size on screen, so two of them that do not touch at
# one zoom never touch again closer up. That turns "what fits" into one number
# for each, worked out once: the zoom it comes in at. Nothing is decided while
# the map moves, so nothing can swap places or blink.
# Sizes are frame pixels and zooms are frame pixels per metre.
extends RefCounted

## Closer than the closest look: never shows.
const NEVER := 1e6
## Room left around everything.
const GAP := Vector2(4, 3)
## The farthest look there is a reason to plan for.
const FARTHEST := 0.12
## The same name again only this far away.
const AGAIN := 300.0
const CELL_M := 300.0

var at := PackedVector2Array()
## Half the size, the way the longer side runs and how far off the place it is.
var half := PackedVector2Array()
var way := PackedVector2Array()
var shift := PackedVector2Array()
## The zoom it comes in at.
var from := PackedFloat32Array()
## Who gives way: the lower one.
var weight := PackedInt32Array()

var _reach := PackedFloat32Array()
var _widest := 0.0
var _closest := 1.0
var _cells: Dictionary[Vector2i, Array] = {}
## How many were there when the plan was kept, and what they were worth.
var _kept := 0
var _kept_from := PackedFloat32Array()


func _init(closest: float) -> void:
	_closest = closest


func size() -> int:
	return at.size()


## Something that wants to show from `first` on. Nobody gives way to it yet.
func add(
	place: Vector2, half_size: Vector2, along: Vector2, off: Vector2, first: float, worth: int
) -> int:
	at.append(place)
	half.append(half_size + GAP)
	way.append(along)
	shift.append(off)
	from.append(maxf(first, FARTHEST))
	weight.append(worth)
	_reach.append((half_size + GAP).length() + off.length())
	return at.size() - 1


## Finds the zoom from which `i` touches nobody who is there already.
func fit(i: int) -> void:
	var span := (_reach[i] + _widest) / from[i]
	var here := at[i]
	var low := Vector2i(((here - Vector2(span, span)) / CELL_M).floor())
	var high := Vector2i(((here + Vector2(span, span)) / CELL_M).floor())
	for x in range(low.x, high.x + 1):
		for y in range(low.y, high.y + 1):
			for j: int in _cells.get(Vector2i(x, y), []):
				if _touches(i, j):
					from[i] = maxf(from[i], apart(i, j))


## From here on the others give way to `i`.
func settle(i: int) -> void:
	if from[i] > _closest:
		from[i] = NEVER
		return
	_widest = maxf(_widest, _reach[i])
	var cell := Vector2i((at[i] / CELL_M).floor())
	if not _cells.has(cell):
		_cells[cell] = []
	_cells[cell].append(i)


## Settles the places where one name can be written: the one that comes in first,
## the most central when they are alike, then the others around it. `minding`
## are things that come after and that it would rather not send away. Tells which
## one comes in first.
func settle_name(places: Array, minding: Array = []) -> int:
	var middle := Vector2.ZERO
	for i: int in places:
		fit(i)
		middle += at[i] / places.size()
	var far := 1.0
	for i: int in places:
		far = maxf(far, at[i].distance_to(middle))
	var harm := {}
	for i: int in places:
		harm[i] = 0.0
		for j: int in minding:
			if _touches(i, j):
				harm[i] += maxf(minf(apart(i, j), _closest) - from[j], 0.0)
	var left := places.duplicate()
	var winner := -1
	while not left.is_empty():
		var best := -1
		var least := INF
		for i: int in left:
			var cost := from[i] * (1.0 + 0.25 * at[i].distance_to(middle) / far) + harm[i] as float
			if cost < least:
				least = cost
				best = i
		left.erase(best)
		winner = best if winner < 0 else winner
		settle(best)
		if from[best] >= NEVER:
			continue
		for i: int in left:
			from[i] = maxf(from[i], AGAIN / maxf(at[i].distance_to(at[best]), 0.1))
			if _touches(i, best):
				from[i] = maxf(from[i], apart(i, best))
	return winner


## What comes after this can be thrown away with `restore`.
func keep() -> void:
	_kept = at.size()
	_kept_from = from.duplicate()


func restore() -> void:
	from = _kept_from.duplicate()
	at.resize(_kept)
	half.resize(_kept)
	way.resize(_kept)
	shift.resize(_kept)
	weight.resize(_kept)
	_reach.resize(_kept)


## Puts `i` among all the others: it waits for whoever is worth more, and whoever
## is worth less waits for it.
func squeeze_in(i: int) -> void:
	for turn in 2:
		for j in i:
			if from[j] >= NEVER or (weight[j] >= weight[i]) != (turn == 0):
				continue
			if not _touches(i, j):
				continue
			if turn == 0:
				from[i] = maxf(from[i], apart(i, j))
			else:
				from[j] = maxf(from[j], apart(i, j))


# Whether they could be on top of each other the first time both show.
func _touches(i: int, j: int) -> bool:
	var both := maxf(from[i], from[j])
	var room := (_reach[i] + _reach[j]) / both
	return at[i].distance_squared_to(at[j]) < room * room


## The zoom from which two leaning boxes stay apart: the best of the four sides
## that could run between them.
func apart(i: int, j: int) -> float:
	var gap := at[j] - at[i]
	var off := shift[j] - shift[i]
	var best := NEVER
	for axis: Vector2 in [way[i], way[i].orthogonal(), way[j], way[j].orthogonal()]:
		var room := _span(i, axis) + _span(j, axis)
		var far := gap.dot(axis)
		var push := off.dot(axis)
		if absf(far) < 0.01:
			if absf(push) >= room:
				return 0.0
			continue
		best = minf(best, maxf((room - push * signf(far)) / absf(far), 0.0))
	return best


func _span(i: int, axis: Vector2) -> float:
	return half[i].x * absf(way[i].dot(axis)) + half[i].y * absf(way[i].cross(axis))
