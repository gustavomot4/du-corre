# Headless test of the way to the airport: the autopilot drives from the Ibirapuera to the
# kerb of the terminal by the Rubem Berta and the Washington Luís, back again, and in from
# the Marginal by the Bandeirantes. It fails like tests/city.gd does. Then the timetable of
# the planes is gone through once: none may jump, turn on the spot or touch another.
# The maps come from `osm-import build`; without them there is no test.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/airport.gd
#      -- map=<folder> kmh=70
extends "res://tests/tunnels.gd"

const Flights := preload("res://world/flights.gd")
## From one street to the other, by the map.
const TO_THE_AIRPORT := {
	"from the Ibirapuera to the terminal": [540, 3602, -466, 7190],
	"from the terminal to the Ibirapuera": [-466, 7190, 540, 3602],
	"from the Marginal to the Washington Luís": [-3179, 4157, -617, 6462],
}
## Between the wheels of two planes on the ground, m: their wings are 34 m wide.
const WINGS_M := 34.0
const STEP_S := 0.5
## In that time a plane goes no further and turns no more than this.
const JUMP_M := 46.0
const TURN_DEG := 17.0


func _area() -> Dictionary:
	return {"congonhas": Vector2(-440, 7180)}


func _ways() -> Dictionary:
	return TO_THE_AIRPORT


func _is_deep() -> bool:
	return false


# The shortest way, by whatever street.
func _is_wanted(_name: String) -> bool:
	return true


func _next_street() -> void:
	if _street.is_empty():
		_look_at_planes(_city.get_node("Flights"))
		# As in tests/reboucas.gd: who is parked where changes with every map.
		_city.get_node("Traffic").set("parked_share", 0.0)
	super()


func _look_at_planes(flights: Node3D) -> void:
	var lasts: float = flights.call("lasts")
	if lasts <= 0.0:
		_failures.append("no planes")
		return
	var many := roundi(lasts / Flights.EVERY_S)
	var before: Array[Flights.Pose] = []
	before.resize(many)
	var nearest := INF
	for step in ceili(lasts / STEP_S):
		var now: Array[Flights.Pose] = []
		for i in many:
			var pose: Flights.Pose = flights.call("pose", i, step * STEP_S)
			now.append(pose)
			if pose == null or before[i] == null:
				continue
			if pose.at.distance_to(before[i].at) > JUMP_M:
				_failures.append("plane %d jumps at %.1f s" % [i, step * STEP_S])
			if rad_to_deg(pose.basis.z.angle_to(before[i].basis.z)) > TURN_DEG:
				_failures.append("plane %d turns on the spot at %.1f s" % [i, step * STEP_S])
		for i in many:
			for j in range(i + 1, many):
				if now[i] != null and now[j] != null:
					nearest = minf(nearest, now[i].at.distance_to(now[j].at))
		before = now
	_report.append("  %d planes, %.0f m between the nearest two" % [many, nearest])
	if nearest < WINGS_M:
		_failures.append("two planes touch")
