extends RefCounted

# A rua fica em +Z. A passagem à direita do balcão leva ao salão do fundo.
var shop
var turned := preload("res://backbar.gd").new()
var iron: Material
var steel: Material
var red: Material
var enamel: Material
var ivory: Material
var gold: Material
var wood: Material
var white: Material
var lamp: Material
var glass: StandardMaterial3D
var bottle_tints: Array[Material]
var worn: Material
var vinyl: Material


func build(f) -> void:
	shop = f
	iron = f.mat("292623")
	steel = _finish("c7c6be", .215, .59)
	worn = _finish("afaea3", .34, .47, .25)
	vinyl = _finish("7d2619", .36, 0., .33)
	bottle_tints = [_finish("451f0d", .12), _finish("14402b", .13), _finish("83421b", .15)]
	red = _finish("9e2b1b", .28, .06, .215)
	enamel = f.mat("174846")
	ivory = f.mat("ead8ae")
	gold = f.mat("dfa13d")
	wood = _finish("73391c", .45, 0., .31)
	white = f.mat("f8f3de")
	lamp = f.mat("e4fcff", 3.2)
	glass = StandardMaterial3D.new()
	glass.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	glass.albedo_color = Color(.69, .87, .85, .17)
	glass.roughness = .095
	_shell()
	_fascia()
	_counter()
	_kitchen()
	_cooler()
	_table(2.27, .47)
	_table(2.77, -2.21)
	_table(2.18, -5.03)
	_light()
	var mesh := ArrayMesh.new()
	for surface: SurfaceTool in turned.surfaces.values():
		surface.commit(mesh)
	f.mesh(mesh, null, Vector3.ZERO)
	turned.surfaces.clear()


func _finish(tint: String, rough: float, metal := 0., relief := 0.) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = Color(tint)
	m.roughness = rough
	m.metallic = metal
	if relief > 0.:
		# O mapa de micro-relevo da rua dá marcas finas ao inox usado e ao courvin.
		m.normal_enabled = true
		m.normal_texture = shop.masonry.normal_texture
		m.normal_scale = relief
		m.uv1_triplanar = true
		m.uv1_world_triplanar = true
		m.uv1_scale = Vector3(1.8, 6.5, 2.25)
	return m


func _shell() -> void:
	var tile: Material = shop.wall("d7cfb6", 1)
	var plaster: Material = shop.wall("cfc3a3")
	var base: Material = shop.wall("235655", 1)
	shop.box(iron, 0, .075, -6, 8, .15, 12)
	var floors := [shop.mat("ae9d84"), shop.mat("ab977d"), shop.mat("b3a18a")]
	# Evita instanciar as lajotas atrás da parede do salão.
	shop.box(iron, 0, .155, -9.4, 8, .01, 5.2)
	for row in 17:
		for col in 20:
			var m: Material = floors[(row * row + col * 7 + col * row) % 3]
			if col in [1, 18] or row == 1:
				m = enamel
			shop.box(m, col * .4 - 3.8, .154, -.20 - .4 * row, .397, .012, .397)
	shop.box(plaster, 0, 3.88, -6, 8, .24, 12)
	shop.box(plaster, 0, 1.96, -11.9, 7.6, 3.6, .2)
	# Fundo recuado com uma porta de serviço e corredor à direita.
	shop.box(plaster, 0, 1.96, -6.57, 7.6, 3.6, .18)
	shop.box(wood, 2.36, 1.22, -6.44, 1, 2.12, .1)
	shop.box(iron, 2.36, 1.2, -6.38, .89, 2.08, .04)
	for i in 12:
		shop.box(wood, 2.36, .38 + i * .058, -6.35, .69, .042, .03)
	shop.label("WC", Vector3(2.36, 1.78, -6.34), .106, "efdcba")
	shop.box(steel, 2.07, 1.16, -6.32, .12, .025, .082)
	for side in [-1., 1.]:
		shop.box(plaster, side * 3.9, 1.96, -6.21, .2, 3.6, 11.58)
		shop.box(tile, side * 3.783, 1.11, -3.45, .034, 1.9, 6.06)
		shop.box(enamel, side * 3.756, 2.04, -3.45, .021, .08, 6.06)
		shop.box(enamel, side * 3.756, .23, -3.45, .021, .14, 6.06)
		shop.box(base, side * 3.55, 1.57, -.21, .9, 2.82, .42)
		shop.box(iron, side * 3.55, .25, .02, .9, .18, .04)
		for h in [.97, 1.09, 2.73]:
			shop.box(ivory, side * 3.55, h, .006, .9, .047, .012)
		shop.box(steel, side * 3.076, 1.54, -.12, .065, 2.76, .13)
		shop.box(iron, side * 3.036, 1.54, -.12, .018, 2.76, .058)
	shop.box(plaster, 0, 3.34, -.22, 8, .92, .44)
	for i in 5:
		shop.box(steel, 0, 2.65 + .054 * i, -.14, 6.12, .05, .038)
	shop.box(iron, 0, 2.607, -.14, 6.12, .055, .05)
	# Dois caixotes empilhados ao lado da porta de enrolar.
	for i in 2:
		var y := .315 + i * .31
		shop.box(iron, -3.52, y, .283, .55, .28, .375)
		for h in [-.135, -.037, .041, .131]:
			shop.box(red, -3.52, y + h, .283, .58, .046, .40)
		for j in 7:
			shop.box(red, -3.79 + j * .09, y, .482, .031, .30, .024)


