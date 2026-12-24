# Makes the emitters of soft puffs: tyre smoke, spray, dust, steam. A kind is a
# Dictionary: amount, life (s), size at birth and at the end (m), speed (m/s),
# rise (m/s²), density, tint, wisps and damping; `way` and `spread` are optional, and
# so is `flat`, for what is a mist and never a cloud.
extends RefCounted

const PUFF := preload("res://feedback/puff.gdshader")
const CLOUD := preload("res://feedback/cloud.gdshader")
const VOLUME_SIDE := 48

static var _noise: Texture2D
static var _volume: Texture3D
static var _stops := 0
static var _skins: Array[WeakRef] = []


## How many stops each ray makes inside a puff. 0 draws them flat.
static func refine(stops: int) -> void:
	_stops = stops
	_skins = _skins.filter(func(skin: WeakRef) -> bool: return skin.get_ref() != null)
	for skin in _skins:
		_dress(skin.get_ref(), _stops)


## `count` emitters under `holder` that share one material, still off.
static func make(holder: Node, kind: Dictionary, count: int) -> Array[GPUParticles3D]:
	var process := _process_material(kind)
	var skin := _skin(kind)
	var quad := QuadMesh.new()
	var row: Array[GPUParticles3D] = []
	for _i in count:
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
		# Whoever moves them already follows the physics steps.
		emitter.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
		holder.add_child(emitter)
		row.append(emitter)
	return row


static func _process_material(kind: Dictionary) -> ParticleProcessMaterial:
	var size: Vector2 = kind["size"]
	var speed: Vector2 = kind["speed"]
	var process := ParticleProcessMaterial.new()
	process.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE
	process.emission_sphere_radius = 0.12
	# Up and back from a tyre, in the car's frame, unless told otherwise.
	process.direction = kind.get("way", Vector3(0.0, 0.55, 1.0))
	process.spread = kind.get("spread", 38.0)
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


static func _curve(points: Array[Vector2]) -> CurveTexture:
	var curve := Curve.new()
	curve.max_value = 4.0
	for point in points:
		curve.add_point(point)
	var texture := CurveTexture.new()
	texture.curve = curve
	return texture


static func _skin(kind: Dictionary) -> ShaderMaterial:
	var skin := ShaderMaterial.new()
	# After the marks, the shadow under the car and the plates, which lie inside it.
	skin.render_priority = 2
	if kind.get("flat", false):
		_dress(skin, 0)
	else:
		_dress(skin, _stops)
		_skins.append(weakref(skin))
	skin.set_shader_parameter("tint", kind["tint"])
	skin.set_shader_parameter("density", kind["density"])
	skin.set_shader_parameter("wisps", kind["wisps"])
	return skin


static func _dress(skin: ShaderMaterial, stops: int) -> void:
	skin.shader = PUFF if stops == 0 else CLOUD
	if stops == 0:
		skin.set_shader_parameter("noise_map", _cloud())
	else:
		skin.set_shader_parameter("volume_map", _lumps())
		skin.set_shader_parameter("stops", stops)


# The same for the puffs with a volume.
static func _lumps() -> Texture3D:
	if _volume != null:
		return _volume
	var source := FastNoiseLite.new()
	source.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	source.seed = 23
	source.frequency = 0.075
	source.fractal_octaves = 3
	var texture := NoiseTexture3D.new()
	texture.noise = source
	texture.width = VOLUME_SIDE
	texture.height = VOLUME_SIDE
	texture.depth = VOLUME_SIDE
	texture.seamless = true
	_volume = texture
	return _volume


# One cloud pattern for every puff in the game.
static func _cloud() -> Texture2D:
	if _noise != null:
		return _noise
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
	_noise = texture
	return _noise
