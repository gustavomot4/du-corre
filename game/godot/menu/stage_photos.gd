# Pictures of the live scene from other places than the camera's, for the cards of a
# menu. Each one is a small extra render, and they are taken a few frames apart so that
# opening a menu never stutters.
extends Node

const SIZE := Vector2i(720, 454)
const APART := 3
## Distance the camera keeps from a wall behind it, m.
const CLEAR_M := 0.35

var _views: Dictionary[String, SubViewport] = {}
var _waiting: Array[String] = []
var _count := 0


## The picture called `key`, taken from `at` in the next few frames. Asking again takes
## it again, and every card that shows it follows.
func shoot(key: String, at: Transform3D, fov: float) -> Texture2D:
	if not _views.has(key):
		_views[key] = _new_view()
	var camera := _views[key].get_child(0) as Camera3D
	camera.global_transform = at
	camera.fov = fov
	if not _waiting.has(key):
		_waiting.append(key)
	return _views[key].get_texture()


## Where to stand to see `car` from `yaw_deg` (0 is behind it, 180 in front) and
## `pitch_deg` above, this far from a point `aim` of its own. Walls bring it closer.
static func around(
	car: Node3D, aim: Vector3, yaw_deg: float, pitch_deg: float, distance: float
) -> Transform3D:
	var pose := car.get_global_transform_interpolated()
	var target := pose * aim
	var yaw := atan2(pose.basis.z.x, pose.basis.z.z) + deg_to_rad(yaw_deg)
	var pitch := deg_to_rad(pitch_deg)
	var back := Vector3(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch))
	var eye := target + back * distance
	var ray := PhysicsRayQueryParameters3D.create(target, eye)
	if car is CollisionObject3D:
		ray.exclude = [(car as CollisionObject3D).get_rid()]
	var wall := car.get_world_3d().direct_space_state.intersect_ray(ray)
	if not wall.is_empty():
		eye = (wall["position"] as Vector3) - back * CLEAR_M
	return Transform3D(Basis.looking_at(target - eye, Vector3.UP), eye)


func _process(_delta: float) -> void:
	# The street is still being got ready behind the curtain (light_rehearsal.gd): a picture
	# now would hold the game until its shaders are built.
	_count = 0 if get_viewport().disable_3d else _count + 1
	if _waiting.is_empty() or _count == 0 or _count % APART != 0:
		return
	var view := _views[_waiting.pop_front()]
	# The same as the window, so that what it needs to draw is already there.
	var window := get_viewport()
	view.msaa_3d = window.msaa_3d
	view.screen_space_aa = window.screen_space_aa
	view.use_debanding = window.use_debanding
	view.mesh_lod_threshold = window.mesh_lod_threshold
	view.render_target_update_mode = SubViewport.UPDATE_ONCE


func _new_view() -> SubViewport:
	var view := SubViewport.new()
	view.size = SIZE
	view.positional_shadow_atlas_size = 1024
	view.render_target_update_mode = SubViewport.UPDATE_DISABLED
	var camera := Camera3D.new()
	camera.far = 3000.0
	camera.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	view.add_child(camera)
	add_child(view)
	camera.make_current()
	return view
