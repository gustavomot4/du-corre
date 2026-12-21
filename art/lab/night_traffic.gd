extends RefCounted

const GRAPHITE := Vector3(-1.75, 0, -16)
const PATROL := Vector3(5.2, 0, -30)
const PULSES := [&"pulse_a", &"pulse_b"]

var patrol: Node3D
var graphite: MeshInstance3D
var lenses: Array[StandardMaterial3D] = []
var bounce: SpotLight3D
var active := false


func build(lab):
	if lab.switches.has("no-traffic"):
		return
	for car in lab.get_children():
		if not car is Node3D:
			continue
		if car.position.is_equal_approx(GRAPHITE):
			for panel in car.find_children("pintura*", "MeshInstance3D", true, false):
				var paint: StandardMaterial3D = panel.mesh.surface_get_material(0).duplicate()
				paint.albedo_color = Color("384451")
				paint.roughness = .29
				panel.material_override = paint
				graphite = panel
		if car.position.is_equal_approx(PATROL):
			patrol = car
	assert(graphite and patrol and lab.flashers.size() == 2)
	var livery := _livery()
	for panel in patrol.find_children("pintura*", "MeshInstance3D", true, false):
		panel.material_override = livery
	_lightbar(lab)
	lab.road.set_shader_parameter("local_patrol", true)
	# A empena da oficina fica a 12 m da barra. Confinar a luz à esquina
	# em vez de aumentar o raio das duas lâmpadas sobre o carro.
	bounce = SpotLight3D.new()
	lab.add_child(bounce)
	bounce.position = Vector3(9.5, 2.4, -34.5)
	bounce.look_at(Vector3(12.9, 2.5, -40.))
	bounce.spot_angle = 28.
	bounce.spot_range = 9.5
	bounce.spot_attenuation = 1.3
	bounce.light_volumetric_fog_energy = 0.
	apply(lab, true, 0.)


func _stencil() -> ImageTexture:
	# Desenho próprio de 20 × 28 unidades. Os cortes em P, A e R
	# prendem o miolo das letras à máscara de pintura.
	var stem := [0,0, 6,0, 6,28, 0,28]
	var glyphs := {
		"P": [stem, [8,0, 16,0, 20,4, 20,14, 16,18, 8,18, 8,13,
			13,13, 14,12, 14,6, 13,5, 8,5]],
		"A": [[0,28, 4,0, 9,0, 7,17, 13,17, 11,0, 16,0, 20,28,
			14,28, 13.5,22, 6.5,22, 6,28]],
		"T": [[0,0, 20,0, 20,6, 13,6, 13,28, 7,28, 7,6, 0,6]],
		"R": [stem, [8,0, 16,0, 20,4, 20,13, 16,17, 21,28, 14,28,
			9,17, 8,17, 8,12, 13,12, 14,11, 14,6, 13,5, 8,5]],
		"U": [[0,0, 6,0, 6,21, 7,22, 13,22, 14,21, 14,0, 20,0,
			20,24, 16,28, 4,28, 0,24]],
		"L": [[0,0, 6,0, 6,22, 19,22, 19,28, 0,28]],
		"H": [[0,0, 6,0, 6,11, 14,11, 14,0, 20,0, 20,28, 14,28,
			14,17, 6,17, 6,28, 0,28]],
	}
	# Quatro amostras por unidade em cada eixo. Os mipmaps preservam
	# a cobertura das diagonais quando a viatura se afasta.
	var mask := Image.create(784, 144, false, Image.FORMAT_L8)
	var column := 16
	for letter in "PATRULHA":
		for outline in glyphs[letter]:
			var polygon := PackedVector2Array()
			for i in range(0, outline.size(), 2):
				polygon.append(Vector2(outline[i], outline[i + 1]) * 4.)
			for y in 112:
				for x in 84:
					if Geometry2D.is_point_in_polygon(Vector2(x + .5, y + .5), polygon):
						mask.set_pixel(column + x, y + 16, Color.WHITE)
		column += 96
	mask.generate_mipmaps()
	return ImageTexture.create_from_image(mask)