func _fascia() -> void:
	var paint: Material = shop.mat("a52416", .46)
	var cream: Material = shop.mat("ffd889", .72)
	shop.box(shop.wall("858278", 3), 0, 2.99, .714, 7.96, .17, 1.48)
	shop.box(iron, 0, 3.45, 1.29, 7.87, .91, .226)
	shop.box(paint, 0, 3.45, 1.41, 7.78, .819, .03)
	for h in [3.103, 3.797]:
		shop.box(cream, 0, h, 1.43, 7.66, .024, .01)
	for x in [-2.05, 2.05]:
		shop.box(cream, x, 3.45, 1.43, .025, .48, .01)
		for y in [3.27, 3.63]:
			shop.box(cream, x * 1.43, y, 1.43, 1.06, .016, .01)
	for x in [-3.55, -1.32, 1.32, 3.55]:
		shop.tube(iron, Vector3(x, 3.11, 1.228), Vector3(x, 3.82, .0), .026)
		shop.box(iron, x, 3.82, .023, .125, .18, .046)
	shop.label("DUAS BICAS", Vector3(.014, 3.422, 1.436), .384, "592111")
	shop.label("DUAS BICAS", Vector3(0, 3.45, 1.447), .384, "ffedba", 1.04)
	shop.label("BAR E LANCHES", Vector3(-2.932, 3.45, 1.44), .125, "ffe7ae", .94)
	shop.label("DESDE 1987", Vector3(2.932, 3.45, 1.44), .147, "ffe7ae", .94)
	# Caixa dupla para leitura no sentido de quem passa pela calçada.
	for z in [.396, 1.052]:
		shop.tube(iron, Vector3(-3.52, 2.905, z), Vector3(-3.52, 2.76, z), .016)
	shop.box(iron, -3.52, 2.544, .724, .172, .432, .931)
	for sign_side in [-1., 1.]:
		shop.box(paint, -3.52 + .092 * sign_side, 2.544, .724, .018, .394, .891)
		shop.label("BAR", Vector3(-3.52 + .108 * sign_side, 2.544, .724), .219, "ffe5a6", .95, sign_side * PI * .5)
	# Lousa presa à coluna, na altura do olho.
	shop.box(wood, 3.54, 1.71, .036, .795, 1.14, .072)
	shop.box(iron, 3.54, 1.71, .081, .717, 1.057, .022)
	shop.label("HOJE TEM", Vector3(3.54, 2.09, .097), .075, "fecf73", .25)
	shop.box(ivory, 3.54, 1.974, .095, .51, .009, .005)
	for i in 4:
		var line: String = ["Pastel    8,00", "Bauru  18,00", "Caldo  12,00", "Suco     7,00"][i]
		shop.label(line, Vector3(3.54, 1.866 - .176 * i, .097), .056, "fff5dd", .27)


