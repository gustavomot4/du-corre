extends RefCounted

const LED := Color("bfdeff")
const SODIUM := Color("ffb05a")
const LED_POWER := 8.8
const SODIUM_POWER := 10.1


class Fixture:
	var side: int
	var index: int
	var at: Vector3
	var glass: StandardMaterial3D
	var light: OmniLight3D
	var slot := -1
	var gain := 1.


var fixtures: Array[Fixture] = []
var active_scheme := ""


func lens(lab, side: int, index: int, fallback: Material) -> Material:
	var item := Fixture.new()
	item.side = side
	item.index = index
	item.at = Vector3(side*4.6,7.64,lab.pole_z(side,index))
	item.glass = fallback.duplicate() as StandardMaterial3D
	# A fonte fica só 24 cm abaixo do difusor. Evitar o brilho especular da própria lâmpada.
	item.glass.metallic_specular = 0.
	fixtures.append(item)
	return item.glass


func build(lab) -> void:
	# As duas calçadas iluminam o mesmo eixo. Ordenar pelas cotas reais da rede,
	# inclusive o par quase alinhado e o vão maior nas esquinas da transversal.
	fixtures.sort_custom(func(a, b): return a.at.z > b.at.z)
	for i in fixtures.size():
		var item := fixtures[i]
		for lamp in lab.street_lights:
			if item.at.is_equal_approx(lamp.position):
				item.light = lamp
				break
		item.slot = lab.source_positions.find(item.at)
		if not item.light:
			push_error("Poste sem luz em %s" % item.at)
			continue
		var before := fixtures[i-1].at.z-item.at.z if i>0 else 10.5
		var after := item.at.z-fixtures[i+1].at.z if i+1<fixtures.size() else 10.5
		# Projeção do alcance na linha central da pista, com folga para a atenuação.
		var reach := maxf(10.5,maxf(before,after)*.5+3.5)
		item.light.omni_range = Vector3(item.at.x,item.at.y,reach).length()
		item.gain = lerpf(.86,1.,smoothstep(0.,9.,minf(before,after)))


func _warm(item: Fixture) -> bool:
	if active_scheme != "mixed":
		return active_scheme == "sodium"
	# LED do lado do hatch e recorte âmbar do lado oposto. O retrofit muda
	# de calçada por trecho, para evitar alternância a cada poste.
	return (item.side < 0) == (item.index in [0,3,4,7,8])


func _radiance(lamp: OmniLight3D) -> Vector3:
	var linear := lamp.light_color.srgb_to_linear()
	return Vector3(linear.r,linear.g,linear.b)*(.59*lamp.light_energy/9.)


func apply(lab, scheme: String) -> void:
	active_scheme = scheme
	for item in fixtures:
		# A montagem herdada chama set_day antes de build vincular as luzes.
		if not item.light:
			continue
		var warm := _warm(item)
		var lamp := item.light
		lamp.light_color = SODIUM if warm else LED
		lamp.light_energy = 0. if lab.day else item.gain*(SODIUM_POWER if warm else LED_POWER)
		lamp.shadow_enabled = item.index<2 and not lab.switches.has("no-shadows")
		item.glass.albedo_color = Color("bdc6cb") if lab.day else Color.BLACK
		item.glass.emission = lamp.light_color
		item.glass.emission_energy_multiplier = lamp.light_energy*.38
		if item.slot >= 0:
			lab.source_colors[item.slot] = _radiance(lamp)
	lab.road.set_shader_parameter("radiance",lab.source_colors)


func validate(lab) -> bool:
	if fixtures.size()!=20 or lab.source_positions.size()!=14 or lab.source_colors.size()!=14:
		return false
	if active_scheme not in ["led","sodium","mixed"]:
		return false
	var shadows := 0
	var reflections := 0
	var warm := 0
	var seen := {}
	for item in fixtures:
		var lamp := item.light
		if not is_instance_valid(lamp) or seen.has(lamp) or not lamp.position.is_equal_approx(item.at):
			return false
		seen[lamp] = true
		if lamp.omni_range<13. or lamp.omni_range>17. or (lamp.light_energy==0.)!=lab.day:
			return false
		if lamp.light_color!=item.glass.emission or not item.glass.emission_enabled:
			return false
		if not is_equal_approx(item.glass.emission_energy_multiplier,lamp.light_energy*.38):
			return false
		warm += int(lamp.light_color==SODIUM)
		shadows += int(lamp.shadow_enabled)
		if (item.slot>=0)!=(item.index<3):
			return false
		if item.slot>=0:
			if lab.source_positions[item.slot]!=item.at or not lab.source_colors[item.slot].is_equal_approx(_radiance(lamp)):
				return false
			reflections += 1
	return reflections==6 and shadows==(0 if lab.switches.has("no-shadows") else 4) \
		and warm=={"led":0,"sodium":20,"mixed":10}[active_scheme]