func _livery() -> ShaderMaterial:
	# A projeção nas duas portas acompanha o relevo da própria chapa.
	var paint := ShaderMaterial.new()
	paint.shader = Shader.new()
	paint.shader.code = """
shader_type spatial;
uniform sampler2D stencil : filter_linear_mipmap_anisotropic, repeat_disable;
varying vec3 panel;
void vertex() { panel = VERTEX; }
void fragment() {
	vec3 navy = vec3(.012, .030, .061);
	vec3 white = vec3(.79, .83, .84);
	vec3 color = navy;
	if (panel.y > 1.32) color = white;
	if (abs(panel.z) > .69 && panel.y < .955 && panel.y > .245) {
		float cut = panel.x + .55 * (panel.y - .62);
		if (cut > -.80 && panel.x < .64) color = white;
		if (abs(cut + .89) < .036 || abs(panel.y - .413) < .023)
			color = vec3(.88,.54,.068);
		vec2 uv = vec2((panel.x - .075) * sign(panel.z), .704 - panel.y);
		uv = uv / vec2(.98,.184) + .5;
		if (max(abs(uv.x-.5),abs(uv.y-.5)) < .5)
			color = mix(color, navy, texture(stencil, uv).r);
	}
	ALBEDO = color;
	ROUGHNESS = .27;
	METALLIC = .26;
	CLEARCOAT = .82;
}
"""
	paint.set_shader_parameter("stencil", _stencil())
	return paint


func _part(at: Vector3, size: Vector3, material: Material):
	var box := BoxMesh.new()
	box.size = size
	box.material = material
	var part := MeshInstance3D.new()
	part.mesh = box
	part.position = at
	patrol.add_child(part)


func _lightbar(lab):
	# O eixo X local aponta para a frente. O centro do teto fica atrás da origem.
	var frame: StandardMaterial3D = lab.material(Color("1b2229"))
	_part(Vector3(-.54, 1.496, 0), Vector3(.25, .036, 1.22), frame)
	_part(Vector3(-.54, 1.61, 0), Vector3(.23, .022, 1.20), frame)
	_part(Vector3(-.54, 1.555, 0), Vector3(.235, .09, .22), frame)
	for i in 2:
		var side := -1. if i else 1.
		var lamp: OmniLight3D = lab.flashers[i]
		var lens: StandardMaterial3D = lab.material(lamp.light_color, 1.)
		lenses.append(lens)
		_part(Vector3(-.54, 1.446, side*.44), Vector3(.19, .076, .085), frame)
		_part(Vector3(-.54, 1.556, side*.35), Vector3(.227, .086, .48), lens)
		for z in [.27, .43]:
			_part(Vector3(-.54, 1.556, side*z), Vector3(.23, .087, .012), frame)
		# Fonte um pouco além da calha para a luz raspar o vidro lateral.
		lamp.position = patrol.transform * Vector3(-.42, 1.82, side*.99)
		lamp.omni_range = 5.8
		lamp.light_volumetric_fog_energy = .24


func apply(lab, enabled: bool, phase: float):
	if not patrol:
		return
	if active != enabled:
		active = enabled
		patrol.visible = enabled
		bounce.visible = enabled
		var parked: PackedVector2Array = lab.traffic_centers.duplicate()
		if not enabled:
			parked[3] = Vector2(1000., 1000.)
		lab.road.set_shader_parameter("parked", parked)
	var wave := clampf(phase, -1., 1.)
	for i in 2:
		var lamp: OmniLight3D = lab.flashers[i]
		var level := (.56 + .44 * (wave if i else -wave)) if enabled else 0.
		lamp.visible = enabled
		lamp.light_energy = level * 5.6
		lenses[i].emission_energy_multiplier = level * 7.5
		lab.road.set_shader_parameter(PULSES[i], level * .83)
	bounce.light_color = lab.RED.lerp(lab.BLUE, .5 + .44 * wave)
	bounce.light_energy = 4.8 if enabled else 0.


func validate(lab) -> bool:
	if lab.switches.has("no-traffic"):
		return not patrol and lenses.is_empty() and lab.flashers.is_empty()
	if not patrol or not graphite or lenses.size() != 2 or lab.flashers.size() != 2:
		return false
	if patrol.visible != active or bounce.visible != active or not graphite.visible:
		return false
	if not graphite.material_override or graphite.material_override == graphite.mesh.surface_get_material(0):
		return false
	var parked: PackedVector2Array = lab.road.get_shader_parameter("parked")
	if parked.size() != 4 or (parked[3] == lab.traffic_centers[3]) != active:
		return false
	for i in 2:
		if lab.flashers[i].visible != active or (lab.flashers[i].light_energy > 0.) != active:
			return false
		if (lenses[i].emission_energy_multiplier > 0.) != active:
			return false
		if (lab.road.get_shader_parameter(PULSES[i]) > 0.) != active:
			return false
	return true
