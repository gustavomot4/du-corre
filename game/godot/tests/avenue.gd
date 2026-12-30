# Headless test of the Radial Leste: the autopilot drives from the Centro to the stadium
# of Itaquera and back, 17 km each way, over the borders of three areas. It fails like
# tests/city.gd does.
# The map comes from `osm-import build`; without the area of Itaquera there is no test.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/avenue.gd
#      -- map=<folder of paulista> kmh=90
extends "res://tests/tunnels.gd"

## From the street before the avenue to the one at the other end, by the map.
const LEGS := {
	"Centro to the stadium": [1681, -610, 18666, -2003],
	"Stadium to the Centro": [18669, -2029, 1690, -625],
}
## The avenue changes its name on the way.
const NAMES: Array[String] = [
	"Radial",
	"Viaduto",
	"Alcântara Machado",
	"Melo Freire",
	"Conde de Frontin",
	"Antônio Estêvão de Carvalho",
	"Luíz Ayres",
	"José Pinheiro Borges",
	"Odon Pereira",
	"Corinthians",
	"Miguel Inácio Curi",
]


func _initialize() -> void:
	_aside_m = 2600.0
	super()


func _area() -> Dictionary:
	return {"itaquera": Vector2(18550, -2000)}


func _ways() -> Dictionary:
	return LEGS


func _is_deep() -> bool:
	return false


func _is_wanted(street: String) -> bool:
	return NAMES.any(func(part: String) -> bool: return street.contains(part))


# It goes up and down with the viaducts: the next height is close to the last one.
func _height(route: PackedVector3Array) -> float:
	return route[-1].y if not route.is_empty() else 0.0
