extends RefCounted

# Testa as faces desenhadas pelo Godot, sem adicionar colisores à bancada.
var ground := TriangleMesh.new()
var samples := 0
var buildings := []
var contacts: Array[Vector3] = []


func run(lab) -> void:
	var faces := PackedVector3Array()
	for child in lab.get_children():
		if child is MeshInstance3D and (child.mesh is PlaneMesh or child.name == "Sidewalks"):
			faces.append_array(child.global_transform * child.mesh.get_faces())
	ground.create_from_faces(faces)
	assert(lab.get_node("Sidewalks/TactileStuds").multimesh.instance_count == 640)
	assert(is_equal_approx(lab.road.get_shader_parameter("crossing_offset"), 3.))
	for side in [-1, 1]:
		for end in [-1, 1]:
			var z: float = -30. + 8.*end
			# Malha de 5 cm nas duas tangentes e no arco. Evita acertar só as juntas inteiras.
			for a in 100:
				for b in 100:
					var x: float = side * (6.523 + a*.05)
					var y := _height(x, z + end*(-2.479 + b*.05))
					assert(y >= -.0001 and y <= .1401)
			_ramp(Vector2(side*7,z+end), Vector2(side,0))
			_ramp(Vector2(side*10,z-end*2.), Vector2(0,end))
			for dist in [11.07, 11.8, 13.999, 14.001, 21.89, 33.12, 46.99]:
				var grade := -maxf(dist - 14.,0.)*.015
				for offset in [5.999, 6.18, 8.92]:
					var y := _height(side*dist,-30.+offset*end)
					assert(absf(y - grade - (.14 if offset>6 else 0.)) < .0001, "Transversal em (%s, %s), y = %.6f" % [dist,offset,y])
		_ramp(Vector2(7.*side, -2. if side>0 else -14.), Vector2(side,0))
	# Verifica a faixa do jogador entre a largada e o cruzamento.
	for step in 85:
		for x in [.68, 1.75, 2.82]:
			assert(absf(_height(x, 3.18 - step*.5)) < .0001)
	for node in lab.find_children("*","MeshInstance3D",true,false):
		if node.mesh.surface_get_material(0) and node.mesh.surface_get_material(0).resource_name == "pneu":
			_tires(node)
	assert(contacts.size() == (4 if lab.switches.has("no-traffic") else 20))
	if not lab.switches.has("no-traffic"):
		_write_layout(lab)
	print("Quarteirão: ", samples, " pontos na malha, 8 rampas, 2 garagens, ", contacts.size(), " contatos (±5 mm)")


func _height(x: float, z: float) -> float:
	samples += 1
	var hit := ground.intersect_segment(Vector3(x,1.,z),Vector3(x,-1.,z))
	assert(not hit.is_empty(), "Piso aberto em (%f, %f)" % [x,z])
	return hit.position.y


func _ramp(origin: Vector2, inward: Vector2) -> void:
	for depth in [.161, .50, 1.43, 1.999, 2.22]:
		var point: Vector2 = origin + inward*depth
		var y := _height(point.x,point.y)
		assert(absf(y - lerpf(.003,.14,minf(1.,(depth-.16)/1.84))) < .0001)


func _tires(node: MeshInstance3D) -> void:
	# Os eixos e a largura do pneu já estão incorporados aos vértices do Hatch 03.
	var lowest := {}
	for p in node.mesh.get_faces():
		var key := Vector2(signf(p.x),signf(p.z))
		if not lowest.has(key) or lowest[key].y > p.y:
			lowest[key] = p
	assert(lowest.size() == 4)
	for local in lowest.values():
		var point := node.to_global(local)
		var gap := point.y - _height(point.x,point.z)
		assert(absf(gap) <= .005, "Distância à pista em %s = %.6f m" % [point,gap])
		contacts.append(point)

# O renderizador sem janela não retém os transforms no MultiMesh.
# Medir as caixas finais antes de entregar os lotes à GPU.
func read_layout(groups: Dictionary, lots := []) -> void:
	buildings = lots.duplicate()
	for batch in groups.values():
		for instances in batch.values():
			for t: Transform3D in instances:
				# A caixa local pode estar de lado ou inclinada em relação à avenida.
				var size := (t * AABB(-Vector3.ONE*.5,Vector3.ONE)).size
				var pos := t.origin
				if absf(pos.x)-size.x*.5 >= 47. or pos.z-size.z*.5 >= 18. or pos.z+size.z*.5 <= -218.:
					continue
				if lots.is_empty() and is_equal_approx(size.x,12.) and size.y >= 12.:
					assert(absf(pos.z+30.)-size.z*.5 >= 10.)
					buildings.append([pos.x, pos.z, size.x, size.z, size.y])
				if pos.y-size.y*.5 > 2. or pos.y+size.y*.5 < .25:
					continue
				# O giroflex pertence à viatura de teste.
				if size.is_equal_approx(Vector3(.3,.13,.64)) and is_equal_approx(pos.x,5.2):
					continue
				assert(absf(pos.x)-size.x*.5 >= 7., "Obstáculo na avenida %s" % pos)
				assert(absf(pos.z+30.)-size.z*.5 >= 6., "Obstáculo na transversal %s" % pos)


func _write_layout(lab) -> void:
	assert(buildings.size() == lab.lot_count())
	var tires := []
	for p in contacts:
		tires.append([p.x, p.z, p.y])
	var folder: String = lab.cache+lab.measurements_dir()
	DirAccess.make_dir_recursive_absolute(folder)
	var file := FileAccess.open(folder+"medidas.json",FileAccess.WRITE)
	assert(file)
	file.store_string(JSON.stringify({"lots_xzwdh":buildings,"tires_xzy":tires}, "  "))
