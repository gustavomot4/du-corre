# The drops that hit the street around the car: tiny crowns of water that jump and are
# gone. The rings they leave in the water are drawn by ground.gdshader. They lie on the
# plane of the road under the car, so a hill does not leave them in the air.
extends GPUParticles3D

const FloorMirror := preload("res://shared/graphics/floor_mirror.gd")
const RoadPlane := preload("res://world/road_plane.gd")
const LOOK := preload("res://world/splash.gdshader")
## Half of the area, m: beside the car and along the view.
const AREA := Vector2(9.0, 14.0)
const SIZE := Vector2(0.10, 0.075)
const MOST := 3600
const LIFE_S := 0.28
## Ahead of the car, where they are seen, m.
const AHEAD_M := 6.0

## The road they fall on.
var road: RoadPlane


func _ready() -> void:
	var crown := QuadMesh.new()
	crown.size = SIZE
	crown.center_offset = Vector3(0.0, SIZE.y * 0.5, 0.0)
	var look := ShaderMaterial.new()
	look.shader = LOOK
	crown.material = look
	draw_pass_1 = crown
	var fall := ParticleProcessMaterial.new()
	fall.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	fall.emission_box_extents = Vector3(AREA.x, 0.0, AREA.y)
	fall.gravity = Vector3.ZERO
	fall.initial_velocity_min = 0.0
	fall.initial_velocity_max = 0.0
	process_material = fall
	amount = MOST
	lifetime = LIFE_S
	local_coords = false
	layers = FloorMirror.LAYER
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	visibility_aabb = AABB(Vector3(-20, -6, -20), Vector3(40, 12, 40))


func _process(_delta: float) -> void:
	var camera := get_viewport().get_camera_3d()
	if camera == null or road == null or not emitting:
		return
	var up := road.plane.normal
	var ahead := -camera.global_basis.z.slide(up)
	if ahead.length() < 0.01:
		return
	ahead = ahead.normalized()
	var basis := Basis(ahead.cross(up), up, -ahead)
	global_transform = Transform3D(basis, road.under + ahead * AHEAD_M)
