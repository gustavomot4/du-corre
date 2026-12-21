extends RefCounted


func build(lab) -> void:
	var iron: StandardMaterial3D = lab.material(Color("474847"))
	iron.metallic = 0.66
	iron.roughness = 0.44
	var edge: StandardMaterial3D = lab.material(Color("605e59"))
	edge.metallic = 0.72
	edge.roughness = 0.35
	var recess: StandardMaterial3D = lab.material(Color("1f2222"))
	var concrete: StandardMaterial3D = lab.material(Color("595955"))
	concrete.roughness = 0.81

	# O shader da pista cuida da sarjeta e da água junto às grelhas.
	for side in [-1, 1]:
		for z in [-19.5, -40.5, -73.5, -116.5, -166.5]:
			add_inlet(lab, side, z, iron, edge, recess, concrete)
	add_inlet(lab, 1, 0.5, iron, edge, recess, concrete)

	var rim := disc(0.352, 0.012, iron)
	var seam := disc(0.325, 0.005, recess)
	var lid := disc(0.310, 0.007, edge)
	for center in [Vector2(4.10, 1.55), Vector2(-1.1, -19.2), Vector2(3.1, -58.3)]:
		for pair in [[rim, 0.003], [seam, 0.010], [lid, 0.014]]:
			var piece := MeshInstance3D.new()
			piece.mesh = pair[0]
			piece.position = Vector3(center.x, pair[1], center.y)
			lab.add_child(piece)
		for row in range(-2, 3):
			for column in range(-2, 3):
				var offset := Vector2(column * 0.092, row * 0.092)
				if offset.length() < 0.24:
					var angle := 0.68 if (row + column) % 2 == 0 else -0.68
					lab.box(iron, center.x + offset.x, 0.019, center.y + offset.y,
						0.068, 0.005, 0.018, Basis(Vector3.UP, angle))
		for sign_x in [-1, 1]:
			lab.box(recess, center.x + sign_x * 0.266, 0.0185, center.y, 0.018, 0.003, 0.045)


func add_inlet(lab, side: int, z: float, iron: Material, edge: Material,
		recess: Material, concrete: Material) -> void:
	lab.box(recess, side * 6.77, 0.007, z, 0.42, 0.006, 0.91)
	for end in [-1, 1]:
		lab.box(iron, side * 6.77, 0.013, z + end * 0.44, 0.42, 0.010, 0.036)
		lab.box(iron, side * (6.77 + end * 0.20), 0.013, z, 0.02, 0.010, 0.86)
	for bar in 10:
		lab.box(edge, side * 6.77, 0.013, z - 0.38 + bar * 0.084, 0.38, 0.012, 0.032)
	# O vão frontal fica sob a verga e recuado em relação aos apoios laterais.
	lab.box(recess, side * 6.985, 0.082, z, 0.016, 0.142, 0.86)
	for end in [-1, 1]:
		lab.box(concrete, side * 6.96, 0.083, z + end * 0.45, 0.085, 0.155, 0.080)
	lab.box(concrete, side * 7.025, 0.169, z, 0.235, 0.036, 1.02)


func disc(radius: float, height: float, surface: Material) -> CylinderMesh:
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = height
	mesh.radial_segments = 48
	mesh.rings = 0
	mesh.material = surface
	return mesh
