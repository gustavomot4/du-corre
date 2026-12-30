# One police car after somebody: the same DcCar as the player's, painted, with the
# lights on the roof, the siren and the beams. DcPolice decides where it goes.
extends Node3D

const CAR := preload("res://cars/test_hatch.tscn")
const CarPrep := preload("res://cars/car_prep.gd")
const Siren := preload("res://police/siren.gd")
const Stencil := preload("res://police/stencil.gd")
const PAINT := preload("res://police/patrol_paint.gdshader")
## Colours of the lights in art/brand/DESIGN.md: only ever as light.
const RED := Color("ff1136")
const BLUE := Color("176aff")
## The body of each kind, by the name of its sheet; where the lights stand on its roof
## and the beam leaves its nose, m, and how the livery fits its doors.
const COMMON := {
	"car": "giro",
	"bar": Vector3(0.0, 1.765, 0.10),
	"beam": Vector3(0.0, 0.84, -2.15),
	"fit": Stencil.MINIVAN_FIT,
}
const TACTICAL := {
	"car": "hatch",
	"bar": Vector3(0.0, 1.555, 0.445),
	"beam": Vector3(0.0, 0.66, -2.05),
	"fit": Vector3(1.0, 0.0, 0.0),
}
const LENS := Vector3(0.48, 0.086, 0.227)
const LENS_X := 0.35
## Two quick flashes on one side, then on the other, this many times a second.
const BEAT_HZ := 1.9
const LENS_POWER := 9.0
const LIGHT_POWER := 7.0
const LIGHT_M := 17.0
## Further than this from the camera its lights stop reaching the street, m. The
## lenses go on shining.
const LIGHTS_SEEN_M := 90.0
## Under this it only breathes, as on a patrol.
const RESTING := 0.12
const BEAM_POWER := 24.0
## What is under the bonnet, as in game/data/parts: nobody runs away from them
## just by flooring it.
const PARTS := ["engine/skimmed-head", "tires/sport", "brakes/vented-discs"]
const STRONG_PARTS := [
	"turbo/backyard",
	"intake/sport-filter",
	"gearbox/close-ratio",
	"tires/sport",
	"brakes/race-kit",
	"suspension/sport-springs",
]
## Enough for a shadow of the right shape, by the start of the name of the mesh.
const SHADED := ["pintura", "vidro", "pneu", "trim", "serigrafia"]
## In the way of the word on the doors, by the end of the name.
const IN_THE_WAY := "_Strip"
## Nobody makes these out from further away than this, m.
const SMALL := [
	"bolt", "cubo", "freio", "Caliper", "Indicator", "slat", "placa", "lampada", "caixaRoda"
]
const SMALL_SEEN_M := 45.0
## Ten of them bump into things all the time, and every dent moves all the vertices.
const SIMPLE_M := 0.004
## Where it stands in front of the camera to be drawn for the first time, m.
const STAGE := Vector3(0.0, -1.2, -7.0)

var car: RigidBody3D
var siren := Siren.new()

var _shape := COMMON
var _lenses: Array[StandardMaterial3D] = []
var _lights: Array[OmniLight3D] = []
var _beam: SpotLight3D
var _hurry := false
var _clock := 0.0
var _backstage := Transform3D.IDENTITY


## Whether one of these can be built without a stop; call it once per frame until then.
static func is_ready(strong: bool) -> bool:
	var shape: Dictionary = TACTICAL if strong else COMMON
	return CarPrep.is_ready({"car": shape["car"]}, SIMPLE_M)


## `strong` is the tactical one: a quick hatch with more engine, black instead of white.
func build(world: Node3D, strong := false) -> void:
	_shape = TACTICAL if strong else COMMON
	car = CAR.instantiate() as RigidBody3D
	car.name = "PatrolCar"
	car.set("player_controlled", false)
	# They get dents, but never break down.
	car.set("mechanical_damage", false)
	# Nobody sees the inside, and it costs a second of loading.
	var cabin := car.get_node("Cabin")
	car.remove_child(cabin)
	cabin.free()
	var body := car.get_node("Body")
	body.set("car_id", _shape["car"])
	body.set("simple_m", SIMPLE_M)
	add_child(car)
	world.call("strikes", car)
	var garage := ClassDB.instantiate("DcGarage") as RefCounted
	garage.call("drive", _shape["car"])
	for part: String in STRONG_PARTS if strong else PARTS:
		garage.call("install", part.get_slice("/", 0), part)
	car.call("wear", garage)
	var paint := body.call("finish_material", "pintura") as ShaderMaterial
	if paint != null:
		paint.shader = PAINT
		paint.set_shader_parameter("stencil", Stencil.texture())
		paint.set_shader_parameter("tactical", float(strong))
		paint.set_shader_parameter("livery_fit", _shape["fit"])
	_add_bar()
	_add_beam()
	_lighten()
	siren.position = _shape["bar"]
	car.add_child(siren)
	hurry(false)


