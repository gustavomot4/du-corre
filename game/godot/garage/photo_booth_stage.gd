# Where the photo booth takes its pictures: a world of its own, drawn only when asked,
# with a camera and lights. It is either a copy of the player's workshop, which borrows
# its meshes and materials instead of building them again, or an empty table that comes
# out transparent, for things cut out of their background.
extends SubViewport

const ShaderQueue := preload("res://shared/graphics/shader_queue.gd")
## Every pixel of a picture comes from this many, squared: rims and grilles are fine. The
## room costs the most, and there one more cannot be told apart.
const FINE := Vector2(1.5, 2.0)
const SHADOW_PX := 2048
## Where the lamp of the photographer stands: this far from the subject and above it, m.
const FILL_AWAY := 1.9
const FILL_UP := 0.5
const NEAR := 0.02
## A long lens stands outside the room: what is nearer than this share of the way to the
## subject, walls included, is left out.
const CLEARING := 0.4
## Anything smaller than this is taken away when it stands in front of the subject, m.
const PROP_M := 2.0
## Light that comes from nowhere, as in garage.tscn.
const AMBIENT := Color(0.55, 0.62, 0.74)
const TUBE_LIGHT := Color(0.92, 0.95, 1.0)
const NIGHT := Color(0.004, 0.005, 0.008)
## What the paint and the chrome reflect. A probe would have to look around for some
## frames, and now and then its first picture comes out broken (workshop.gd).
## `table` is the wall of light panels that small shiny things ask for.
const SURROUND := """
shader_type sky;
uniform bool table;
uniform float share = 1.0;
const vec3 ROOM = vec3(6.2, 3.9, 6.6);
const vec3 TUBE = vec3(0.86, 0.91, 1.0);

float strip(float at, float half_wide, float soft) {
	return smoothstep(half_wide + soft, half_wide, abs(at));
}

vec3 workshop(vec3 way) {
	vec3 from = vec3(0.0, 0.8, 0.0);
	vec3 to = max((vec3(-ROOM.x, 0.0, -ROOM.z) - from) / way, (ROOM - from) / way);
	float reach = min(to.x, min(to.y, to.z));
	vec3 at = from + way * reach;
	if (reach == to.y && way.y < 0.0) {
		return vec3(0.030, 0.036, 0.048);
	}
	vec3 seen = vec3(0.022, 0.024, 0.027);
	if (reach != to.y) {
		vec3 plaster = vec3(0.15, 0.15, 0.155) * mix(0.35, 1.0, smoothstep(3.9, 2.0, at.y));
		seen = mix(vec3(0.010, 0.018, 0.040), plaster, smoothstep(1.33, 1.37, at.y));
		if (reach == to.z && way.z > 0.0) {
			float high = exp(-pow((at.y - 1.95) * 0.9, 2.0));
			seen += vec3(1.0, 0.03, 0.10) * high * exp(-pow((at.x - 1.2) * 0.75, 2.0)) * 0.8;
			seen += vec3(0.05, 0.18, 1.0) * high * exp(-pow((at.x + 1.2) * 0.75, 2.0)) * 0.9;
		}
	}
	if (way.y > 0.0) {
		vec3 lamp = from + way * (3.28 - from.y) / way.y;
		float on = strip(abs(lamp.x) - 1.75, 0.09, 0.05) * strip(lamp.z, 4.6, 0.15);
		seen += TUBE * on * 6.0;
	}
	return seen;
}

vec3 panels(vec3 way) {
	vec3 seen = mix(vec3(0.05, 0.055, 0.07), vec3(0.42, 0.45, 0.52), smoothstep(-0.7, 0.9, way.y));
	vec2 key = vec2(atan(way.x, -way.z), asin(clamp(way.y, -1.0, 1.0)));
	seen *= 0.35 + 0.65 * smoothstep(-0.6, 0.9, sin(key.x + 0.5));
	seen += TUBE * 3.0 * strip(key.x - 2.3, 0.30, 0.12) * strip(key.y - 0.5, 0.32, 0.12);
	float side = strip(key.x - 0.35, 0.12, 0.08) * strip(key.y - 0.2, 0.7, 0.2);
	seen += vec3(0.62, 0.75, 1.0) * 1.8 * side;
	return seen;
}

void sky() {
	COLOR = (table ? panels(EYEDIR) : workshop(EYEDIR)) * share;
}
"""

