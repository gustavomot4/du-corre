# Tubes under the car: what they throw on the road, drawn on a quad that lies on the
# contact shadow, and one lamp for the sills and the wheels.
extends MeshInstance3D

const Models := preload("res://cars/models.gd")
const SHADER := preload("res://cars/finish/neon.gdshader")
## In the order of neon.gdshader. The first is none.
const STYLES: PackedStringArray = ["", "under", "pulse", "wheels"]
const PULSE := 2
## The same as in neon.gdshader.
const SIZE := Vector2(4.8, 8.2)
const POWER := 1.25
const LAMP_ENERGY := 1.1
const LAMP_RANGE_M := 2.1
## Long enough to be drawn once behind any opening curtain: a material that shows up
## for the first time later streaks the screen black for a frame (D-069).
const REHEARSAL_S := 0.8

var _material := ShaderMaterial.new()
var _lamp := OmniLight3D.new()
var _style := 0
var _rehearsal_s := REHEARSAL_S


func _init() -> void:
	name = "Neon"
	_material.shader = SHADER
	_material.render_priority = 1
	var quad := PlaneMesh.new()
	quad.size = SIZE
	# neon.gdshader changes the depth from corner to corner.
	quad.subdivide_width = 10
	quad.subdivide_depth = 15
	quad.material = _material
	mesh = quad
	position.y = 0.004
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_lamp.position.y = 0.16
	_lamp.omni_range = LAMP_RANGE_M
	_lamp.light_specular = 0.4
	_lamp.distance_fade_enabled = true
	_lamp.distance_fade_begin = 35.0
	add_child(_lamp)
	wear("", Color.BLACK)


func _process(delta: float) -> void:
	# Behind the curtain the street is not always drawn (light_rehearsal.gd).
	if _rehearsal_s > 0.0 and not get_viewport().disable_3d:
		_rehearsal_s -= delta
		if _rehearsal_s <= 0.0:
			_settle()
	if _style != PULSE:
		return
	var beat := pow(0.5 + 0.5 * sin(Time.get_ticks_msec() * 0.0026), 1.6)
	_lamp.light_energy = LAMP_ENERGY * (0.22 + 0.95 * beat)


## `shadow` of Models.measures: how big the car over it is.
func fit(shadow: Dictionary) -> void:
	Models.tell(_material, shadow)


func wear(style: String, color: Color) -> void:
	_style = maxi(STYLES.find(style), 0)
	_material.set_shader_parameter("style", _style)
	_material.set_shader_parameter("color", color)
	_material.set_shader_parameter("power", POWER if _style > 0 else 0.0)
	_lamp.light_color = color
	_lamp.light_energy = LAMP_ENERGY
	_lamp.visible = _style > 0
	_settle()


func _settle() -> void:
	visible = _style > 0 or _rehearsal_s > 0.0
	set_process(_style == PULSE or _rehearsal_s > 0.0)
