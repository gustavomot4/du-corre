# The street that runs along with speed, for one camera: each point is smeared by as much
# as it moved in the picture while the shutter was open. The camera's own car stays
# sharp, and the others blur by how they move against it. The engine tells how the camera
# moved; `frame` tells about the cars. Whoever jumps from place to place calls `cut`.
extends CompositorEffect

const CODE := preload("res://shared/graphics/motion_blur.glsl")
## As in motion_blur.glsl.
const MOST := 13
## How long the shutter stays open: 0.6 of a frame at 60 per second. A faster game blurs
## each of its frames as much as time passes in it.
const SHUTTER_S := 0.01
## The longest streak, in screen heights.
const LONGEST := 0.09
## Around the car of the camera, m: half its size and where its middle is. It holds the
## longest car of the game with its kit, and not the road under it.
const OWN_HALF := Vector3(1.0, 0.95, 2.6)
const OWN_MIDDLE := Vector3(0.0, 1.0, 0.0)
## Around the other cars that drive by the same physics.
const OTHER_HALF := Vector3(0.95, 0.75, 2.3)
const OTHER_MIDDLE := Vector3(0.0, 0.81, 0.0)
const REACH_M := 60.0
## A camera that goes further than this in a frame was put somewhere else, m.
const JUMP_M := 4.0
## Vectors that tell of a box: its middle, its three half axes and its velocity.
const ROW := 5

## Samples of each point, by the level of graphics; 0 leaves the picture as it is.
static var samples := 0

# In world space, ROW of them for each box.
var _boxes := PackedVector3Array()
var _delta := 0.0
var _cut := true

var _device: RenderingDevice
var _shader: RID
var _pipeline: RID
var _nearest: RID
var _blank: RID
var _uniforms: RID
var _kept: RID
var _kept_size := Vector2i.ZERO
var _before := Transform3D.IDENTITY


func _init() -> void:
	effect_callback_type = EFFECT_CALLBACK_TYPE_POST_TRANSPARENT
	access_resolved_color = true
	access_resolved_depth = true
	RenderingServer.call_on_render_thread(_open)


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE and _device != null:
		# Freeing the shader takes the pipeline along.
		for rid: RID in [_shader, _nearest, _blank, _uniforms, _kept]:
			if rid.is_valid():
				_device.free_rid(rid)


## Blurs what this camera sees. The same blur does for several, seen one at a time.
func watch(camera: Camera3D) -> void:
	camera.compositor = Compositor.new()
	camera.compositor.compositor_effects = [self]


## Who drives in this frame: `own` stays sharp, and the traffic and the other cars that
## `tree` knows about follow their way.
func frame(delta: float, own: Node3D, eye: Vector3) -> void:
	_delta = delta
	_boxes.clear()
	if samples == 0:
		return
	_add(own.get_global_transform_interpolated(), OWN_MIDDLE, OWN_HALF, Vector3.ZERO)
	var tree := own.get_tree()
	for car: RigidBody3D in tree.get_nodes_in_group(&"cars"):
		if car != own and car.visible and car.global_position.distance_to(eye) < REACH_M:
			var at := car.get_global_transform_interpolated()
			_add(at, OTHER_MIDDLE, OTHER_HALF, car.linear_velocity)
	for traffic in tree.get_nodes_in_group(&"traffic"):
		_boxes.append_array(traffic.call("moving_boxes", eye, REACH_M, MOST - 1))
	if _boxes.size() > MOST * ROW:
		_boxes.resize(MOST * ROW)


## The next frame has nothing to do with this one.
func cut() -> void:
	_cut = true


func _add(at: Transform3D, middle: Vector3, half: Vector3, velocity: Vector3) -> void:
	(
		_boxes
		. append_array(
			PackedVector3Array(
				[
					at * middle,
					at.basis.x * half.x,
					at.basis.y * half.y,
					at.basis.z * half.z,
					velocity,
				]
			)
		)
	)


# Everything from here on runs where the engine draws.
func _open() -> void:
	_device = RenderingServer.get_rendering_device()
	if _device == null:
		return
	_shader = _device.shader_create_from_spirv(CODE.get_spirv())
	_pipeline = _device.compute_pipeline_create(_shader)
	_nearest = _device.sampler_create(RDSamplerState.new())
	_blank = _picture(Vector2i.ONE * 4)


