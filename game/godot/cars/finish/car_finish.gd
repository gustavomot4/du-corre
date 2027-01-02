# Paint, rubber, glass and lamp materials of a generated car. One palette per
# car: the overrides live on the instance, never on the shared mesh.
# Production version of Codex's art/lab/auto_finish.gd. Both shaders in this
# folder are plain copies of art/lab/auto_*.gdshader: change them there first.
# The keys are the material names the generators in art/cars write.
extends RefCounted

enum Turn { LEFT = -1, OFF = 0, RIGHT = 1, HAZARD = 2 }

const SURFACE := preload("res://cars/finish/auto_surface.gdshader")
const OPTICS := preload("res://cars/finish/auto_optics.gdshader")
const Models := preload("res://cars/models.gd")
const Wraps := preload("res://cars/finish/wraps.gd")
const FINISHES := {
	"pintura": 0,
	"cacamba": 0,
	"vidroEscuro": 1,
	"vidro": 1,
	"trim": 2,
	"pneu": 3,
	"carbono": 4,
	"tela": 5
}
## Painted like the body. The bed of a pickup has its own key because a wrap, which is
## laid from the side, would come out on its inner walls too.
const PAINTED: PackedStringArray = ["pintura", "cacamba"]
const LAMPS := {
	"lanterna": 0,
	"brake": 1,
	"lanternaBranca": 2,
	"pisca": 3,
	"lampada": 4,
	"farol": 5,
	"cromado": 6,
}
## Styles of the parts, in the order the shaders count them. The first is the
## original.
const COATS: PackedStringArray = [
	"", "metallic", "pearl", "candy", "flip", "satin", "matte", "brushed", "carbon", "chrome"
]
const FILMS: PackedStringArray = ["", "light", "dark", "limo", "mirror", "rainbow"]
const HEADLIGHTS: PackedStringArray = ["", "black", "yellow", "xenon", "halo"]
const TAILLIGHTS: PackedStringArray = ["", "smoked", "crystal", "led"]
## Seats still in the car on each diet, as the windows show them: driver, passenger, rear.
const SEATED := {
	"strip": Vector3(1.0, 1.0, 0.0),
	"panels": Vector3(1.0, 0.0, 0.0),
	"bones": Vector3(1.0, 0.0, 0.0),
}
## Colour of the plastic over the headlamps, by HEADLIGHTS.
const LENSES: Array[Color] = [
	Color(0.764, 0.824, 0.867, 0.19),
	Color(0.35, 0.38, 0.42, 0.24),
	Color(1.0, 0.74, 0.12, 0.42),
	Color(0.72, 0.84, 1.0, 0.17),
	Color(0.6, 0.68, 0.78, 0.17),
]
## Colour of the light, for whoever lights the street with it.
const BEAMS: Array[Color] = [
	Color(1.0, 0.93, 0.82),
	Color(1.0, 0.93, 0.82),
	Color("ffc94a"),
	Color("c4dcff"),
	Color("dfeaff")
]
## How much brighter the lens is on high beam.
const HIGH_BEAM := 1.9
# Painted details share the bodywork material.
const ALIASES := {"pinturaDet": "pintura"}
## The wrap that only changes the colour of the stripes the car came with.
const RECOLOUR := "recolour"
const RIM_COLOR := Color("c3c7cb")

var _palette: Dictionary[String, Material] = {}
var _caliper: Color
var _stripe: Color
var _surface := {}


## Swaps the materials under `root`. Returns false when the model lacks one of
## the materials the lamps and the paint need.
func bind(root: Node) -> bool:
	_palette.clear()
	for node: MeshInstance3D in root.find_children("*", "MeshInstance3D", true, false):
		dress(node)
	return _palette.has_all(["pintura", "vidroEscuro", "trim", "pneu"] + LAMPS.keys())


## Swaps the materials of one mesh by the car's own, from their names.
func dress(node: MeshInstance3D) -> void:
	for index in node.mesh.get_surface_count():
		var original := node.mesh.surface_get_material(index) as StandardMaterial3D
		if original == null:
			continue
		var key: String = ALIASES.get(original.resource_name, original.resource_name)
		if not _palette.has(key):
			_palette[key] = _material(key, original)
		node.set_surface_override_material(index, _palette[key])


func material(key: String) -> Material:
	return _palette.get(ALIASES.get(key, key))