func _bottle(x: float, y: float, z: float, kind: int, opened := false) -> void:
	var paper: Material = [ivory, enamel, red, gold, iron, ivory][kind]
	var stripe: Material = [red, gold, ivory, enamel, gold, enamel][kind]
	var height: float = [.281, .25, .218, .292, .311, .242][kind]
	var r: float = [.037, .031, .034, .039, .036, .033][kind]
	var shoulder := height * (.68 if kind < 3 else .58)
	turned.lathe(bottle_tints[kind % 3], x, y, z, [Vector2(r - .005, 0), Vector2(r, .008),
		Vector2(r, shoulder - .019), Vector2(r - .003, shoulder - .008),
		Vector2(.018, shoulder + .012), Vector2(.013, height - .017),
		Vector2(.015, height - .012), Vector2(.015, height), Vector2(.01, height)], 14)
	var hem := .043 + .007 * (kind % 4)
	turned.lathe(paper, x, y, z, [Vector2(r + .001, hem), Vector2(r + .001, hem + .068)], 14)
	for h in [hem + .003, hem + .054]:
		turned.lathe(stripe, x, y, z, [Vector2(r + .002, h), Vector2(r + .002, h + .008)], 14)
	turned.lathe(paper, x, y, z, [Vector2(.016, height - .044), Vector2(.015, height - .023)], 12)
	if not opened:
		turned.lathe(stripe, x, y, z, [Vector2(.016, height - .012), Vector2(.016, height), Vector2(0, height)], 12)
	shop.tube(stripe, Vector3(x, y + hem + .034, z + r), Vector3(x, y + hem + .034, z + r + .003), .016)


func _setting(x: float, y: float, z: float) -> void:
	_bottle(x, y, z, 0 if x < 0 else 1, true)
	for dx in [-.144, .106]:
		var depth := z + .11 * sin(32. * dx + x)
		var level := .057 + .026 * cos(x * 8. + dx * 14.)
		var radius := .021 + level * .104
		turned.lathe(glass, x + dx, y, depth, [Vector2(.025, 0), Vector2(.034, .084),
			Vector2(.035, .112), Vector2(.032, .112), Vector2(.022, .009)], 12)
		turned.lathe(glass, x + dx, y, depth, [Vector2(.033, .076), Vector2(.036, .079),
			Vector2(.034, .084)], 12)
		turned.lathe(gold, x + dx, y, depth, [Vector2(.022, .01), Vector2(radius, level)], 12)
		turned.lathe(white, x + dx, y, depth, [Vector2(radius, level), Vector2(radius, level + .009),
			Vector2(0, level + .009)], 12)
		turned.lathe(wood, x + dx, y, depth, [Vector2(.044, 0), Vector2(.044, .003), Vector2(.023, .003)], 16)
	shop.box(steel, x + .233, y + .052, z - .081, .071, .104, .132)
	for i in 6:
		shop.box(white, x + .213 + i * .008, y + .12, z - .081, .007, .043 + sin(i + x) * .022, .104, Basis(Vector3.RIGHT, .08 * i - .14))


