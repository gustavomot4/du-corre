# Smoke, spray and dust from the tyres. Each wheel has one emitter per kind of
# ground; the car says how fast the tread rubs and what it rubs on. The puffs
# stay where they were born, so a slide leaves a trail behind the car.
extends Node3D

const PUFF := preload("res://feedback/puff.gdshader")
const WHEELS := 4
## Tread speed where smoke starts and where it is full, m/s.
const SMOKE_FROM := 2.5
const SMOKE_FULL := 11.0
## Rolling fast through water throws spray even while the tyre grips, km/h.
const SPRAY_FROM_KMH := 35.0
const SPRAY_FULL_KMH := 110.0
const DUST_FROM := 1.0
const DUST_FULL := 7.0
# Rubber heats up before it smokes and cools after, 1/s.
const HEAT_RATE := 3.2
const COOL_RATE := 5.0

const SMOKE := {
	"amount": 72,
	"life": 1.9,
	"size": Vector2(0.7, 3.8),
	"speed": Vector2(0.3, 1.3),
	"rise": 0.95,
	"density": 0.5,
	"tint": Color(0.80, 0.81, 0.84),
	"wisps": 0.7,
	"damping": 1.4,
}
const SPRAY := {
	"amount": 56,
	"life": 0.65,
	"size": Vector2(0.25, 1.35),
	"speed": Vector2(1.2, 3.2),
	"rise": -3.5,
	"density": 0.26,
	"tint": Color(0.78, 0.83, 0.90),
	"wisps": 0.85,
	"damping": 1.0,
}
const DUST := {
	"amount": 48,
	"life": 1.3,
	"size": Vector2(0.35, 2.2),
	"speed": Vector2(0.6, 2.0),
	"rise": -0.3,
	"density": 0.38,
	"tint": Color(0.52, 0.43, 0.32),
	"wisps": 0.75,
	"damping": 1.6,
}

@export var car_path: NodePath

var _car: Node3D
var _emitters := {}
var _skins: Array[ShaderMaterial] = []
var _heat := PackedFloat32Array([0.0, 0.0, 0.0, 0.0])


func _ready() -> void:
	_car = get_node_or_null(car_path) as Node3D
	if _car == null or not _car.has_method("tyre_slide"):
		push_error("tyre_smoke: car_path does not point at a DcCar")
		set_physics_process(false)
		return
	var noise := _noise()
	var quad := QuadMesh.new()
	for kind: Dictionary in [SMOKE, SPRAY, DUST]:
		var process := _process_material(kind)
		var skin := _skin(kind, noise)
		_skins.append(skin)
		var row: Array[GPUParticles3D] = []
		for wheel in WHEELS:
			row.append(_emitter(kind, process, skin, quad))
		_emitters[kind] = row


func _physics_process(delta: float) -> void:
	var kmh := absf(float(_car.call("speed_kmh")))
	_find_ground()
	for wheel in WHEELS:
		var touching := bool(_car.call("tyre_touching", wheel))
		var slide := float(_car.call("tyre_slide", wheel)) if touching else 0.0
		var wet := float(_car.call("tyre_wet", wheel))
		var loose := float(_car.call("tyre_loose", wheel))
		var load_share := clampf(float(_car.call("tyre_load", wheel)), 0.0, 1.3)

		var rubbing := clampf((slide - SMOKE_FROM) / (SMOKE_FULL - SMOKE_FROM), 0.0, 1.0)
		var wanted := rubbing * load_share * (1.0 - wet) * (1.0 - loose)
		var rate := HEAT_RATE if wanted > _heat[wheel] else COOL_RATE
		_heat[wheel] = move_toward(_heat[wheel], wanted, rate * delta)

		var rolling := clampf((kmh - SPRAY_FROM_KMH) / (SPRAY_FULL_KMH - SPRAY_FROM_KMH), 0.0, 1.0)
		var spray := wet * maxf(rolling, clampf(slide / 9.0, 0.0, 1.0)) if touching else 0.0
		var dust := loose * clampf((slide - DUST_FROM) / (DUST_FULL - DUST_FROM), 0.0, 1.0)

		var point: Vector3 = _car.call("tyre_point", wheel)
		_emit(SMOKE, wheel, point, _heat[wheel] if touching else 0.0)
		_emit(SPRAY, wheel, point, spray)
		_emit(DUST, wheel, point, dust)