## Tells the shaders how big this car is and where its lamps are, with what
## Models.measures says.
func fit(measures: Dictionary) -> void:
	_surface = measures["surface"]
	for key: String in FINISHES:
		if _palette.has(key):
			Models.tell(_palette[key], _surface)
	for key: String in LAMPS:
		if _palette.has(key):
			Models.tell(_palette[key], measures["optics"])


## The finish, the wrap, the film and the lamps of a `DcGarage.look()`.
func wear(look: Dictionary) -> void:
	var styles: Dictionary = look.get("styles", {})
	var tints: Dictionary = look.get("tints", {})
	var design: String = styles.get("wrap", "")
	var sheet := Wraps.sheet(design) if not design.is_empty() else null
	for key in PAINTED:
		_tell(key, "coat", _place(COATS, styles, "finish"))
		_tell(key, "second_color", tints.get("second", Color.WHITE))
	_tell("pintura", "wrapped", sheet != null)
	_tell("pintura", "wrap", sheet)
	_tell("pintura", "number_at", Wraps.number_of(design, Models.vector(_surface.get("sheet"))))
	for key: String in ["vidro", "vidroEscuro"]:
		_tell(key, "film", 1 + _place(FILMS, styles, "film"))
		_tell(key, "seated", SEATED.get(styles.get("diet", ""), Vector3.ONE))
	var head := _place(HEADLIGHTS, styles, "headlights")
	for key: String in ["farol", "lampada"]:
		_tell(key, "style", head)
	for key: String in ["lanterna", "brake", "lanternaBranca"]:
		_tell(key, "style", _place(TAILLIGHTS, styles, "taillights"))
	var lens := _palette.get("lens") as StandardMaterial3D
	if lens != null:
		lens.albedo_color = LENSES[head]
	var caliper := _palette.get("caliper") as StandardMaterial3D
	if caliper != null:
		caliper.albedo_color = tints.get("calipers", _caliper)
	var stripe := _palette.get("faixa") as StandardMaterial3D
	if stripe != null:
		var recoloured: bool = design == RECOLOUR and tints.has("second")
		stripe.albedo_color = tints["second"] if recoloured else _stripe
	var rim := _palette.get("aroLiga") as StandardMaterial3D
	if rim != null and tints.has("wheels"):
		rim.albedo_color = tints["wheels"]
		rim.metallic = 0.5
	elif rim != null:
		rim.albedo_color = RIM_COLOR
		rim.metallic = 0.79


## Colour of the headlights with the parts of this look.
static func beam_of(look: Dictionary) -> Color:
	return BEAMS[_place(HEADLIGHTS, look.get("styles", {}), "headlights")]


static func _place(order: PackedStringArray, styles: Dictionary, slot: String) -> int:
	return maxi(order.find(styles.get(slot, "")), 0)


func _tell(key: String, parameter: String, value: Variant) -> void:
	var material := _palette.get(key) as ShaderMaterial
	if material != null:
		material.set_shader_parameter(parameter, value)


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
	# Mirrors and small parts keep the generator's own finish.
	if (
		key
		not in [
			"aroLiga",
			"preto",
			"rim",
			"bolt",
			"lens",
			"caliper",
			"aluminio",
			"refletor",
			"serigrafia",
			"faixa",
			"saia",
			"aroAco",
			"cone",
			"led",
			"lona",
			"vinil"
		]
	):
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
		"caliper":
			_caliper = metal.albedo_color
		"aluminio":
			metal.metallic = 0.92
			metal.roughness = 0.34
		"faixa":
			_stripe = metal.albedo_color
			metal.roughness = 0.12
			metal.metallic_specular = 0.6
		"serigrafia":
			# Black print under the edge of the glass: as shiny as the glass.
			metal.roughness = 0.05
			metal.metallic_specular = 0.7
		"saia":
			metal.metallic = 0.35
			metal.roughness = 0.4
		"aroAco":
			metal.metallic = 0.5
			metal.roughness = 0.42
		"cone":
			metal.roughness = 0.82
		"led":
			metal.emission_enabled = true
			metal.emission = metal.albedo_color
		"lona":
			# Coated cloth: dull, but it still shines along the folds.
			metal.roughness = 0.62
			metal.metallic_specular = 0.4
			metal.cull_mode = BaseMaterial3D.CULL_DISABLED
		"vinil":
			metal.roughness = 0.68
			metal.metallic_specular = 0.45
		"refletor":
			metal.roughness = 0.18
			metal.clearcoat_enabled = true
	return metal
