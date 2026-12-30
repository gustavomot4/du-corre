# Rain around the camera: the drops fall in the world and the box they come
# from follows the view.
extends GPUParticles3D

const FloorMirror := preload("res://shared/graphics/floor_mirror.gd")
const AREA := Vector3(15, 0.1, 15)
const HEIGHT := 9.0


func _ready() -> void:
	var drop := QuadMesh.new()
	drop.size = Vector2(0.006, 0.42)
	var look := ShaderMaterial.new()
	look.shader = preload("res://world/raindrop.gdshader")
	drop.material = look
	draw_pass_1 = drop
	var motion := ParticleProcessMaterial.new()
	motion.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	motion.emission_box_extents = AREA
	motion.direction = Vector3(0.05, -1, 0.02)
	motion.spread = 1.5
	motion.initial_velocity_min = 12.0
	motion.initial_velocity_max = 15.0
	motion.gravity = Vector3.ZERO
	process_material = motion
	amount = 3200
	lifetime = 0.8
	preprocess = 0.8
	local_coords = false
	# Water does not mirror the drops in front of it.
	layers = FloorMirror.LAYER
	transform_align = TRANSFORM_ALIGN_Z_BILLBOARD_Y_TO_VELOCITY
	visibility_aabb = AABB(Vector3(-24, -16, -24), Vector3(48, 24, 48))


func _process(_delta: float) -> void:
	var camera := get_viewport().get_camera_3d()
	if camera != null and emitting:
		# Ahead of the lens, where the drops are seen.
		var ahead := -camera.global_basis.z
		global_position = (
			camera.global_position
			+ Vector3(ahead.x, 0, ahead.z) * 9.0
			+ Vector3.UP * (HEIGHT - 2.0)
		)
