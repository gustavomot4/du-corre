# Fire at the exhaust: a burst when fuel goes off in the pipe and a blue tongue while
# the nitrous flows. The bangs come from `DcCar.popped`, the same the sound follows.
extends MeshInstance3D

const SHADER := preload("res://cars/finish/flame.gdshader")
const SIZE := Vector2(0.26, 0.62)
## How fast a burst dies, 1/s.
const DYING := 8.5
const FLASH_ENERGY := 1.7
const FLASH_RANGE_M := 3.2
## The same as in neon.gd, for the same reason.
const REHEARSAL_S := 0.8

var _car: Node3D
var _material := ShaderMaterial.new()
var _flash := OmniLight3D.new()
var _heat := 0.0
var _rehearsal_s := REHEARSAL_S


func _init(car: Node3D) -> void:
	name = "ExhaustFire"
	_car = car
	_material.shader = SHADER
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_flash.omni_range = FLASH_RANGE_M
	_flash.light_color = Color("ff9a4a")
	_flash.visible = false
	add_child(_flash)
	_car.connect("popped", _on_popped)


func _process(delta: float) -> void:
	_rehearsal_s -= delta
	_heat = maxf(_heat - delta * DYING, 0.0)
	var gas := float(_car.call("nitro_flow"))
	var burning := _heat > 0.01 or gas > 0.01
	visible = burning or _rehearsal_s > 0.0
	_flash.visible = burning
	if not burning:
		return
	_material.set_shader_parameter("heat", _heat)
	_material.set_shader_parameter("gas", gas)
	_flash.light_color = Color("ff9a4a") if _heat > gas else Color("5a8cff")
	_flash.light_energy = FLASH_ENERGY * maxf(_heat, gas * 0.45)


## Where the pipes end, looking out of them, in the frame of this node.
func leave_from(mouths: Array[Transform3D]) -> void:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for mouth in mouths:
		for turn: float in [PI * 0.25, PI * 0.75]:
			var across := Vector3(cos(turn), sin(turn), 0.0) * SIZE.x * 0.5
			var out := Vector3(0.0, 0.0, SIZE.y)
			for corner: Vector2 in [
				Vector2(0, 0),
				Vector2(1, 0),
				Vector2(1, 1),
				Vector2(0, 0),
				Vector2(1, 1),
				Vector2(0, 1)
			]:
				tool.set_uv(corner)
				tool.add_vertex(mouth * (across * (corner.x * 2.0 - 1.0) + out * corner.y))
	mesh = tool.commit()
	mesh.surface_set_material(0, _material)
	_flash.position = mouths[0] * Vector3(0.0, 0.0, 0.25)


func _on_popped(force: float) -> void:
	_heat = clampf(maxf(_heat, 0.35 + 0.65 * force), 0.0, 1.0)
	_material.set_shader_parameter("seed", randf() * 9.0)
