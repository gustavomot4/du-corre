# Headless test of the tunnels of the Marginal: the autopilot drives down every ramp,
# through every tube and up again, in both directions and into both branches where a
# tube divides. It fails like tests/city.gd does, and if the way never went underground.
# The map comes from `osm-import build --area marginal`; without it there is no test.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/tunnels.gd
#      -- map=<folder> kmh=70
extends "res://tests/city.gd"

## From the street before the ramp to the one after it, by the map.
const WAYS := {
	"Jânio Quadros, to the Lineu de Paula Machado": [-3045, 3339, -4446, 2406],
	"Jânio Quadros, to the Oscar Americano": [-3045, 3339, -4504, 3004],
	"Sebastião Camargo": [-4033, 3371, -3017, 3352],
	"Max Feffer, to the river": [-2806, 2083, -3462, 2765],
	"Max Feffer, from the river": [-3266, 2581, -2807, 2095],
	"Max Feffer, to the Nove de Julho": [-3266, 2581, -2589, 2123],
	"Fernando Vieira de Melo, to the Rebouças": [-3986, 1125, -3293, 928],
	"Fernando Vieira de Melo, from the Rebouças": [-3228, 869, -3826, 1089],
	"Euriclydes Zerbini, to the south": [-5093, 1026, -4829, 1492],
	"Euriclydes Zerbini, to the north": [-4817, 1481, -5083, 1010],
}
## The streets above run beside them: a metre there counts as this many.
const ABOVE := 6.0
## The room moved both by a few metres, m.
const NEAR_M := 14.0
## The game has fewer crossings than the map: the way ends at one this near, m.
const AT_LAST_M := 60.0
## A tube lies at least this far below the street it starts from, m.
const DEEP_M := 4.0

## How far to the side of the straight line between the ends a way may go, m.
var _aside_m := 400.0
var _from_y := 0.0
var _low := 0.0


## The area that has to be there, and a point in it.
func _area() -> Dictionary:
	return {"marginal": Vector2(-3800, 2980)}


func _ways() -> Dictionary:
	return WAYS


func _is_deep() -> bool:
	return true


func _check() -> void:
	var squares: Array = _world.call("map_squares") if bool(_world.call("is_open")) else []
	var area := _area()
	var at: Vector2 = area.values()[0]
	var has := func(square: Rect2) -> bool: return square.has_point(at)
	if not squares.any(has):
		print("SKIP: no map; make it with osm-import build --area %s" % area.keys()[0])
		quit(0)
		return
	if _streets.is_empty():
		_streets = PackedStringArray(_ways().keys())
	_next_street()


func _next_street() -> void:
	if not _street.is_empty() and _is_deep():
		_report.append("  %.1f m below the street" % (_from_y - _low))
		if _from_y - _low < DEEP_M:
			_failures.append("never went underground: " + _street)
	super()
	_from_y = _car.global_position.y
	_low = _from_y


func _watch() -> void:
	# The car still remembers where it stood before.
	if _time < 0.1:
		return
	_low = minf(_low, _car.global_position.y)
	super()


# The shortest way between two crossings, along the traffic.
func _longest_route(way: String) -> PackedVector3Array:
	var ends: Array = _ways()[way]
	var from := Vector2(ends[0], ends[1])
	var to := Vector2(ends[2], ends[3])
	var region := Rect2(from, Vector2.ZERO).expand(to).grow(_aside_m)
	var starts := {}
	var streets: Array[Dictionary] = []
	for street: Dictionary in _world.call("map_streets"):
		var points: PackedVector2Array = street["points"]
		if not region.has_point(points[0]) or not region.has_point(points[-1]):
			continue
		var length := 0.0
		for i in points.size() - 1:
			length += points[i].distance_to(points[i + 1])
		street["cost"] = length * (1.0 if _is_wanted(street["name"]) else ABOVE)
		if not starts.has(_key(points[0])):
			starts[_key(points[0])] = []
		(starts[_key(points[0])] as Array).append(streets.size())
		streets.append(street)
	var cost := {}
	var before := {}
	var open: Array[Vector2i] = []
	for key: Vector2i in starts:
		if Vector2(key).distance_to(from * 2.0) < NEAR_M * 2.0:
			cost[key] = Vector2(key).distance_to(from * 2.0) * ABOVE
			open.append(key)
	var best := Vector2i.MAX
	var nearest := INF
	while not open.is_empty():
		open.sort_custom(func(a: Vector2i, b: Vector2i) -> bool: return cost[a] > cost[b])
		var here: Vector2i = open.pop_back()
		var left := Vector2(here).distance_to(to * 2.0)
		if left < 2.0 * AT_LAST_M and left < nearest:
			best = here
			nearest = left
		for i: int in starts.get(here, []):
			var there := _key((streets[i]["points"] as PackedVector2Array)[-1])
			var total: float = cost[here] + float(streets[i]["cost"])
			if total < float(cost.get(there, INF)):
				cost[there] = total
				before[there] = [here, i]
				if not open.has(there):
					open.append(there)
	var line := PackedVector2Array()
	while before.has(best):
		var points: PackedVector2Array = streets[before[best][1]]["points"]
		line = points.slice(0, -1) + line if not line.is_empty() else points
		best = before[best][0]
	var route := PackedVector3Array()
	for point in line:
		# Right on its own street, whatever passes above.
		var spot: Transform3D = _world.call(
			"nearest_road", Vector3(point.x, _height(route), point.y)
		)
		route.append(Vector3(point.x, spot.origin.y, point.y))
	return route


# From where the next height is looked for: the ways of this test start at street level.
func _height(_route: PackedVector3Array) -> float:
	return 0.0


# Of the streets between the two ends, those the test is about.
func _is_wanted(street: String) -> bool:
	return street.is_empty() or street.begins_with("Túnel")


func _key(point: Vector2) -> Vector2i:
	return Vector2i((point * 2.0).round())
