# A car of the loading reel. It poses like the ones of the photo booth, without engine or
# suspension of its own: the reel says in every frame how fast it goes, how its wheels
# turn and how hard the engine pulls, so that each cut falls on the beat.
extends "res://garage/photo_booth_car.gd"

## The exhaust listens to this one, as in DcCar.
signal popped(force: float)

const Puffs := preload("res://feedback/puffs.gd")
const TyreSmoke := preload("res://feedback/tyre_smoke.gd")

## Lit by the street and not by the lamps that follow the car.
const SMOKE_LAYER := 2

## Speed of the car and of the tread of each axle, m/s.
var speed := 0.0
var front_tread := 0.0
var rear_tread := 0.0
## 0 to 1: nitrous flowing, how hard the engine shakes the body, smoke of each axle.
var gas := 0.0
var shake := 0.0
var front_smoke := 0.0
var rear_smoke := 0.0
## How far the nose comes up, and the body leans, rad.
var squat := 0.0
var lean := 0.0
## Loudness of the bass for a car with loudspeakers, 0 to 1.
var bass := 0.0
var gear_now := 3
var bar := 0.0
var rim_power := 4.0

var _angles := {"WheelF": 0.0, "WheelR": 0.0}
var _rest := {}
var _time := 0.0
var _shadow: Node3D
var _shadow_rest := Transform3D.IDENTITY
var _smoke: Array[GPUParticles3D] = []


## Puts the look on and remembers how the wheels stand in it.
func outfit(look: Dictionary, steer := 0.0) -> void:
	wear(look, true, steer)
	for wheel: String in _wheels:
		_rest[wheel] = (get_node(wheel) as Node3D).transform
	_shadow = get_node_or_null("Body/ContactShadow") as Node3D
	if _shadow != null:
		_shadow_rest = _shadow.transform
	if _smoke.is_empty():
		var kind: Dictionary = TyreSmoke.SMOKE.duplicate()
		kind["density"] = 0.34
		_smoke = Puffs.make(self, kind, 4)
		(_smoke[0].material_override as ShaderMaterial).set_shader_parameter(
			"ground", Vector4(0.0, 1.0, 0.0, 0.0)
		)
		for emitter in _smoke:
			emitter.layers = SMOKE_LAYER
		_light()


## Moves everything that turns, shakes or burns. The place is up to who calls.
func step(delta: float) -> void:
	_time += delta
	_angles["WheelF"] += front_tread / _tires_m * delta
	_angles["WheelR"] += rear_tread / _tires_m * delta
	for wheel: String in _rest:
		var rest: Transform3D = _rest[wheel]
		rest.basis = rest.basis * Basis(Vector3.RIGHT, -_angles[wheel.left(6)])
		(get_node(wheel) as Node3D).transform = rest
	var tremble := shake * 0.0042
	var body := Transform3D(
		Basis.from_euler(
			Vector3(
				squat + tremble * 0.35 * sin(_time * 151.0),
				0.0,
				lean + tremble * sin(_time * 187.0) + tremble * 0.7 * sin(_time * 113.0)
			)
		),
		Vector3(0.0, tremble * 0.45 * sin(_time * 211.0), 0.0)
	)
	for part: String in ["Body", "Cabin"]:
		(get_node(part) as Node3D).transform = body
	# The shadow and the neon lie on the road, whatever the body does.
	if _shadow != null:
		_shadow.transform = body.affine_inverse() * _shadow_rest
	var speakers := get_node_or_null("Body/Boombox")
	if speakers != null:
		speakers.set_process(false)
		speakers.set("_beat", bass)
		speakers.call("_show")
	_puff()


# The light of the brand: red from one side and blue from the other, always from behind
# what the camera sees.
func _light() -> void:
	for side: float in [-1.0, 1.0]:
		for end: float in [-1.0, 1.0]:
			var rim := SpotLight3D.new()
			rim.light_color = Color("ff1f3d") if side < 0.0 else Color("2a6bff")
			rim.light_energy = rim_power
			rim.light_specular = 0.7
			rim.spot_range = 11.0
			rim.spot_angle = 38.0
			rim.light_cull_mask = 1
			add_child(rim)
			rim.look_at_from_position(
				Vector3(side * 4.2, 2.5, end * 4.6), Vector3(0.0, 0.5, 0.0), Vector3.UP
			)


## Starts the smoke over, already `age_s` old.
func smoke_from(age_s: float) -> void:
	for emitter in _smoke:
		emitter.preprocess = age_s
		emitter.restart()


func burst(force := 1.0) -> void:
	popped.emit(force)


func _puff() -> void:
	var row := 0
	for wheel: String in _rest:
		var much := front_smoke if wheel.begins_with("WheelF") else rear_smoke
		var emitter := _smoke[row]
		row += 1
		emitter.emitting = much > 0.03
		emitter.amount_ratio = clampf(much, 0.05, 1.0)
		var at := (_rest[wheel] as Transform3D).origin
		at.y = 0.1 - position.y
		emitter.global_transform = Transform3D(global_basis, to_global(at))


func speed_kmh() -> float:
	return speed * 3.6


func nitro_flow() -> float:
	return gas


func gear() -> int:
	return gear_now


func gear_label() -> String:
	return str(gear_now)


func handbrake_lever() -> float:
	return 0.0


func boost_bar() -> float:
	return bar


func brake_light() -> float:
	return 0.0


func reverse_light() -> bool:
	return false