# The plane through the four contact points. In the air the last one stays.
func _find_ground() -> void:
	var points: Array[Vector3] = []
	for wheel in WHEELS:
		if not bool(_car.call("tyre_touching", wheel)):
			return
		points.append(_car.call("tyre_point", wheel))
	var normal := (points[3] - points[0]).cross(points[2] - points[1]).normalized()
	if normal.y < 0.0:
		normal = -normal
	var middle := (points[0] + points[1] + points[2] + points[3]) * 0.25
	var plane := Vector4(normal.x, normal.y, normal.z, normal.dot(middle))
	for skin in _skins:
		skin.set_shader_parameter("ground", plane)


## Share of the particles in use, 0..1, for tests: "smoke", "spray" or "dust".
func level(kind: String) -> float:
	var row: Array = _emitters.get({"smoke": SMOKE, "spray": SPRAY, "dust": DUST}[kind], [])
	var top := 0.0
	for emitter: GPUParticles3D in row:
		if emitter.emitting:
			top = maxf(top, emitter.amount_ratio)
	return top


func _emit(kind: Dictionary, wheel: int, point: Vector3, amount: float) -> void:
	var emitter: GPUParticles3D = _emitters[kind][wheel]
	var on := amount > 0.03
	if emitter.emitting != on:
		emitter.emitting = on
	if not on:
		return
	emitter.amount_ratio = clampf(amount, 0.05, 1.0)
	# Spray and dust fly back from the tyre, smoke hangs where it was made.
	emitter.global_transform = Transform3D(_car.global_basis, point + Vector3.UP * 0.12)


func _emitter(
	kind: Dictionary, process: ParticleProcessMaterial, skin: ShaderMaterial, quad: QuadMesh
) -> GPUParticles3D:
	var emitter := GPUParticles3D.new()
	emitter.amount = kind["amount"]
	emitter.lifetime = kind["life"]
	emitter.process_material = process
	emitter.draw_pass_1 = quad
	emitter.material_override = skin
	emitter.local_coords = false
	emitter.top_level = true
	emitter.emitting = false
	emitter.randomness = 0.4
	emitter.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	# Generous: the emitter outruns its own trail at speed.
	emitter.visibility_aabb = AABB(Vector3(-40, -4, -40), Vector3(80, 14, 80))
	emitter.draw_order = GPUParticles3D.DRAW_ORDER_VIEW_DEPTH
	# The contact point already follows the physics steps.
	emitter.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	add_child(emitter)
	return emitter


func _process_material(kind: Dictionary) -> ParticleProcessMaterial:
	var size: Vector2 = kind["size"]
	var speed: Vector2 = kind["speed"]
	var process := ParticleProcessMaterial.new()
	process.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
	process.emission_sphere_radius = 0.12
	# Up and back from the tyre, in the car's frame.
	process.direction = Vector3(0.0, 0.55, 1.0)
	process.spread = 38.0
	process.initial_velocity_min = speed.x
	process.initial_velocity_max = speed.y
	process.gravity = Vector3(0.0, kind["rise"], 0.0)
	process.damping_min = float(kind["damping"]) * 0.7
	process.damping_max = kind["damping"]
	process.angle_min = -180.0
	process.angle_max = 180.0
	process.angular_velocity_min = -35.0
	process.angular_velocity_max = 35.0
	process.scale_min = 0.75
	process.scale_max = 1.25
	process.scale_curve = _curve(
		[Vector2(0, size.x), Vector2(0.35, size.y * 0.6), Vector2(1, size.y)]
	)
	process.alpha_curve = _curve(
		[Vector2(0, 0), Vector2(0.04, 1), Vector2(0.4, 0.55), Vector2(1, 0)]
	)
	return process


func _curve(points: Array[Vector2]) -> CurveTexture:
	var curve := Curve.new()
	curve.max_value = 4.0
	for point in points:
		curve.add_point(point)
	var texture := CurveTexture.new()
	texture.curve = curve
	return texture


func _skin(kind: Dictionary, noise: Texture2D) -> ShaderMaterial:
	var skin := ShaderMaterial.new()
	skin.shader = PUFF
	skin.set_shader_parameter("noise_map", noise)
	skin.set_shader_parameter("tint", kind["tint"])
	skin.set_shader_parameter("density", kind["density"])
	skin.set_shader_parameter("wisps", kind["wisps"])
	return skin


func _noise() -> NoiseTexture2D:
	var source := FastNoiseLite.new()
	source.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	source.seed = 11
	source.frequency = 0.018
	source.fractal_octaves = 4
	var texture := NoiseTexture2D.new()
	texture.noise = source
	texture.width = 256
	texture.height = 256
	texture.seamless = true
	texture.generate_mipmaps = true
	return texture