func _counter() -> void:
	shop.box(iron, -1.28, .254, -1.71, 4.76, .188, .61)
	shop.box(shop.wall("286362", 1), -1.28, .75, -1.71, 4.91, .85, .67)
	shop.box(iron, -1.28, 1.197, -1.71, 4.95, .071, .805)
	shop.box(worn, -1.28, 1.241, -1.71, 4.97, .017, .818)
	shop.tube(steel, Vector3(-3.76, 1.223, -1.308), Vector3(1.199, 1.223, -1.308), .019)
	shop.box(worn, -1.28, 1.186, -1.306, 4.96, .035, .007)
	shop.box(ivory, -1.28, 1.069, -1.37, 4.903, .023, .013)
	for i in 37:
		shop.box(enamel if i % 2 else ivory, -3.665 + .132 * i, 1.002, -1.37, .057, .057, .013, Basis(Vector3.BACK, PI / 4.))
	shop.box(ivory, -1.28, .935, -1.37, 4.903, .023, .013)
	shop.box(steel, -1.28, .396, -1.365, 4.91, .075, .023)
	shop.tube(steel, Vector3(-3.62, .41, -1.175), Vector3(1.13, .41, -1.175), .022)
	for i in 6:
		var x := -3.28 + .766 * i
		shop.tube(steel, Vector3(x, .41, -1.175), Vector3(x, .41, -1.375), .017)
		turned.lathe(steel, x, .16, -.831, [Vector2(.122, 0), Vector2(.122, .029),
			Vector2(.049, .052), Vector2(.044, .657), Vector2(.138, .691), Vector2(.138, .719)], 20)
		turned.lathe(iron, x, .16, -.831, [Vector2(.046, .54), Vector2(.046, .568)], 20)
		turned.lathe(steel, x, .16, -.831, [Vector2(.14, .708), Vector2(.144, .714), Vector2(.14, .721)], 32)
		turned.lathe(vinyl if i in [1, 4] else red, x, .16, -.831, [Vector2(.139, .719),
			Vector2(.147, .732), Vector2(.15, .766), Vector2(.146, .779),
			Vector2(.138, .79), Vector2(.107, .798), Vector2(0, .793)], 32)
		turned.lathe(vinyl, x, .16, -.831, [Vector2(.148, .77), Vector2(.152, .774),
			Vector2(.149, .778), Vector2(.146, .779)], 32)
	_setting(-1.19, 1.25, -1.621)
	_setting(.557, 1.25, -1.754)
	_service()
	# Estufa de salgados com lâmpada âmbar embutida.
	shop.box(steel, -2.79, 1.303, -1.68, 1.254, .106, .54)
	for i in 18:
		shop.box(iron, -3.337 + i * .043, 1.3, -1.407, .025, .043, .009)
	shop.tube(iron, Vector3(-2.29, 1.303, -1.417), Vector3(-2.29, 1.303, -1.384), .031)
	shop.box(shop.mat("ff771b", 2.), -2.375, 1.306, -1.402, .032, .018, .016)
	for x in [-3.387, -2.193]:
		for z in [-1.93, -1.43]:
			shop.box(steel, x, 1.58, z, .033, .507, .031)
		shop.box(glass, x, 1.58, -1.68, .01, .507, .507)
	shop.box(glass, -2.79, 1.58, -1.43, 1.19, .507, .009)
	shop.box(red, -2.79, 1.843, -1.68, 1.254, .056, .54)
	shop.box(shop.mat("ffb355", 2.), -2.79, 1.802, -1.645, 1.133, .026, .027)
	for y in [1.365, 1.59]:
		shop.box(worn, -2.79, y, -1.68, 1.17, .019, .46)
		for x in [-3.08, -2.5]:
			shop.box(steel, x, y + .012, -1.453, .566, .041, .015)
			for d in [-.277, .277]:
				shop.box(steel, x + d, y + .012, -1.68, .012, .041, .46)
		for i in 8:
			for row in 2:
				if row == 1 and i in [1, 5, 6]:
					continue
				var h := .102 + sin(i + y * 23.) * .013 if y > 1.4 else .066
				turned.lathe(shop.mat("d47727" if i % 3 else "bb5f1d", .28), -3.27 + .138 * i, y + .01, -1.79 + .206 * row + cos(i) * .026,
					[Vector2(.035, 0), Vector2(.054, .022), Vector2(.052, .044),
					Vector2(.018, h), Vector2(0, h + .014)], 14)


