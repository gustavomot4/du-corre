# The picture the mirrors show: a small camera on the back of the car. One
# picture serves the three mirrors, drawn every other frame and without the
# costly effects, which nobody would notice at that size.
extends SubViewport

const PIXELS := Vector2i(960, 300)
## Half the opening across, as a tangent: 64 degrees in total.
const ACROSS_TAN := 0.625
const REACH := 260.0
const POSE := Vector3(0.0, 1.16, 1.98)
const COPIED_EVERY_S := 0.5
## What day, night and weather change in the world's environment.
const COPIED: Array[StringName] = [
	&"ambient_light_color",
	&"ambient_light_energy",
	&"background_energy_multiplier",
	&"fog_light_color",
	&"fog_light_energy",
	&"fog_density",
	&"fog_sky_affect",
]

## Layers the mirrors do not see.
var hidden_layers := 0

var _car: Node3D
var _lens := Camera3D.new()
var _wait := 0.0
var _skip := false


static func opening_tan() -> Vector2:
	return Vector2(ACROSS_TAN, ACROSS_TAN * PIXELS.y / PIXELS.x)


func _init() -> void:
	size = PIXELS
	# Linear light: the main view does the tone mapping, once.
	use_hdr_2d = true
	screen_space_aa = Viewport.SCREEN_SPACE_AA_FXAA
	positional_shadow_atlas_size = 0
	render_target_update_mode = SubViewport.UPDATE_DISABLED


func _ready() -> void:
	_lens.keep_aspect = Camera3D.KEEP_WIDTH
	_lens.fov = rad_to_deg(2.0 * atan(ACROSS_TAN))
	_lens.far = REACH
	_lens.cull_mask = 0xFFFFF & ~hidden_layers
	_lens.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	add_child(_lens)
	_lens.make_current()


func watch_from(car: Node3D) -> void:
	_car = car


func stop() -> void:
	render_target_update_mode = SubViewport.UPDATE_DISABLED


## Call once per frame while a mirror is in sight.
func refresh(delta: float) -> void:
	_wait -= delta
	if _wait <= 0.0:
		_wait = COPIED_EVERY_S
		_copy_environment()
	_skip = not _skip
	if _skip:
		return
	var body := _car.get_global_transform_interpolated()
	# Looks backwards: +Z of the car.
	_lens.global_transform = body * Transform3D(Basis(Vector3.UP, PI), POSE)
	render_target_update_mode = SubViewport.UPDATE_ONCE


func _copy_environment() -> void:
	var world := _car.get_world_3d()
	var source := world.environment
	if source == null:
		return
	if _lens.environment == null or _lens.environment.sky != source.sky:
		var plain := source.duplicate() as Environment
		plain.ssao_enabled = false
		plain.ssil_enabled = false
		plain.ssr_enabled = false
		plain.sdfgi_enabled = false
		plain.glow_enabled = false
		plain.volumetric_fog_enabled = false
		plain.adjustment_enabled = false
		plain.tonemap_mode = Environment.TONE_MAPPER_LINEAR
		plain.tonemap_exposure = 1.0
		_lens.environment = plain
	for field in COPIED:
		_lens.environment.set(field, source.get(field))