## One for every stage: it takes a while to build.
static var _shader: Shader

var camera := Camera3D.new()

## Beside the camera, for close pictures.
var _fill := AreaLight3D.new()
var _air := Environment.new()
var _surround := ShaderMaterial.new()
var _glow: StandardMaterial3D
var _glow_full := 0.0
## The lights and how strong each one is with everything on.
var _lights := {}
## What stands around in the room, and the sign on the wall.
var _props: Array[MeshInstance3D] = []
var _sign: MeshInstance3D
var _shaders := 0
var _is_warm := false


func _init(title: String, pixels: Vector2i, cut_out: bool) -> void:
	name = title
	size = pixels
	own_world_3d = true
	transparent_bg = cut_out
	gui_disable_input = true
	handle_input_locally = false
	scaling_3d_scale = FINE.y if cut_out else FINE.x
	mesh_lod_threshold = 0.5
	positional_shadow_atlas_size = SHADOW_PX
	render_target_update_mode = SubViewport.UPDATE_DISABLED
	if _shader == null:
		_shader = Shader.new()
		_shader.code = SURROUND
	_surround.shader = _shader
	_surround.set_shader_parameter("table", cut_out)
	_light_air(cut_out)
	var world := WorldEnvironment.new()
	world.environment = _air
	add_child(world)
	# A viewport does not pass it on, and a camera in the middle of a glide would take
	# the picture from the wrong place.
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	camera.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	camera.far = 60.0
	add_child(camera)
	_fill.area_size = Vector2(0.9, 0.5)
	_fill.area_range = 4.5
	_fill.light_color = TUBE_LIGHT
	_fill.light_specular = 0.5
	_fill.visible = false
	add_child(_fill)
	if cut_out:
		_light_table()


func _ready() -> void:
	camera.make_current()


# As the air of garage.tscn, which the player sees at the same time.
func _light_air(cut_out: bool) -> void:
	_air.background_mode = Environment.BG_COLOR
	_air.background_color = NIGHT
	_air.sky = Sky.new()
	_air.sky.sky_material = _surround
	_air.sky.process_mode = Sky.PROCESS_MODE_QUALITY
	_air.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	_air.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	_air.ambient_light_color = AMBIENT
	_air.ambient_light_energy = 0.4 if cut_out else 0.22
	_air.tonemap_mode = Environment.TONE_MAPPER_ACES
	_air.tonemap_exposure = 1.05
	_air.ssao_enabled = true
	_air.ssao_radius = 0.9 if not cut_out else 0.12
	_air.ssao_intensity = 2.4 if not cut_out else 1.4
	_air.adjustment_enabled = true
	_air.adjustment_contrast = 1.04
	_air.adjustment_saturation = 1.08
	_air.glow_enabled = not cut_out
	_air.glow_intensity = 0.5
	_air.glow_hdr_threshold = 1.1


## Moves into a copy of this room: the same meshes and materials, and lights like its own.
func borrow(room: Node3D) -> void:
	for mesh: MeshInstance3D in room.find_children("*", "MeshInstance3D", true, false):
		var copy := MeshInstance3D.new()
		copy.mesh = mesh.mesh
		copy.material_override = _own_glow(mesh.material_override)
		copy.transform = mesh.global_transform
		copy.cast_shadow = mesh.cast_shadow
		add_child(copy)
		var material := mesh.material_override as StandardMaterial3D
		if material != null and material.emission_texture != null:
			_sign = copy
		elif mesh.mesh.get_aabb().get_longest_axis_size() < PROP_M:
			_props.append(copy)
	for light: Light3D in room.find_children("*", "Light3D", true, false):
		var copy := light.duplicate() as Light3D
		copy.transform = light.global_transform
		add_child(copy)
		_lights[copy] = light.light_energy


