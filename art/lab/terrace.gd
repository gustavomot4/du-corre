extends RefCounted

# Cada acabamento vira uma superfície da mesma malha estática.
var surfaces := {}
var frame := Transform3D.IDENTITY
var iron: StandardMaterial3D
var oak: StandardMaterial3D
var stone: StandardMaterial3D
var steel: StandardMaterial3D
var china: StandardMaterial3D
var coffee: StandardMaterial3D
var glass: StandardMaterial3D
var paper: StandardMaterial3D

func build(shop) -> void:
	iron = shop.material(Color("383d39"))
	iron.metallic = 0.5
	iron.roughness = 0.38
	oak = shop.material(Color("bd8146"))
	oak.roughness = 0.42
	stone = shop.material(Color("c7b69b"))
	stone.roughness = 0.29
	steel = shop.material(Color("b7b7a8"))
	steel.metallic = 0.74
	steel.roughness = 0.28
	china = shop.material(Color("f5e6c7"))
	china.roughness = 0.19
	coffee = shop.material(Color("402319"))
	coffee.roughness = 0.15
	glass = shop.material(Color("bcd9d3"))
	glass.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	glass.albedo_color.a = 0.39
	glass.roughness = 0.12
	paper = shop.material(Color("f4eee1"))

	table(Vector3(8.53, 0.14, -13.83), true)
	chair(Vector3(8.44, 0.14, -14.45), PI - 0.34)
	chair(Vector3(8.59, 0.14, -13.19), -0.18)
	table(Vector3(8.49, 0.14, -9.14), false)
	chair(Vector3(8.37, 0.14, -9.72), PI + 0.21)
	chair(Vector3(8.59, 0.14, -8.56), 0.36)

	var mesh := ArrayMesh.new()
	for finish in surfaces:
		var surface: SurfaceTool = surfaces[finish]
		surface.commit(mesh)
	var furniture := MeshInstance3D.new()
	furniture.name = "TerraceFurniture"
	furniture.mesh = mesh
	shop.add_child(furniture)
	surfaces.clear()

func append(shape: PrimitiveMesh, finish: Material, pose: Transform3D) -> void:
	if not surfaces.has(finish):
		var surface := SurfaceTool.new()
		surface.begin(Mesh.PRIMITIVE_TRIANGLES)
		surface.set_material(finish)
		surfaces[finish] = surface
	var surface: SurfaceTool = surfaces[finish]
	surface.append_from(shape, 0, frame * pose)

func block(finish: Material, center: Vector3, size: Vector3, basis := Basis.IDENTITY) -> void:
	var shape := BoxMesh.new()
	shape.size = size
	append(shape, finish, Transform3D(basis, center))

func spindle(finish: Material, foot: Vector3, head: Vector3, lower: float, upper: float, sides := 20) -> void:
	var axis := head - foot
	var shape := CylinderMesh.new()
	shape.bottom_radius = lower
	shape.top_radius = upper
	shape.height = axis.length()
	shape.radial_segments = sides
	shape.rings = 0
	var rotation := Basis(Quaternion(Vector3.UP, axis.normalized()))
	append(shape, finish, Transform3D(rotation, (foot + head) * 0.5))

func disc(finish: Material, x: float, z: float, low: float, high: float, lower: float, upper: float, sides := 32) -> void:
	spindle(finish, Vector3(x, low, z), Vector3(x, high, z), lower, upper, sides)