func _render_callback(_type: int, data: RenderData) -> void:
	if samples == 0 or not _pipeline.is_valid():
		return
	var scene := data.get_render_scene_data()
	var now := scene.get_cam_transform()
	var before := _before
	_before = now
	if _cut or _delta <= 0.0 or before.origin.distance_to(now.origin) > JUMP_M:
		_cut = false
		return
	var buffers := data.get_render_scene_buffers() as RenderSceneBuffersRD
	var size := buffers.get_internal_size()
	if size.x == 0 or size.y == 0:
		return
	if size != _kept_size:
		if _kept.is_valid():
			_device.free_rid(_kept)
		_kept = _picture(size)
		_kept_size = size
	_fill(now, before, scene.get_cam_projection())
	_device.draw_command_begin_label("Motion blur", Color.WHITE)
	_run(buffers, size, false)
	_run(buffers, size, true)
	_device.draw_command_end_label()


func _fill(now: Transform3D, before: Transform3D, lens: Projection) -> void:
	var to_before := before.affine_inverse()
	var boxes := _boxes
	@warning_ignore("integer_division")
	var count := boxes.size() / ROW
	var out := _columns(to_before * now)
	out.append_array([1.0 / lens.x.x, 1.0 / absf(lens.y.y), lens.w.z, lens.z.z])
	out.append_array([minf(SHUTTER_S / _delta, 1.0), LONGEST, samples, count])
	var went := PackedFloat32Array()
	for i in MOST:
		if i >= count:
			out.append_array(_columns(Transform3D.IDENTITY))
			went.append_array([0.0, 0.0, 0.0, 0.0])
			continue
		var row := i * ROW
		var sides := Basis(boxes[row + 1], boxes[row + 2], boxes[row + 3])
		out.append_array(_columns(Transform3D(sides, boxes[row]).affine_inverse() * now))
		var way := to_before.basis * boxes[row + 4] * _delta
		went.append_array([way.x, way.y, way.z, 0.0])
	out.append_array(went)
	var bytes := out.to_byte_array()
	if _uniforms.is_valid():
		_device.buffer_update(_uniforms, 0, bytes.size(), bytes)
	else:
		_uniforms = _device.uniform_buffer_create(bytes.size(), bytes)


# A texture cannot be read and written at once, so each step binds the face of the copy
# that it uses and something else in the place of the other.
func _run(buffers: RenderSceneBuffersRD, size: Vector2i, blurring: bool) -> void:
	var depth := buffers.get_depth_layer(0)
	var bound: Array[RDUniform] = [
		_bind(RenderingDevice.UNIFORM_TYPE_IMAGE, 0, [buffers.get_color_layer(0)]),
		_bind(
			RenderingDevice.UNIFORM_TYPE_SAMPLER_WITH_TEXTURE,
			1,
			[_nearest, _kept if blurring else depth]
		),
		_bind(RenderingDevice.UNIFORM_TYPE_SAMPLER_WITH_TEXTURE, 2, [_nearest, depth]),
		_bind(RenderingDevice.UNIFORM_TYPE_UNIFORM_BUFFER, 3, [_uniforms]),
		_bind(RenderingDevice.UNIFORM_TYPE_IMAGE, 4, [_blank if blurring else _kept]),
	]
	var push := PackedFloat32Array([size.x, size.y, float(blurring), 0.0]).to_byte_array()
	var list := _device.compute_list_begin()
	_device.compute_list_bind_compute_pipeline(list, _pipeline)
	_device.compute_list_bind_uniform_set(list, UniformSetCacheRD.get_cache(_shader, 0, bound), 0)
	_device.compute_list_set_push_constant(list, push, push.size())
	@warning_ignore("integer_division")
	_device.compute_list_dispatch(list, (size.x + 7) / 8, (size.y + 7) / 8, 1)
	_device.compute_list_end()


func _picture(size: Vector2i) -> RID:
	var format := RDTextureFormat.new()
	format.width = size.x
	format.height = size.y
	format.format = RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT
	format.usage_bits = (
		RenderingDevice.TEXTURE_USAGE_SAMPLING_BIT | RenderingDevice.TEXTURE_USAGE_STORAGE_BIT
	)
	return _device.texture_create(format, RDTextureView.new())


static func _bind(type: RenderingDevice.UniformType, slot: int, ids: Array[RID]) -> RDUniform:
	var out := RDUniform.new()
	out.uniform_type = type
	out.binding = slot
	for id in ids:
		out.add_id(id)
	return out


# As the shader reads a mat4.
static func _columns(of: Transform3D) -> PackedFloat32Array:
	var out := PackedFloat32Array()
	for axis: Vector3 in [of.basis.x, of.basis.y, of.basis.z]:
		out.append_array([axis.x, axis.y, axis.z, 0.0])
	out.append_array([of.origin.x, of.origin.y, of.origin.z, 1.0])
	return out