func _service() -> void:
	# Bandeja de condimentos e uma comanda ainda presa à borda.
	shop.box(wood, -.53, 1.264, -1.79, .365, .028, .225)
	for offset in [-.106, .106]:
		shop.box(wood, -.53, 1.284, -1.79 + offset, .365, .035, .013)
	for i in 3:
		var x := -.635 + i * .104
		var z := -1.795 + .035 * sin(i * 5.)
		var tint: Material = [red, gold, ivory][i]
		turned.lathe(tint, x, 1.278, z, [Vector2(.031, 0), Vector2(.038, .026),
			Vector2(.036, .141), Vector2(.032, .155), Vector2(.02, .16)], 16)
		turned.lathe(white, x, 1.278, z, [Vector2(.026, .16), Vector2(.026, .178), Vector2(.011, .179),
			Vector2(.004, .213), Vector2(0, .213)], 16)
	shop.box(white, .073, 1.253, -1.541, .113, .005, .187, Basis(Vector3.UP, .16))
	shop.tube(enamel, Vector3(.079, 1.26, -1.496), Vector3(.161, 1.26, -1.60), .005)
	for i in 5:
		var y := 1.25 + i * .013
		turned.lathe(white, -.037, y, -1.89, [Vector2(.07, 0), Vector2(.106, .019),
			Vector2(.105, .025), Vector2(.069, .01), Vector2(0, .01)], 28)
	# Guarnição metálica da cuba, escorredor com copos e bica giratória.
	shop.box(worn, .876, 1.201, -3.532, 1.69, .018, .608)
	shop.box(iron, .703, 1.211, -3.493, .54, .006, .389)
	for j in 10:
		shop.box(steel, 1.079 + .054 * j, 1.214, -3.473, .016, .01, .413)
	for j in 6:
		turned.lathe(glass, 1.148 + .086 * j, 1.219, -3.413 + .159 * (j % 2),
			[Vector2(.036, 0), Vector2(.029, .097), Vector2(0, .097)], 14)
	shop.tube(steel, Vector3(.64, 1.21, -3.751), Vector3(.64, 1.455, -3.751), .018)
	shop.tube(steel, Vector3(.64, 1.276, -3.751), Vector3(.569, 1.276, -3.751), .013)
	shop.tube(steel, Vector3(.569, 1.233, -3.751), Vector3(.569, 1.319, -3.751), .009)
	for j in 12:
		var a := j * PI / 12.
		var b := (j + 1) * PI / 12.
		shop.tube(steel, Vector3(.64, 1.455 + .119 * sin(a), -3.632 - .119 * cos(a)),
			Vector3(.64, 1.455 + .119 * sin(b), -3.632 - .119 * cos(b)), .014)
	shop.tube(steel, Vector3(.64, 1.46, -3.513), Vector3(.64, 1.413, -3.513), .019)