# The tubes of the room get darker with what the player looks at; these must not.
func _own_glow(material: Material) -> Material:
	var tube := material as StandardMaterial3D
	if tube == null or not tube.emission_enabled or tube.emission_texture != null:
		return material
	if _glow == null:
		_glow = tube.duplicate()
		_glow_full = _glow.emission_energy_multiplier
	return _glow if tube.emission == _glow.emission else material


func _light_table() -> void:
	for spec: Array in [
		[Vector3(1.3, 1.5, 0.9), Vector2(0.9, 0.7), Color("fff6ea"), 1.5],
		[Vector3(0.7, 0.3, -1.6), Vector2(0.4, 1.4), Color("b4c8ff"), 1.4],
		[Vector3(-0.5, 1.9, 0.2), Vector2(1.2, 0.5), Color("eaf1ff"), 3.4],
	]:
		var lamp := AreaLight3D.new()
		lamp.area_size = spec[1]
		lamp.area_range = 5.0
		lamp.light_color = spec[2]
		lamp.light_energy = spec[3]
		lamp.light_specular = 0.4
		lamp.shadow_enabled = true
		lamp.look_at_from_position(spec[0], Vector3.ZERO)
		add_child(lamp)
		_lights[lamp] = lamp.light_energy


## Turns the lights down to this share, to show off what glows.
func dim(share: float) -> void:
	for light: Light3D in _lights:
		light.light_energy = _lights[light] * share
	if _glow != null:
		_glow.emission_energy_multiplier = _glow_full * share
	_surround.set_shader_parameter("share", share)


## The lamp of the photographer, out with 0. Aim afterwards.
func fill(energy: float) -> void:
	_fill.visible = energy > 0.0
	_fill.light_energy = energy


## `lift` is how far above the middle of the picture the target comes out, in heights.
func aim(from: Vector3, at: Vector3, fov: float, lift: float, close: bool) -> void:
	camera.look_at_from_position(from, at)
	camera.fov = fov
	camera.near = NEAR if close else from.distance_to(at) * CLEARING
	if _fill.visible:
		var beside := at + (from - at).normalized() * FILL_AWAY + Vector3.UP * FILL_UP
		_fill.look_at_from_position(beside, at)
	camera.v_offset = -2.0 * tan(deg_to_rad(fov) * 0.5) * from.distance_to(at) * lift
	_clear_view(from, at)


func _clear_view(from: Vector3, at: Vector3) -> void:
	var way := (at - from).normalized()
	var least := from.distance_to(at) * 0.8
	for prop in _props:
		prop.visible = (prop.position - from).dot(way) > least
	if _sign == null:
		return
	# The letters are in the picture whole or not at all; their light stays on the wall.
	var half := _sign.mesh.get_aabb().size * 0.5
	var fits := true
	for corner: Vector3 in [half, Vector3(-half.x, half.y, 0.0)]:
		fits = fits and camera.is_position_in_frustum(_sign.transform * corner)
	_sign.visible = fits


## Draws the picture in this frame.
func shoot() -> void:
	# The samples of the screen, whose shaders are ready. Without any, a transparent
	# picture comes out with nothing in it.
	var samples := MSAA_4X if transparent_bg else get_tree().root.msaa_3d
	if msaa_3d != samples:
		msaa_3d = samples
	_shaders = _count_shaders()
	render_target_update_mode = SubViewport.UPDATE_ONCE


## Draws an empty picture. With the subject in the world, that is enough for the engine to
## ask for its shaders, without making the game wait for them.
func glance() -> void:
	var seen := camera.cull_mask
	camera.cull_mask = 0
	shoot()
	RenderingServer.frame_post_draw.connect(
		func() -> void: camera.cull_mask = seen, CONNECT_ONE_SHOT
	)


## Whether the last picture is whole. What is still without its shader comes out torn or
## not at all (D-069): wait for ShaderQueue and take it again. The first one of a place
## has nothing to reflect yet.
func is_whole() -> bool:
	var was_warm := _is_warm
	_is_warm = true
	return was_warm and _shaders == _count_shaders()


static func _count_shaders() -> int:
	var sum := 0
	for counter: RenderingServer.RenderingInfo in ShaderQueue.COUNTERS:
		sum += RenderingServer.get_rendering_info(counter)
	return sum
