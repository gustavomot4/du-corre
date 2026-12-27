# The loudspeakers a car carries outside: the cones jump and the lamps breathe with the
# song of the game, and the player's own give the radio more bass. The meshes come from
# art/cars/coachwork/proprias.cjs, which draws the cones and the lamps with materials of
# their own names. With no song playing everything rests.
extends Node

const Buses := preload("res://shared/sound/buses.gd")

const CONE := "cone"
const LAMP := "led"
## How far a cone comes out on the loudest beat, m. A real one moves less, and nobody
## would see it from the chase camera.
const TRAVEL_M := 0.016
## Light of the lamps in silence and on the loudest beat.
const GLOW := Vector2(1.1, 5.5)
## A beat hits at once and dies this fast, 1/s.
const DECAY := 9.0
## Gain of the low end with a whole wall of loudspeakers, dB.
const BASS_DB := 7.0

var _cones: Array[MeshInstance3D] = []
var _lamps: StandardMaterial3D
var _speakers := 0.0
var _beat := 0.0
var _boosts := false
var _car: Node


## `car` is the DcCar it rides on.
func _init(car: Node) -> void:
	_car = car


## `pieces` are the meshes of the part, `cones` and `lamps` the materials of its cones and
## of its lamps, and `speakers` what DcGarage.look() says.
func carry(pieces: Array, cones: Material, lamps: Material, speakers: float) -> void:
	_cones.clear()
	for piece: MeshInstance3D in pieces:
		if cones != null and piece.get_surface_override_material(0) == cones:
			_cones.append(piece)
	_lamps = lamps as StandardMaterial3D
	_speakers = speakers
	_beat = 0.0
	_boost(false)
	set_process(speakers > 0.0)
	_show()


## How hard the last beat still hits, 0..1.
func beat() -> float:
	return _beat


func _ready() -> void:
	set_process(_speakers > 0.0)


func _exit_tree() -> void:
	_boost(false)


func _process(delta: float) -> void:
	# The player takes the car and leaves it without it being dressed again.
	_boost("player_controlled" in _car and bool(_car.get("player_controlled")))
	_beat = maxf(Buses.bass_level(), _beat * exp(-DECAY * delta))
	_show()


func _show() -> void:
	for cone in _cones:
		if is_instance_valid(cone):
			cone.position.z = TRAVEL_M * _beat
	if _lamps != null and _speakers > 0.0:
		_lamps.emission_energy_multiplier = lerpf(GLOW.x, GLOW.y, _beat)


func _boost(on: bool) -> void:
	if on != _boosts:
		_boosts = on
		Buses.set_bass(BASS_DB * _speakers if on else 0.0)