func _kitchen() -> void:
	shop.box(shop.wall("dccca4", 1), -.985, 1.96, -3.998, 5.55, 3.6, .186)
	shop.box(enamel, -.985, 2.681, -3.891, 5.55, .105, .032)
	shop.box(steel, -.985, .659, -3.56, 5.51, .998, .677)
	shop.box(iron, -.985, 1.173, -3.56, 5.53, .04, .712)
	# Coifa e chapa de lanches ao lado da prateleira de bebidas.
	shop.box(worn, -2.91, 2.394, -3.481, 1.534, .317, .802)
	shop.box(steel, -2.91, 3.15, -3.578, .53, 1.22, .566)
	shop.box(iron, -2.91, 2.254, -3.064, 1.535, .062, .035)
	shop.box(shop.mat("ffc676", 2.6), -2.91, 2.22, -3.183, 1.36, .047, .048)
	shop.box(steel, -2.91, 1.322, -3.55, 1.426, .254, .704)
	shop.box(iron, -2.91, 1.449, -3.55, 1.415, .042, .694)
	shop.box(worn, -2.91, 1.557, -3.852, 1.415, .179, .036)
	shop.tube(steel, Vector3(-3.551, 2.019, -3.764), Vector3(-2.255, 2.019, -3.764), .015)
	for x in [-3.551, -2.255]:
		shop.tube(steel, Vector3(x, 2.019, -3.764), Vector3(x, 2.019, -3.911), .015)
	for x in [-3.083, -2.907, -2.543, -2.358]:
		shop.tube(wood, Vector3(x, 2.024, -3.743), Vector3(x, 1.875, -3.743), .017)
		shop.box(steel, x, 1.839, -3.743, .028, .093, .012)
		shop.box(worn, x, 1.751, -3.743, .103, .137, .012, Basis(Vector3.RIGHT, -.16))
		for j in 4:
			shop.box(iron, x - .03 + .02 * j, 1.751, -3.731, .006, .08, .003, Basis(Vector3.RIGHT, -.16))
	for i in 5:
		var x := -3.48 + .28 * i
		shop.tube(iron, Vector3(x, 1.32, -3.213), Vector3(x, 1.32, -3.167), .037)
		shop.box(ivory, x, 1.341, -3.165, .004, .023, .006)
		for j in 5:
			shop.box(iron, x + .078 + j * .021, 1.32, -3.196, .01, .065, .004)
	for x in [-1.862, -.953, -.149]:
		shop.box(iron, x, 1.853, -3.877, .038, 1.412, .036)
		for y in [1.21, 1.638, 2.066]:
			shop.tube(iron, Vector3(x, y - .205, -3.877), Vector3(x, y - .022, -3.547), .014)
	for y in [1.21, 1.638, 2.066]:
		shop.box(wood, -1.016, y, -3.714, 1.94, .051, .373)
		shop.box(gold, -1.016, y, -3.52, 1.94, .012, .016)
		for i in 17:
			if (i + roundi(y * 11)) % 7 == 0:
				continue
			var k := roundi(y * 11.) + i * i
			_bottle(-1.88 + .108 * i + .01 * sin(k), y + .026, -3.637 + .047 * cos(k),
				(k + i / 2) % 6)
	shop.box(wood, .884, 1.944, -3.866, 1.509, 1.183, .082)
	shop.box(enamel, .884, 1.944, -3.816, 1.432, 1.113, .02)
	shop.label("NA CHAPA", Vector3(.884, 2.326, -3.79), .117, "ffd877", .24)
	var lines := ["Pão na manteiga     5", "Misto quente         12", "Pão com ovo           9", "Calabresa              16"]
	for i in 4:
		shop.label(lines[i], Vector3(.884, 2.09 - i * .183, -3.79), .076, "fff6d6", .22)


func _cooler() -> void:
	shop.box(enamel, 3.264, 1.246, -3.872, .942, 2.172, .714)
	shop.box(iron, 3.264, 1.246, -3.501, .882, 2.106, .03)
	shop.box(enamel, 3.264, 1.247, -3.412, .94, 1.591, .088)
	shop.box(shop.mat("93c6c4", .44), 3.264, 1.247, -3.361, .807, 1.591, .012)
	shop.box(shop.mat("186f73", .85), 3.264, 2.187, -3.318, .926, .224, .292)
	shop.label("GELADAS", Vector3(3.264, 2.185, -3.162), .107, "f0fffa", 1.)
	for side in [-1., 1.]:
		shop.box(enamel, 3.264 + .434 * side, 1.241, -3.318, .063, 1.696, .302)
		shop.box(lamp, 3.264 + .395 * side, 1.241, -3.261, .014, 1.58, .022)
	for j in 5:
		var y := .456 + .32 * j
		shop.box(white, 3.264, y, -3.318, .835, .022, .253)
		for i in 8:
			if j == 2 and i in [0, 1, 5]:
				continue
			_bottle(2.935 + .094 * i, y + .012, -3.298, (j + i / 5) % 4)
	shop.box(glass, 3.264, 1.24, -3.179, .84, 1.665, .012)
	shop.box(steel, 2.892, 1.267, -3.137, .032, .61, .077)
	shop.box(iron, 3.264, .302, -3.318, .919, .27, .292)
	for i in 7:
		shop.box(steel, 3.264, .2 + i * .032, -3.165, .816, .013, .022)