## Lights and siren on, or off.
func hurry(on: bool) -> void:
	_hurry = on
	siren.wail(on)
	_flash(0.0, 0.0)


func set_look(dark: bool, wet: float) -> void:
	var body := car.get_node("Body")
	body.set("running_lights", dark)
	body.call("set_weather", wet, 0.18)
	_beam.visible = dark


## Stands in front of the camera with everything lit, or goes back to where it was.
## What the graphics card draws for the first time tears the picture for a frame or
## two, so that happens behind the curtain and not in a chase.
func rehearse(on: bool, camera: Camera3D) -> void:
	if on and not car.visible:
		_backstage = car.global_transform
	car.visible = on
	car.global_transform = (camera.global_transform.translated_local(STAGE) if on else _backstage)
	car.reset_physics_interpolation()
	_flash(float(on), float(on))


## How bright each side is now, 0 to 1: red, then blue.
func flashes() -> Vector2:
	return Vector2(_side(0.0), _side(0.5)) if _hurry else Vector2.ZERO


func _process(delta: float) -> void:
	if not car.visible:
		return
	_clock += delta
	if _hurry:
		_flash(_side(0.0), _side(0.5))
	else:
		var breath := 0.5 + 0.5 * sin(_clock * 3.4)
		_flash(RESTING * breath, RESTING * (1.0 - breath))


func _side(shift: float) -> float:
	var beat := fposmod(_clock * BEAT_HZ + shift, 1.0) * 4.0
	if beat >= 2.0:
		return 0.0
	# Bright at once and dying down, twice.
	return exp(-3.2 * fposmod(beat, 1.0))


func _flash(red: float, blue: float) -> void:
	for i in 2:
		var level := red if i == 0 else blue
		_lenses[i].emission_energy_multiplier = 0.25 + LENS_POWER * level
		_lights[i].light_energy = LIGHT_POWER * level
		_lights[i].visible = level > 0.01


func _add_bar() -> void:
	var bar: Vector3 = _shape["bar"]
	var black := StandardMaterial3D.new()
	black.albedo_color = Color("1b2229")
	black.roughness = 0.5
	_box(bar - Vector3(0, 0.059, 0), Vector3(1.22, 0.036, 0.25), black)
	_box(bar + Vector3(0, 0.055, 0), Vector3(1.20, 0.022, 0.23), black)
	_box(bar, Vector3(0.22, 0.09, 0.235), black)
	for side: float in [-1.0, 1.0]:
		var tint := RED if side < 0.0 else BLUE
		var lens := StandardMaterial3D.new()
		lens.albedo_color = tint.darkened(0.55)
		lens.roughness = 0.15
		lens.emission_enabled = true
		lens.emission = tint
		_lenses.append(lens)
		_box(bar + Vector3(LENS_X * side, 0, 0), LENS, lens)
		_box(bar + Vector3(0.44 * side, -0.109, 0), Vector3(0.085, 0.076, 0.19), black)
		var light := OmniLight3D.new()
		# A little over the bar, or the roof would keep the light to itself.
		light.position = bar + Vector3(0.75 * side, 0.5, 0)
		light.omni_range = LIGHT_M
		light.omni_attenuation = 1.3
		light.light_color = tint
		light.light_volumetric_fog_energy = 1.6
		light.light_specular = 1.4
		_fade(light)
		car.add_child(light)
		_lights.append(light)


# Ten of these at once: each part is one more thing to draw, and once more for
# every shadow.
func _lighten() -> void:
	for node: Node in car.find_children("*", "MeshInstance3D", true, false):
		var part := node as MeshInstance3D
		var title := String(part.name)
		var starts := func(with: String) -> bool: return title.begins_with(with)
		part.visible = part.visible and not title.ends_with(IN_THE_WAY)
		if not SHADED.any(starts):
			part.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		if SMALL.any(starts):
			part.visibility_range_end = SMALL_SEEN_M


func _box(at: Vector3, size: Vector3, material: Material) -> void:
	var mesh := BoxMesh.new()
	mesh.size = size
	mesh.material = material
	var part := MeshInstance3D.new()
	part.mesh = mesh
	part.position = at
	car.get_node("Body").add_child(part)


# Cheaper than the player's: no shadows and no pattern.
func _add_beam() -> void:
	_beam = SpotLight3D.new()
	_beam.position = _shape["beam"]
	_beam.rotation.x = -0.055
	_beam.spot_range = 42.0
	_beam.spot_angle = 30.0
	_beam.spot_angle_attenuation = 1.6
	_beam.spot_attenuation = 0.8
	_beam.light_color = Color(1.0, 0.93, 0.82)
	_beam.light_energy = BEAM_POWER
	_beam.light_specular = 0.15
	_fade(_beam)
	car.add_child(_beam)


func _fade(light: Light3D) -> void:
	light.distance_fade_enabled = true
	light.distance_fade_begin = LIGHTS_SEEN_M
	light.distance_fade_length = LIGHTS_SEEN_M * 0.25