func table(origin: Vector3, with_espresso: bool) -> void:
	frame = Transform3D(Basis.IDENTITY, origin)
	# Pé fundido com quatro sapatas para apoiar sobre o mosaico.
	for index in 4:
		var spoke := Vector3.RIGHT.rotated(Vector3.UP, TAU * index / 4.0 + 0.38)
		var heel := spoke * 0.25
		disc(iron, heel.x, heel.z, 0.0, 0.025, 0.032, 0.028)
		spindle(iron, heel + Vector3.UP * 0.031, spoke * 0.10 + Vector3.UP * 0.079, 0.024, 0.03, 10)
		spindle(iron, spoke * 0.10 + Vector3.UP * 0.079, Vector3.UP * 0.165, 0.03, 0.042, 10)
	disc(iron, 0, 0, 0.115, 0.19, 0.068, 0.058)
	disc(iron, 0, 0, 0.19, 0.245, 0.058, 0.034)
	disc(iron, 0, 0, 0.245, 0.64, 0.034, 0.032)
	disc(iron, 0, 0, 0.64, 0.696, 0.032, 0.115)
	disc(iron, 0, 0, 0.696, 0.719, 0.115, 0.305)
	disc(steel, 0, 0, 0.718, 0.739, 0.338, 0.342, 56)
	disc(stone, 0, 0, 0.739, 0.749, 0.342, 0.334, 56)

	if with_espresso:
		disc(china, -0.107, 0.107, 0.749, 0.758, 0.048, 0.069)
		disc(china, -0.107, 0.107, 0.758, 0.81, 0.023, 0.036)
		disc(coffee, -0.107, 0.107, 0.810, 0.8108, 0.0305, 0.0305)
		# Alça anular orientada para o lugar servido.
		var handle := TorusMesh.new()
		handle.inner_radius = 0.010
		handle.outer_radius = 0.017
		handle.rings = 14
		handle.ring_segments = 8
		append(handle, china, Transform3D(Basis(Vector3.FORWARD, PI * 0.5), Vector3(-0.107, 0.79, 0.144)))
		block(steel, Vector3(0.073, 0.793, -0.148), Vector3(0.109, 0.086, 0.045))
		block(paper, Vector3(0.073, 0.846, -0.147), Vector3(0.10, 0.027, 0.026), Basis(Vector3.RIGHT, -0.12))
	else:
		# Vidro facetado com anel liso na borda e fundo grosso.
		disc(glass, -0.074, -0.127, 0.749, 0.829, 0.024, 0.032, 12)
		disc(glass, -0.074, -0.127, 0.829, 0.844, 0.032, 0.033)
		disc(coffee, -0.074, -0.127, 0.755, 0.816, 0.023, 0.029, 12)
		disc(china, 0.114, 0.069, 0.749, 0.82, 0.032, 0.042)
		disc(steel, 0.114, 0.069, 0.82, 0.83, 0.043, 0.026)
		disc(steel, 0.114, 0.069, 0.83, 0.843, 0.006, 0.007)
		block(paper, Vector3(-0.07, 0.75, 0.174), Vector3(0.087, 0.002, 0.062), Basis(Vector3.UP, 0.36))
		for crumb in [Vector2(-0.114, 0.103), Vector2(-0.096, 0.13), Vector2(-0.107, 0.135)]:
			disc(oak, crumb.x, crumb.y, 0.749, 0.752, 0.003, 0.001, 5)

func chair(origin: Vector3, angle: float) -> void:
	frame = Transform3D(Basis(Vector3.UP, angle), origin)
	for sign_x: float in [-1.0, 1.0]:
		for sign_z: float in [-1.0, 1.0]:
			var heel := Vector3(sign_x * 0.19, 0.0, sign_z * 0.18)
			var knee := Vector3(sign_x * 0.158, 0.424, sign_z * 0.147)
			spindle(iron, heel, knee, 0.010, 0.013, 10)
		spindle(iron, Vector3(sign_x * 0.159, 0.421, -0.177), Vector3(sign_x * 0.159, 0.421, 0.178), 0.014, 0.014, 10)
		spindle(iron, Vector3(sign_x * 0.158, 0.420, 0.147), Vector3(sign_x * 0.164, 0.803, 0.215), 0.013, 0.012, 10)
		spindle(iron, Vector3(sign_x * 0.177, 0.159, -0.168), Vector3(sign_x * 0.177, 0.159, 0.168), 0.008, 0.008, 10)
	for slat in 4:
		block(oak, Vector3(0, 0.445, (slat - 1.5) * 0.09), Vector3(0.376, 0.023, 0.081))
	for level: float in [0.671, 0.759]:
		# Três seções por lâmina dão curvatura lombar ao encosto.
		var z := 0.19 + (level - 0.67) * 0.19
		block(oak, Vector3(0, level, z + 0.017), Vector3(0.132, 0.067, 0.014))
		for side: float in [-1.0, 1.0]:
			block(oak, Vector3(side * 0.129, level, z + 0.004), Vector3(0.132, 0.067, 0.014), Basis(Vector3.UP, side * 0.19))
