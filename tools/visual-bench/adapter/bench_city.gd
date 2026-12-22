extends Node
# Drives one street of the generated city from end to end while the bench
# measures, so that loading blocks is part of the cost. Every round covers the
# same metres; at the end of the street the car just stops.

const SPEED_KMH := 100.0

var host: Node3D
var laps := 0

var _street := "Avenida Paulista"


func before_scene() -> void:
	for argument in OS.get_cmdline_user_args():
		if argument.begins_with("map="):
			host.get_node("World").set("folder", argument.substr(4))
		elif argument.begins_with("route="):
			_street = argument.substr(6)


func wetness() -> Variant:
	return host.WETNESS[host.weather]


func raining() -> bool:
	return (host.get_node("Rain") as GPUParticles3D).emitting


func _ready() -> void:
	var world := host.get_node("World")
	var car := host.get_node("Car")
	# The autopilot does not swerve: the traffic is drawn but lets it through.
	host.get_node("Traffic").set("solid", false)
	car.set("player_controlled", false)
	var route := PackedVector3Array()
	for turn in 4:
		var way := Vector3.FORWARD.rotated(Vector3.UP, turn * PI * 0.5)
		var found: PackedVector3Array = world.call("route_along", _street, way * -4000.0, way)
		if _length(found) > _length(route):
			route = found
	if route.size() < 2:
		push_error("bench: no route along %s" % _street)
		return
	world.call("load_around", route[0])
	host.call("place_car", Transform3D(Basis.looking_at(route[1] - route[0]), route[0]))
	if not bool(car.call("follow_route", route, false)):
		push_error("bench: the car refused the route")
		return
	car.call("limit_route_speed", 0.0, car.call("route_length"), SPEED_KMH)
	laps = 1


func _length(route: PackedVector3Array) -> float:
	var total := 0.0
	for i in range(1, route.size()):
		total += route[i].distance_to(route[i - 1])
	return total