func _table(x: float, z: float) -> void:
	# Mesas de madeira dobráveis. As duas tesouras passam uma por dentro da outra.
	for side in [-1., 1.]:
		for d in [-1., 1.]:
			var leg: float = x + side * (.242 + .022 * d)
			shop.tube(iron, Vector3(leg, .16, z + d * .29), Vector3(leg, .864, z - d * .267), .017)
		shop.box(wood, x, .804, z + side * .26, .62, .11, .037)
		shop.tube(steel, Vector3(x + side * .261, .525, z), Vector3(x + side * .294, .525, z), .023)
	for j in 7:
		shop.box(wood, x + (j - 3) * .096, .878, z, .093, .036, .675)
	_setting(x - .07, .896, z - .021)
	_chair(Vector3(x - .591, 0, z + .085), PI * .575)
	_chair(Vector3(x + .54, 0, z - .09), -PI * .46)


func _chair(at: Vector3, angle: float) -> void:
	var pose := Transform3D(Basis(Vector3.UP, angle), at)
	for side in [-1., 1.]:
		var x: float = side * .171
		shop.tube(iron, pose * Vector3(x, .16, .199), pose * Vector3(x, .585, -.138), .014)
		shop.tube(iron, pose * Vector3(x, .585, -.138), pose * Vector3(x, 1.011, -.206), .014)
		shop.tube(iron, pose * Vector3(side * .14, .16, -.221), pose * Vector3(side * .14, .585, .178), .014)
		shop.tube(iron, pose * Vector3(x, .582, -.165), pose * Vector3(x, .582, .181), .015)
	for j in 4:
		var p := pose * Vector3(0, .605, -.131 + j * .094)
		shop.box(wood, p.x, p.y, p.z, .397, .021, .088, pose.basis)
	for j in 2:
		var p := pose * Vector3(0, .889 + j * .083, -.171 - .014 * j)
		shop.box(wood, p.x, p.y, p.z, .397, .073, .021, pose.basis * Basis(Vector3.RIGHT, -.158))


func _light() -> void:
	for p in [Vector3(-1.25, 3.041, -1.5), Vector3(2.2, 3.027, -1.65), Vector3(-.6, 3., -3.7)]:
		for side in [-1., 1.]:
			var x: float = p.x + side * .573
			shop.tube(iron, Vector3(x, 3.76, p.z), Vector3(x, p.y, p.z), .009)
			shop.box(white, x, p.y - .05, p.z, .036, .075, .173)
			shop.tube(lamp, p + Vector3(-.562, -.064, side * .049), p + Vector3(.562, -.064, side * .049), .016)
		shop.box(white, p.x, p.y, p.z, 1.265, .066, .213)
	for x in [-1.546, 1.546]:
		shop.box(iron, x, 2.87, .78, 1.255, .07, .122)
		shop.tube(shop.mat("fff0c3", 3.1), Vector3(x - .59, 2.819, .78), Vector3(x + .59, 2.819, .78), .026)
	shop.lamp(Vector3(0, 2.79, .78), "ffd49e", 1.47, 5.6)
	shop.lamp(Vector3(-1.25, 2.81, -1.5), "fff4db", 2.04, 5.53, true)
	shop.lamp(Vector3(2.2, 2.78, -1.65), "e1fbff", 1.21, 5.06)
	shop.lamp(Vector3(-.6, 2.648, -3.153), "ffdbab", .54, 3.67)
