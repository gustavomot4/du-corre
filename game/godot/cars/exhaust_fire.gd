# Fire at the exhaust: a burst when fuel goes off in the pipe and a jet while the
# nitrous flows, which starts with a burst of its own. The bangs come from
# `DcCar.popped`, the same the sound follows. Every car has its own, rivals too.
extends MeshInstance3D

const SHADER := preload("res://cars/finish/flame.gdshader")

# To make the nitro stronger or weaker, start here.
## How far the jet goes past the pipe standing still, m. Speed stretches it.
const JET_REACH_M := 1.15
## How far a burst goes, m.
const BURST_REACH_M := 0.8
## Half the width of the fire at its widest, m.
const GIRTH_M := 0.125
const BRIGHTNESS := 1.0
## Light on the road and on the car, for a burst and for the jet.
const BURST_LIGHT := 2.6
const JET_LIGHT := 1.9

## How fast a burst dies, 1/s, and the one that opens the nitrous, which lasts longer.
const DYING := 8.5
const OPENING_DYING := 3.4
## The gas flowing this much means the button was just pressed.
const OPENING_FLOW := 0.12
const FLASH_RANGE_M := 4.2
const ORANGE := Color("ff9a4a")
const BLUE := Color("5a8cff")
## The air stretches the fire up to this speed.
const WIND_FULL_KMH := 140.0
## Puffs and sparks per mouth.
const PUFFS := 16
const SPARKS := 7
## The same as in neon.gd, for the same reason.
const REHEARSAL_S := 0.8

var _car: Node3D
var _material := ShaderMaterial.new()
var _flash := OmniLight3D.new()
var _heat := 0.0
var _dying := DYING
var _flowing := false
var _rehearsal_s := REHEARSAL_S


func _init(car: Node3D) -> void:
	name = "ExhaustFire"
	_car = car
	_material.shader = SHADER
	_material.set_shader_parameter("gas_reach", JET_REACH_M)
	_material.set_shader_parameter("heat_reach", BURST_REACH_M)
	_material.set_shader_parameter("girth", GIRTH_M)
	_material.set_shader_parameter("power", BRIGHTNESS)
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	# The shader draws the fire past the corners of the mesh, which are all at the pipes.
	extra_cull_margin = 4.0
	_flash.omni_range = FLASH_RANGE_M
	_flash.light_color = ORANGE
	_flash.light_specular = 0.6
	_flash.visible = false
	add_child(_flash)
	_car.connect("popped", _on_popped)


func _process(delta: float) -> void:
	# Behind the curtain the street is not always drawn (light_rehearsal.gd).
	if not get_viewport().disable_3d:
		_rehearsal_s -= delta
	_heat = maxf(_heat - delta * _dying, 0.0)
	var gas := float(_car.call("nitro_flow"))
	if gas > OPENING_FLOW and not _flowing:
		_burst(1.0, OPENING_DYING)
	_flowing = gas > OPENING_FLOW
	var burning := _heat > 0.01 or gas > 0.01
	visible = burning or _rehearsal_s > 0.0
	_flash.visible = burning
	if not burning:
		return
	_material.set_shader_parameter("heat", _heat)
	_material.set_shader_parameter("gas", gas)
	var kmh := absf(float(_car.call("speed_kmh")))
	_material.set_shader_parameter("wind", clampf(kmh / WIND_FULL_KMH, 0.0, 1.0))
	var ms := Time.get_ticks_msec()
	var flicker := 0.88 + 0.08 * sin(ms * 0.061) + 0.04 * sin(ms * 0.143)
	_flash.light_color = BLUE.lerp(ORANGE, _heat / maxf(_heat + gas, 0.01))
	_flash.light_energy = maxf(BURST_LIGHT * _heat, JET_LIGHT * gas) * flicker


## Where the pipes end, looking out of them, in the frame of this node.
func leave_from(mouths: Array[Transform3D]) -> void:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var middle := Vector3.ZERO
	for m in mouths.size():
		var out := mouths[m].basis.z.normalized()
		middle += (mouths[m].origin + out * 0.35) / mouths.size()
		for i in PUFFS + SPARKS:
			var own := fposmod((m * 31 + i) * 0.618034, 1.0)
			# From 1 on it is a spark to flame.gdshader.
			var turn := float(i) / PUFFS if i < PUFFS else 1.0 + float(i - PUFFS) / SPARKS
			for corner: Vector2 in [
				Vector2(0, 0),
				Vector2(1, 0),
				Vector2(1, 1),
				Vector2(0, 0),
				Vector2(1, 1),
				Vector2(0, 1)
			]:
				tool.set_normal(out)
				tool.set_uv(corner)
				tool.set_uv2(Vector2(turn, own))
				tool.add_vertex(mouths[m].origin)
	mesh = tool.commit()
	mesh.surface_set_material(0, _material)
	_material.set_shader_parameter("road", -position.y)
	_flash.position = middle


func _burst(force: float, dying: float) -> void:
	_heat = clampf(maxf(_heat, force), 0.0, 1.0)
	_dying = dying
	_material.set_shader_parameter("seed", randf() * 9.0)


func _on_popped(force: float) -> void:
	_burst(0.35 + 0.65 * force, DYING)
