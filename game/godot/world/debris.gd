# What cars knocked off the sidewalks. DcWorld says what was hit; here it takes
# off with the car's speed, tumbles, makes its noise and stays on the road for
# the next car, until something newer needs its place.
extends Node3D

const LIT := [
	preload("res://world/lamp_glass.gdshader"), preload("res://world/signal_lens.gdshader")
]
const Buses := preload("res://shared/sound/buses.gd")

const GROUND_LAYER := 1
const CARS_LAYER := 2
const MOST := 18
const VOICES := 4
## Flies free of the car that hit it before cars can push it again, s.
const FREE_S := 0.5
## A heavy thing marks the car like a crash of this share of the speed:
## mass / (mass + YIELD_KG).
const YIELD_KG := 120.0
const HIT_HEIGHT_M := 0.5
## Taller than this it is a post: it holds the car back more, stays behind and
## its light goes out.
const POST_M := 3.0
## dc_world::PropKind::Railing.
const RAILING := 22
const POST_PULL := 2.3
const POST_SHARE := 0.45
const LOUD_KMH := 60.0

@export var world_path: NodePath

var _bodies: Array[RigidBody3D] = []
var _free_until: Array[float] = []
var _voices: Array[AudioStreamPlayer3D] = []
var _noises: RefCounted
var _off := StandardMaterial3D.new()
var _next := 0
var _clock := 0.0


func _ready() -> void:
	var world := get_node_or_null(world_path)
	if world == null or not world.has_signal("knocked"):
		push_error("debris: world_path does not point at the DcWorld")
		return
	world.connect("knocked", _on_knocked)
	_noises = ClassDB.instantiate("DcKnockSound")
	_off.albedo_color = Color(0.12, 0.12, 0.12)
	_off.roughness = 0.3
	for _i in VOICES:
		var voice := AudioStreamPlayer3D.new()
		voice.bus = Buses.WORLD
		voice.unit_size = 9.0
		voice.max_distance = 120.0
		add_child(voice)
		_voices.append(voice)


func _physics_process(delta: float) -> void:
	_clock += delta
	for i in _bodies.size():
		if _bodies[i].collision_layer == 0 and _clock > _free_until[i]:
			_bodies[i].collision_layer = CARS_LAYER
			_bodies[i].collision_mask = GROUND_LAYER | CARS_LAYER


## How many things lie around, for tests.
func count() -> int:
	return _bodies.size()


# `labels` keep on it what was written there, as dc_world::Prop has them.
func _on_knocked(
	kind: int, mesh: Mesh, at: Transform3D, size: Vector3, by: RigidBody3D, labels: Vector4
) -> void:
	var velocity := by.linear_velocity
	var speed := velocity.length()
	var post := size.y > POST_M
	var body := _take(post)
	var look := body.get_node("Look") as MeshInstance3D
	_show(look, mesh, post)
	look.set_instance_shader_parameter("own_labels", labels)
	var holder := body.get_node("Shape") as CollisionShape3D
	(holder.shape as BoxShape3D).size = _box(kind, mesh, size)
	holder.position = Vector3(0, size.y * 0.5, 0)
	body.mass = size.z
	body.center_of_mass = Vector3(0, size.y * 0.45, 0)
	body.global_transform = at.translated(Vector3.UP * 0.05)

	# Thrown ahead and to the side it was on, the foot first.
	var way := velocity / maxf(speed, 0.01)
	var aside := at.origin - by.global_position
	aside -= way * aside.dot(way)
	aside.y = 0.0
	body.linear_velocity = (
		velocity * (POST_SHARE if post else 1.05)
		+ Vector3.UP * clampf(speed * 0.16, 0.5, 3.6)
		+ aside.limit_length(1.0) * speed * 0.2
	)
	body.angular_velocity = way.cross(Vector3.UP) * minf(speed / maxf(size.y, 0.8), 9.0)
	body.reset_physics_interpolation()

	var mass := size.z
	by.apply_central_impulse(-velocity * mass * (POST_PULL if post else 0.6))
	if by.has_method("take_hit"):
		var to_car := by.global_transform.affine_inverse()
		var point := to_car * at.origin
		point.y = HIT_HEIGHT_M
		var push := -(to_car.basis * way)
		by.call("take_hit", point, push, speed * mass / (mass + YIELD_KG))
	_play(kind, at.origin, speed)


# As wide as deep, but for a piece of railing, which lies flat.
func _box(kind: int, mesh: Mesh, size: Vector3) -> Vector3:
	if kind == RAILING:
		return mesh.get_aabb().size.max(Vector3.ONE * 0.05)
	return Vector3(size.x * 2.0, size.y, size.x * 2.0)


# The next body of the ring, still and out of everybody's way. A post stays so:
# lying across the street it would hold every car.
func _take(post: bool) -> RigidBody3D:
	if _bodies.size() < MOST:
		_bodies.append(_make())
		_free_until.append(0.0)
		_next = _bodies.size() - 1
	var body := _bodies[_next]
	_free_until[_next] = INF if post else _clock + FREE_S
	_next = (_next + 1) % MOST
	body.collision_layer = 0
	body.collision_mask = GROUND_LAYER
	body.sleeping = false
	return body


# What shines goes out when its post falls.
func _show(look: MeshInstance3D, mesh: Mesh, dead: bool) -> void:
	look.mesh = mesh
	for i in mesh.get_surface_count():
		var own := mesh.surface_get_material(i) as ShaderMaterial
		var lamp := dead and own != null and own.shader in LIT
		look.set_surface_override_material(i, _off if lamp else null)


func _make() -> RigidBody3D:
	var body := RigidBody3D.new()
	body.center_of_mass_mode = RigidBody3D.CENTER_OF_MASS_MODE_CUSTOM
	body.angular_damp = 0.9
	body.linear_damp = 0.15
	var grip := PhysicsMaterial.new()
	grip.friction = 0.7
	grip.bounce = 0.25
	body.physics_material_override = grip
	var holder := CollisionShape3D.new()
	holder.name = "Shape"
	holder.shape = BoxShape3D.new()
	body.add_child(holder)
	var look := MeshInstance3D.new()
	look.name = "Look"
	body.add_child(look)
	add_child(body)
	return body


func _play(kind: int, at: Vector3, speed: float) -> void:
	var stream: AudioStream = _noises.call("stream", kind)
	if stream == null:
		return
	var voice := _voices[0]
	for other in _voices:
		if not other.playing:
			voice = other
			break
	voice.stream = stream
	voice.global_position = at
	voice.volume_linear = clampf(speed * 3.6 / LOUD_KMH, 0.15, 1.0)
	voice.pitch_scale = randf_range(0.92, 1.08)
	voice.play()
