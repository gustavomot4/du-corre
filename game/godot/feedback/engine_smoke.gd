# What comes out of the bonnet after a crash: steam from the radiator and, when
# the engine is nearly gone, dark smoke as well.
extends Node3D

const Puffs := preload("res://feedback/puffs.gd")
## Middle of the gap behind the grille, where it escapes.
const VENT := Vector3(0.0, 0.82, -1.62)
## Harm to the engine where each one starts and where it is full.
const STEAM_FROM := 0.3
const STEAM_FULL := 0.75
const SMOKE_FROM := 0.72
const SMOKE_FULL := 1.0

const STEAM := {
	"amount": 40,
	"life": 1.7,
	"size": Vector2(0.25, 1.9),
	"speed": Vector2(0.5, 1.4),
	"rise": 1.5,
	"density": 0.34,
	"tint": Color(0.86, 0.88, 0.9),
	"wisps": 0.85,
	"damping": 0.9,
	"way": Vector3.UP,
	"spread": 24.0,
}
const SMOKE := {
	"amount": 46,
	"life": 2.4,
	"size": Vector2(0.3, 2.6),
	"speed": Vector2(0.6, 1.5),
	"rise": 1.3,
	"density": 0.6,
	"tint": Color(0.075, 0.07, 0.068),
	"wisps": 0.75,
	"damping": 0.8,
	"way": Vector3.UP,
	"spread": 20.0,
}

@export var car_path: NodePath

var _car: Node3D
var _steam: GPUParticles3D
var _smoke: GPUParticles3D


func _ready() -> void:
	set_process(false)
	_car = get_node_or_null(car_path) as Node3D
	if _car == null or not _car.has_signal("damaged"):
		return
	_car.connect("damaged", _on_damaged)
	_on_damaged(false)


func _process(_delta: float) -> void:
	var at := _car.get_global_transform_interpolated()
	for emitter: GPUParticles3D in [_steam, _smoke]:
		emitter.global_transform = at * Transform3D(Basis.IDENTITY, VENT)


## Share of the steam in use, 0..1, for tests.
func level() -> float:
	return _steam.amount_ratio if _steam != null and _steam.emitting else 0.0


func _on_damaged(_crash: bool) -> void:
	var harm: float = (_car.call("damage_report") as Dictionary)["engine"]
	if _steam == null:
		if harm <= STEAM_FROM:
			return
		_steam = Puffs.make(self, STEAM, 1)[0]
		_smoke = Puffs.make(self, SMOKE, 1)[0]
	_set_level(_steam, inverse_lerp(STEAM_FROM, STEAM_FULL, harm))
	_set_level(_smoke, inverse_lerp(SMOKE_FROM, SMOKE_FULL, harm))
	set_process(_steam.emitting or _smoke.emitting)


func _set_level(emitter: GPUParticles3D, level_wanted: float) -> void:
	emitter.emitting = level_wanted > 0.0
	emitter.amount_ratio = clampf(level_wanted, 0.12, 1.0)
