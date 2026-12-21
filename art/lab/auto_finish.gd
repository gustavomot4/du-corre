extends RefCounted

# Uma paleta por automóvel. A substituição fica na instância, nunca no ArrayMesh.
const SURFACE := preload("res://auto_surface.gdshader")
const OPTICS := preload("res://auto_optics.gdshader")
const FINISHES := {
	"pintura": 0, "vidroEscuro": 1, "vidro": 1, "trim": 2, "pneu": 3,
}
const LAMPS := {
	"lanterna": 0, "brake": 1, "lanternaBranca": 2, "pisca": 3,
	"lampada": 4, "farol": 5, "cromado": 6,
}
var _palette: Dictionary[String, Material] = {}
var _studio := false


func bind(root: Node3D) -> void:
	_palette.clear()
	_studio = not root.has_node("WheelFL") and not root.has_node("Body")
	for node: MeshInstance3D in root.find_children("*", "MeshInstance3D", true, false):
		if node.mesh == null:
			continue
		for index in node.mesh.get_surface_count():
			var original := node.mesh.surface_get_material(index) as StandardMaterial3D
			if not original:
				continue
			var key := original.resource_name
			if key == "pinturaDet":
				key = "pintura"
			if not _palette.has(key):
				_palette[key] = _material(key, original)
			node.set_surface_override_material(index, _palette[key])
	paint(Color("959fad"), 0.0, 0.0)
	lights(false, false, 0.0, 0, false)


func _material(key: String, original: StandardMaterial3D) -> Material:
	if FINISHES.has(key) or LAMPS.has(key):
		var m := ShaderMaterial.new()
		m.resource_name = key
		m.shader = SURFACE if FINISHES.has(key) else OPTICS
		m.set_shader_parameter("kind", FINISHES.get(key, LAMPS.get(key)))
		m.set_shader_parameter("studio", _studio)
		return m
	# Preserva lente transparente, espelhos e peças com o acabamento do gerador.
	if key not in ["aroLiga", "preto", "rim", "bolt"]:
		return original
	var metal := original.duplicate() as StandardMaterial3D
	match key:
		"aroLiga":
			metal.metallic = .79
			metal.roughness = .27
			metal.clearcoat_enabled = true
			metal.clearcoat = .5
			metal.clearcoat_roughness = .24
		"preto":
			metal.roughness = .54
			metal.metallic_specular = .32
		"rim":
			metal.roughness = .21
		"bolt":
			metal.albedo_color = Color("545962")
	return metal


func paint(color: Color, wetness: float, dirt: float) -> void:
	for key in FINISHES:
		var m := _palette.get(key) as ShaderMaterial
		if m:
			m.set_shader_parameter("base_color", color)
			m.set_shader_parameter("wetness", clampf(wetness, 0., 1.))
			m.set_shader_parameter("dirt", clampf(dirt, 0., 1.))


func lights(head: bool, tail: bool, brake: float, turn: int, reverse: bool) -> void:
	var levels := Vector4(float(head), float(tail), clampf(brake, 0., 1.), float(reverse))
	for key in LAMPS:
		var m := _palette.get(key) as ShaderMaterial
		if m:
			m.set_shader_parameter("levels", levels)
			m.set_shader_parameter("turn", turn)


func validate() -> bool:
	return (
		_palette.has_all(["pintura", "trim", "pneu", "lens", "aroLiga"])
		and (_palette.has("vidroEscuro") or _palette.has("vidro"))
		and _palette.has_all(LAMPS.keys())
	)
