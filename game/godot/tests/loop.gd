# Headless test of the big loop: the autopilot goes from the old centre to the Tietê,
# along it to the Cebolão and down the Marginal Pinheiros, and back the other way. It
# fails like tests/city.gd does, and if the map has no way between two places.
# It needs the whole map: osm-import build.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/loop.gd
#      -- map=<folder of any area> kmh=110 streets=<some of WAYS, with ; between>
extends "res://tests/city.gd"

## From one place to another, m, along the fastest streets.
const WAYS := {
	"Luz, to the Tietê": [2330, -2600, 2640, -4900],
	"Tietê, to the Cebolão": [2300, -4860, -9150, -4300],
	"Cebolão, to the Marginal Pinheiros": [-9150, -4300, -4852, 1000],
	"Marginal Pinheiros, to the Cebolão": [-4634, 1000, -9000, -3900],
	"Cebolão, to the Tatuapé": [-9000, -3900, 7300, -3900],
	"Tietê, to the Luz": [2620, -5000, 2330, -2500],
	"Tatuapé, to the Radial": [6500, -3450, 7550, -2300],
	"Bandeirantes, to the Tietê": [-6771, -6040, -5000, -5930],
	"Marginal, to the Rodoanel": [-4300, -5900, -10615, -14062],
	"Bandeirantes, all the way back": [-10689, -14345, -5000, -5930],
	"Marginal, to the top of the Jaraguá": [-4300, -5900, -11240, -11600],
	"Marginal, to the Largo da Matriz": [-2500, -5760, -4318, -6652],
	"Marginal, to the Brasilândia": [-2500, -5760, -2343, -10443],
}
## A metre of any other street counts as this many of an expressway.
const SLOW := 1.7
## The driver has no hands for a corner sharper than this cosine, and goes around, m.
const SHARP := 0.0
const AROUND_M := 1500.0
## The way ends this near to where it should, m.
const NEAR_M := 150.0
## Where a road gets one more lane its middle jumps to the side by less than this, m.
const SAME_M := 2.6

## Crossings by the square of that size they are in.
var _crossings := {}


func _check() -> void:
	# This is a test of the map: who parked where changes with every map that is made.
	_city.get_node("Traffic").set("parked_share", 0.0)
	if _streets.is_empty():
		_streets = PackedStringArray(WAYS.keys())
	_next_street()


func _watch() -> void:
	# The car still remembers where it stood before.
	if _time > 0.1:
		super()


func _longest_route(way: String) -> PackedVector3Array:
	var ends: Array = WAYS[way]
	var streets: Array = _world.call("map_streets")
	var leaving := {}
	var from := Vector2i.MAX
	var to := Vector2i.MAX
	var start := Vector2(ends[0], ends[1])
	var goal := Vector2(ends[2], ends[3])
	for i in streets.size():
		var points: PackedVector2Array = streets[i]["points"]
		var a := _key(points[0])
		if not leaving.has(a):
			leaving[a] = []
		(leaving[a] as Array).append(i)
		var fast: bool = str(streets[i]["name"]).contains("Marginal")
		if fast or absf(start.x) < 3000.0 and absf(start.y) < 3000.0 or way.begins_with("Band"):
			if start.distance_to(points[0]) < start.distance_to(Vector2(from) / 2.0):
				from = a
	var cost := {from: 0.0}
	var before := {}
	var done := {}
	# Cost first, then the crossing: always in order.
	var open := PackedVector3Array([Vector3(0.0, from.x, from.y)])
	while not open.is_empty():
		var here := Vector2i(roundi(open[0].y), roundi(open[0].z))
		open.remove_at(0)
		if done.has(here):
			continue
		done[here] = true
		for i: int in leaving.get(here, []):
			var points: PackedVector2Array = streets[i]["points"]
			var length := 0.0
			for k in points.size() - 1:
				length += points[k].distance_to(points[k + 1])
			if not str(streets[i]["name"]).contains("Marginal"):
				length *= SLOW
			if before.has(here):
				var came: PackedVector2Array = streets[before[here][1]]["points"]
				var ahead := came[-2].direction_to(came[-1])
				if ahead.dot(points[0].direction_to(points[1])) < SHARP:
					length += AROUND_M
			var there := _key(points[-1])
			var total: float = cost[here] + length
			if done.has(there) or total >= float(cost.get(there, INF)):
				continue
			cost[there] = total
			before[there] = [here, i]
			var spot := Vector3(total, there.x, there.y)
			open.insert(open.bsearch(spot), spot)
	# The nearest place there is a way to: the other carriageway may be nearer.
	for key: Vector2i in done:
		if goal.distance_to(Vector2(key) / 2.0) < goal.distance_to(Vector2(to) / 2.0):
			to = key
	if not before.has(to) or goal.distance_to(Vector2(to) / 2.0) > NEAR_M:
		var from_m := Vector2(from) / 2.0
		_failures.append(
			(
				"no way on the map: %s, %d crossings from %s to %s"
				% [way, done.size(), from_m, Vector2(to) / 2.0]
			)
		)
		return PackedVector3Array()
	var line := PackedVector2Array()
	var at := to
	while before.has(at):
		var points: PackedVector2Array = streets[before[at][1]]["points"]
		line = points.slice(0, -1) + line if not line.is_empty() else points
		at = before[at][0]
	var route := PackedVector3Array()
	for point in line:
		var spot: Transform3D = _world.call("nearest_road", Vector3(point.x, 0.0, point.y))
		route.append(Vector3(point.x, spot.origin.y, point.y))
	print("  %s: %.1f km" % [way, float(cost[to]) / 1000.0])
	return route


func _key(point: Vector2) -> Vector2i:
	var cell := Vector2i((point / SAME_M).floor())
	for x in range(cell.x - 1, cell.x + 2):
		for y in range(cell.y - 1, cell.y + 2):
			var there: Variant = _crossings.get(Vector2i(x, y))
			if there != null and point.distance_to(Vector2(there) / 2.0) < SAME_M:
				return there
	var key := Vector2i((point * 2.0).round())
	_crossings[cell] = key
	return key
