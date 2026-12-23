# Paint, rubber, glass and lamp materials of a generated car. One palette per
# car: the overrides live on the instance, never on the shared mesh.
# Production version of Codex's art/lab/auto_finish.gd. Both shaders in this
# folder are plain copies of art/lab/auto_*.gdshader: change them there first.
# The keys are the material names written by art/cars/hatch-v3/road.cjs.
extends RefCounted

enum Turn { LEFT = -1, OFF = 0, RIGHT = 1, HAZARD = 2 }

const SURFACE := preload("res://cars/finish/auto_surface.gdshader")
const OPTICS := preload("res://cars/finish/auto_optics.gdshader")
const FINISHES := {"pintura": 0, "vidroEscuro": 1, "vidro": 1, "trim": 2, "pneu": 3}
const LAMPS := {
	"lanterna": 0,
	"brake": 1,
	"lanternaBranca": 2,
	"pisca": 3,
	"lampada": 4,
	"farol": 5,
	"cromado": 6,
}
## How much brighter the lens is on high beam.
const HIGH_BEAM := 1.9
# Painted details share the bodywork material.
const ALIASES := {"pinturaDet": "pintura"}

var _palette: Dictionary[String, Material] = {}


## Swaps the materials under `root`. Returns false when the model lacks one of
## the materials the lamps and the paint need.
func bind(root: Node) -> bool:
	_palette.clear()
	for node: MeshInstance3D in root.find_children("*", "MeshInstance3D", true, false):
		for index in node.mesh.get_surface_count():
			var original := node.mesh.surface_get_material(index) as StandardMaterial3D
			if original == null:
				continue
			var key: String = ALIASES.get(original.resource_name, original.resource_name)
			if not _palette.has(key):
				_palette[key] = _material(key, original)
			node.set_surface_override_material(index, _palette[key])
	return _palette.has_all(["pintura", "vidroEscuro", "trim", "pneu"] + LAMPS.keys())


func material(key: String) -> Material:
	return _palette.get(ALIASES.get(key, key))


## `wetness` and `dirt` go from 0 to 1.
func paint(color: Color, wetness: float, dirt: float) -> void:
	for key: String in FINISHES:
		var material := _palette.get(key) as ShaderMaterial
		if material != null:
			material.set_shader_parameter("base_color", color)
			material.set_shader_parameter("wetness", clampf(wetness, 0.0, 1.0))
			material.set_shader_parameter("dirt", clampf(dirt, 0.0, 1.0))


## `high`: the headlights are on high beam, which also works with the rest off.
func light(running: bool, brake: float, turn: Turn, reverse: bool, high := false) -> void:
	var on := float(running)
	var head := HIGH_BEAM if high else on
	var levels := Vector4(head, on, clampf(brake, 0.0, 1.0), float(reverse))
	for key: String in LAMPS:
		var material := _palette.get(key) as ShaderMaterial
		if material != null:
			material.set_shader_parameter("levels", levels)
			material.set_shader_parameter("turn", turn)


## What a crash broke, as `DcCar.damage_report` tells it.
func break_glass(lamps_out: PackedInt32Array, cracks: PackedVector4Array) -> void:
	var out := Vector4(lamps_out[0], lamps_out[1], lamps_out[2], lamps_out[3])
	for key: String in LAMPS:
		var lamp := _palette.get(key) as ShaderMaterial
		if lamp != null:
			lamp.set_shader_parameter("broken", out)
	for key: String in ["vidro", "vidroEscuro"]:
		var glass := _palette.get(key) as ShaderMaterial
		if glass != null:
			glass.set_shader_parameter("cracks", cracks)


func _material(key: String, original: StandardMaterial3D) -> Material:
	if FINISHES.has(key) or LAMPS.has(key):
		var material := ShaderMaterial.new()
		material.resource_name = key
		material.shader = SURFACE if FINISHES.has(key) else OPTICS
		material.set_shader_parameter("kind", FINISHES.get(key, LAMPS.get(key)))
		return material
	# Lenses, mirrors and small parts keep the generator's own finish.
	if key not in ["aroLiga", "preto", "rim", "bolt"]:
		return original
	var metal := original.duplicate() as StandardMaterial3D
	match key:
		"aroLiga":
			metal.metallic = 0.79
			metal.roughness = 0.27
			metal.clearcoat_enabled = true
			metal.clearcoat = 0.5
			metal.clearcoat_roughness = 0.24
		"preto":
			metal.roughness = 0.54
			metal.metallic_specular = 0.32
		"rim":
			metal.roughness = 0.21
		"bolt":
			metal.albedo_color = Color("545962")
	return metal
