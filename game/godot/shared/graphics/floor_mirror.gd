# A true reflection on a flat floor: the scene drawn again by a camera that stands below
# it, as in a mirror, into a texture that the material of the floor reads with
# floor_mirror.gdshaderinc. The floor stays alone on LAYER, so that the mirror looks
# through it. Unlike the reflection made from the screen, it shows what the picture does
# not: the belly of the car, the ceiling, whatever is above the frame.
extends SubViewport

## Of whoever is a floor with a mirror, and only of them.
const LAYER := 1 << 3
## What the reflection goes without: it is seen through a rough floor.
const SPARED: Array[StringName] = [
	&"ssr_enabled",
	&"ssao_enabled",
	&"ssil_enabled",
	&"glow_enabled",
	&"volumetric_fog_enabled",
	&"adjustment_enabled",
]
const MESH_PX := 3.0

## Points per side for each one of the screen; 0 turns the mirror off.
var share := 0.0:
	set(value):
		share = value
		_wake()
## The floor, in world space.
var floor_plane := Plane(Vector3.UP, 0.0)
## The layers that the reflection leaves out besides the floor.
var unseen := 0

var _eye := Camera3D.new()


func _init() -> void:
	render_target_update_mode = UPDATE_DISABLED
	use_hdr_2d = true
	positional_shadow_atlas_size = 0
	mesh_lod_threshold = MESH_PX
	# Lamps are thin and bright: with one sample they come out as dotted lines.
	msaa_3d = MSAA_4X
	# After every camera has found its place.
	process_priority = 100
	add_child(_eye)


func _ready() -> void:
	_eye.make_current()
	_wake()


## Takes the light of the scene, without what a reflection does not need.
func dress(air: Environment) -> void:
	var plain := air.duplicate() as Environment
	for extra in SPARED:
		plain.set(extra, false)
	# The picture of the floor goes through the tones of the scene afterwards.
	plain.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	plain.tonemap_exposure = 1.0
	_eye.environment = plain


func _wake() -> void:
	var on := share > 0.0
	set_process(on)
	render_target_update_mode = UPDATE_ALWAYS if on else UPDATE_DISABLED


func _process(_delta: float) -> void:
	var seen := get_parent().get_viewport()
	var camera := seen.get_camera_3d()
	if camera == null:
		return
	var wanted := Vector2i(seen.get_visible_rect().size * share).max(Vector2i.ONE * 16)
	if size != wanted:
		size = wanted
	# With the offsets of the frame already in it.
	_eye.global_transform = reflect(camera.get_camera_transform(), floor_plane)
	_eye.fov = camera.fov
	_eye.near = camera.near
	_eye.far = camera.far
	_eye.cull_mask = camera.cull_mask & ~(LAYER | unseen)


## Where a camera at `from` goes in the mirror. Turned over sideways as well, because a
## camera cannot be left-handed: whoever reads the picture turns it back.
static func reflect(from: Transform3D, plane: Plane) -> Transform3D:
	var up := plane.normal
	var basis := Basis(-from.basis.x.bounce(up), from.basis.y.bounce(up), from.basis.z.bounce(up))
	return Transform3D(basis, from.origin - 2.0 * plane.distance_to(from.origin) * up)
