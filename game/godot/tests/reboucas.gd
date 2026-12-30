# Headless test of Vila Madalena: the autopilot leaves the Paulista, goes down the
# Rebouças to the Marginal Pinheiros, comes back up, turns into the Vila and passes
# through the painted alley, which takes one car. It fails like tests/city.gd does, borders
# included.
# The map comes from `osm-import build --area paulista,madalena,marginal`; without it
# there is no test.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/reboucas.gd
#      -- map=<folder> kmh=60
extends "res://tests/tunnels.gd"

## From one crossing to another, by the map.
const STREETS := {
	"Paulista to the Marginal": [-430, -372, -4231, 1417],
	"Marginal to the Paulista": [-4181, 1428, -445, -357],
	"Rebouças to the Aspicuelta": [-2234, 319, -3592, -315],
	"Through the alley": [-3134, -463, -3135, -542],
	"Harmonia into the alley": [-3102, -416, -3135, -542],
	"Alley to the Medeiros": [-3134, -463, -3064, -582],
	"Aspicuelta to the painted corner": [-3592, -315, -3089, -527],
}
## These turn back on themselves between two walls. The autopilot does not slow down
## enough for that by itself: at 60 km/h it runs 5 m wide, into the house on the corner.
const HAIRPIN_KMH := 26.0
const HAIRPINS := [
	"Harmonia into the alley", "Alley to the Medeiros", "Aspicuelta to the painted corner"
]

var _asked_kmh := 0.0


func _next_street() -> void:
	if _asked_kmh == 0.0:
		_asked_kmh = _top_kmh
		# This is a test of the map. The autopilot leaves a corner up to 1.5 m wide, and
		# which places at the kerb are taken changes with every map that is made.
		_city.get_node("Traffic").set("parked_share", 0.0)
	var next: String = "" if _streets.is_empty() else _streets[0]
	_top_kmh = minf(_asked_kmh, HAIRPIN_KMH) if next in HAIRPINS else _asked_kmh
	super()


func _area() -> Dictionary:
	return {"madalena": Vector2(-3135, -542)}


func _ways() -> Dictionary:
	return STREETS


func _is_deep() -> bool:
	return false
