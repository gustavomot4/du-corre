extends Node3D

# A frente olha para −X. O comprimento corre em Z e a soleira está em Y 0,16.
const FACADE := preload("res://bakery_surface.gdshader")
const MODES := ["open","closing","closed"]
const CREAM := Color("ffe3aa")
const FRONT := -PI/2.
var mode := "open"
var iron := material(Color("202625"))
var bronze := material(Color("be9554"))
var steel := material(Color("939b9c"))
var stone := material(Color("403e37"))
var bread_light := material(CREAM)
var logo_light := material(Color("ffde9d"))
var porcelain := tiles(0, "b6b2a4", .245, .1225)
var checkers := tiles(1, "b7ab96", .33, .33)
var bottle := tiles(2, "1b5649", .073, .073)
var wood := tiles(3, "985d36")
var cloth := tiles(4, "225044")
var enamel := tiles(5, "194539")
var probe := ReflectionProbe.new()
var window_material := ShaderMaterial.new()
var batches := {}
var illumination := {}
var bulbs := {}
var terrace: Node3D
var door: Node3D
var blinds: Array[Node3D] = []
var shadow_maps := false
var check_entrance := false


func material(color: Color, power := 0.) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = color
	if power > 0.:
		glow(m,power)
	return m


func tiles(kind: int, tint: String, w := 1., h := 1.) -> ShaderMaterial:
	var m := ShaderMaterial.new()
	m.shader = FACADE
	m.set_shader_parameter("finish",kind)
	m.set_shader_parameter("tint",Color(tint))
	m.set_shader_parameter("module_m",Vector2(w,h))
	return m


func glow(m: StandardMaterial3D, energy: float):
	m.emission_enabled = true
	m.emission = m.albedo_color
	m.emission_energy_multiplier = energy
	bulbs[m] = energy


func box(m: Material,x: float,y: float,z: float,w: float,h: float,d: float,basis := Basis.IDENTITY):
	if not batches.has(m):
		batches[m] = []
	batches[m].append(Transform3D(basis.scaled_local(Vector3(w,h,d)),Vector3(x,y,z)))


func flush(parent: Node3D):
	if check_entrance:
		_verify_path(parent)
	for m in batches:
		var cube := BoxMesh.new()
		cube.material = m
		var mm := MultiMesh.new()
		mm.mesh = cube
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.instance_count = batches[m].size()
		for i in mm.instance_count:
			mm.set_instance_transform(i,batches[m][i])
		var group := MultiMeshInstance3D.new()
		group.multimesh = mm
		parent.add_child(group)
	batches.clear()


# A faixa de passagem mede 1,36 m no centro da porta. A persiana
# central e a porta fechada são os únicos módulos que podem bloqueá-la.
func _verify_path(parent: Node3D):
	var passage := AABB(Vector3(7.7,.195,-12.08),Vector3(3.98,2.1,1.36))
	var unit := AABB(Vector3.ONE*-.5,Vector3.ONE)
	var opening := Transform3D.IDENTITY
	if parent == door and door != null:
		opening.origin.z = 1.62
	if blinds.size() > 1 and parent == blinds[1]:
		return
	for batch in batches.values():
		for transform_m: Transform3D in batch:
			var bounds := opening * transform_m * unit
			assert(not passage.intersects(bounds), "Obstrução no acesso %s" % bounds)
	for part in parent.get_children():
		if not part is MeshInstance3D:
			continue
		var placement: Transform3D = opening * part.transform
		if not passage.intersects(placement * part.get_aabb()):
			continue
		# Uma malha pode agrupar objetos dos dois lados do vão, como as folhagens.
		var points: PackedVector3Array = placement * part.mesh.get_faces()
		for i in range(0,points.size(),3):
			var triangle := AABB(points[i],Vector3.ZERO).expand(points[i+1]).expand(points[i+2])
			assert(not passage.intersects(triangle), "Malha bloqueia o acesso %s em %s" % [part.name,triangle])


func mesh_at(shape: Mesh, m: Material, at: Vector3, basis := Basis.IDENTITY) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.mesh = shape
	node.material_override = m
	node.transform = Transform3D(basis,at)
	add_child(node)
	return node


func tube(m: Material, a: Vector3, b: Vector3, r: float, top := -1.):
	var shape := CylinderMesh.new()
	shape.height = a.distance_to(b)
	shape.bottom_radius = r
	shape.top_radius = r if top < 0. else top
	shape.radial_segments = 48 if r>.15 else 16
	shape.rings = 1
	mesh_at(shape,m,(a+b)*.5,Basis(Quaternion(Vector3.UP,(b-a).normalized())))


func label(text: String, at: Vector3, height: float, color: Color, yaw := FRONT) -> Label3D:
	var node := Label3D.new()
	node.text = text
	node.font_size = 96
	node.pixel_size = height/71.
	node.modulate = color
	node.shaded = true
	node.position = at
	node.rotation.y = yaw
	node.outline_size = 0
	node.alpha_cut = Label3D.ALPHA_CUT_OPAQUE_PREPASS
	add_child(node)
	return node


func glass(at: Vector3,width: float,height: float,yaw := FRONT):
	var pane := QuadMesh.new()
	pane.size = Vector2(width,height)
	var sheet := mesh_at(pane,window_material,at,Basis(Vector3.UP,yaw))
	sheet.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF


func lamp(at: Vector3,color: Color,energy: float,radius: float,dim := .2,off := 0.,shadows := false):
	var light := OmniLight3D.new()
	light.position = at
	light.light_color = color
	light.omni_range = radius
	light.omni_attenuation = 1.4
	light.light_specular = .56
	light.shadow_enabled = shadows and shadow_maps
	light.shadow_bias = .045
	light.shadow_normal_bias = .22
	add_child(light)
	illumination[light] = Vector3(energy,energy*dim,energy*off)


func build(shadows: bool):
	check_entrance = OS.get_cmdline_user_args().has("smoke")
	shadow_maps = shadows
	window_material.shader = preload("res://bakery_glass.gdshader")
	iron.metallic = .43
	bronze.metallic = .66
	bronze.roughness = .29
	steel.metallic = .61
	steel.roughness = .32
	glow(bread_light,1.76)
	glow(logo_light,1.13)
	_shell()
	_windows()
	_sign()
	_canopy()
	_lighting()
	_wall_details()
	_planters()
	_oven()
	preload("res://backbar.gd").new().build(self)
	preload("res://pastries.gd").new().build(self)
	flush(self)
	preload("res://terrace.gd").new().build(self)
	terrace = get_node("TerraceFurniture")
	if check_entrance:
		var furniture := terrace as MeshInstance3D
		for p in furniture.mesh.get_faces():
			assert(p.z < -12.08 or p.z > -10.72, "Mesa ou cadeira em frente à porta")
			assert(p.x > 7. and p.x < 9.5, "Móvel fora da calçada")
	_sliding_door()
	_rollers()
	probe.size = Vector3(6.3,3.95,8.4)
	probe.position = Vector3(11.31,1.84,-12.)
	probe.box_projection = true
	probe.intensity = .62
	probe.enable_shadows = shadows
	add_child(probe)
	set_mode("open")


func set_mode(value: String):
	var i := MODES.find(value)
	assert(i >= 0)
	mode = value
	# A sonda é estática. O interior iluminado não pode vazar pela porta fechada.
	probe.visible = i == 0
	for light in illumination:
		light.light_energy = illumination[light][i]
		light.visible = light.light_energy > 0.
	for m in bulbs:
		m.emission_energy_multiplier = bulbs[m] * [1.,.22,0.][i]
	terrace.visible = i == 0
	door.position.z = 1.62 if i == 0 else 0.
	for j in blinds.size():
		blinds[j].visible = i == 2 or (i == 1 and j == 2)


func _shell():
	# Recuo de 4,52 m dentro de dois módulos do térreo, com piso sobre a laje.
	box(checkers,11.94,.08,-12.,4.56,.16,7.94)
	box(porcelain,14.28,1.69,-12.,.16,3.08,7.97)
	box(wood,11.9,3.24,-12.,4.98,.08,8.)
	for side in [-1,1]:
		var z: float = -12.+3.88*side
		box(porcelain,11.89,1.68,z,4.92,3.08,.2)
		box(bottle,10.22,1.7,z+.105*side,1.86,3.12,.026)
		for y in [.35,2.65]:
			box(enamel,11.84,y,z-.111*side,4.78,.093,.032)
			box(bronze,11.84,y+.06,z-.114*side,4.78,.011,.035)
		box(bottle,9.53,1.68,z,.35,3.06,.31)
		for y in [.25,.43,2.9,3.01]:
			box(stone,9.5,y,z,.46,.1,.37)
		box(bronze,9.34,1.68,z-.12*side,.015,2.42,.022)
	for i in 14:
		box(iron,11.94,3.2,-15.76+i*.58,4.62,.016,.014)
	box(stone,9.56,.146,-11.4,.48,.028,1.65)
	for i in 5:
		box(steel,9.42+i*.046,.162,-11.4,.014,.004,1.56)
	box(iron,10.34,.166,-11.4,1.03,.012,1.46)
	for i in 27:
		box(stone,9.87+i*.036,.173,-11.4,.012,.006,1.4)


func _windows():
	for zone: Vector2 in [Vector2(-15.72,-12.2),Vector2(-10.6,-8.27)]:
		var span := zone.y-zone.x
		var z := (zone.y+zone.x)*.5
		box(bottle,9.7,.295,z,.18,.285,span)
		box(stone,9.676,.455,z,.25,.043,span)
		glass(Vector3(9.68,1.505,z),span,2.06)
		for y in [.49,2.52]:
			box(iron,9.68,y,z,.105,.046,span)
			box(bronze,9.621,y,z,.012,.016,span)
		box(iron,9.68,1.5,z,.081,2.05,.035)
		for y in [2.371,2.393]:
			box(bronze,9.671,y,z,.003,.008,span)
	for z in [-15.67,-12.2,-10.60,-8.31]:
		box(iron,9.67,1.55,z,.14,2.8,.074)
		box(bronze,9.59,1.55,z,.025,2.8,.034)
	box(iron,9.67,2.534,-11.4,.14,.072,1.58)
	for i in 12:
		var z := -15.695+i*.616
		glass(Vector3(9.7,2.787,z+.303),.6,.445)
		box(iron,9.68,2.795,z,.076,.49,.021)
	box(iron,9.66,3.045,-12.,.21,.09,7.6)
	box(iron,9.292,1.92,-8.115,.072,.22,.228)
	label("128",Vector3(9.253,1.92,-8.115),.071,CREAM)
	label("CAFÉ",Vector3(9.66,2.238,-9.98),.108,CREAM)


func _sliding_door():
	door = Node3D.new()
	door.name = "Door"
	add_child(door)
	# Folha sobre trilho externo. Aberta, fica estacionada junto ao caixilho direito.
	var pane := QuadMesh.new()
	pane.size = Vector2(1.55,2.27)
	var panel := mesh_at(pane,window_material,Vector3(9.525,1.335,-11.4),Basis(Vector3.UP,FRONT))
	panel.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	panel.reparent(door)
	for z in [-12.174,-10.626]:
		box(iron,9.525,1.34,z,.046,2.345,.041)
		box(bronze,9.5,1.34,z,.012,2.33,.012)
	for y in [.21,2.46]:
		box(iron,9.525,y,-11.4,.052,.077,1.55)
	box(steel,9.442,1.26,-12.078,.029,.53,.029)
	for y in [1.025,1.495]:
		box(steel,9.483,y,-12.078,.085,.022,.024)
	flush(door)


func _rollers():
	var metal := tiles(5,"56605b")
	for section: Vector2 in [Vector2(-15.72,-12.21),Vector2(-12.21,-10.59),Vector2(-10.59,-8.27)]:
		var roller := Node3D.new()
		var width := section.y-section.x
		var z := (section.x+section.y)*.5
		blinds.append(roller)
		add_child(roller)
		box(iron,9.365,1.6,z,.04,2.88,width)
		for i in 38:
			var y := .21+i*.075
			box(metal,9.332,y,z,.038,.073,width-.02,Basis(Vector3.BACK,.12))
			box(steel,9.309,y-.03,z,.012,.009,width-.02)
		box(iron,9.291,.198,z,.075,.071,width)
		box(steel,9.29,.31,z,.1,.118,.16)
		flush(roller)


func _sign():
	box(enamel,10.24,3.59,-12.,1.94,.98,8.04)
	for y in [3.13,4.04]:
		box(iron,9.238,y,-12.,.12,.065,8.08)
		box(bronze,9.164,y,-12.,.035,.017,8.05)
	for z in [-15.955,-8.045]:
		box(bronze,9.245,3.585,z,.028,.87,.022)
	for i in 33:
		box(iron,9.265,3.59,-15.95+i*.247,.012,.82,.007)
	# Letras-caixa com retorno em metal e face opalina.
	var glyphs := TextMesh.new()
	glyphs.text = "PADARIA"
	glyphs.font_size = 128
	glyphs.pixel_size = .0063
	glyphs.depth = .078
	var bounds := glyphs.get_aabb()
	var width := 4.1/bounds.size.x
	var height := .515/bounds.size.y
	var basis := Basis(Vector3.UP,FRONT).scaled_local(Vector3(width,height,1))
	var pivot := Vector3(9.20,3.58,-12.)-basis*bounds.get_center()
	mesh_at(glyphs,bronze,pivot,basis)
	var face := glyphs.duplicate() as TextMesh
	face.depth = .011
	mesh_at(face,logo_light,pivot+Vector3(-.044,0,0),basis)
	for side in [-1,1]:
		for y in [3.56,3.6]:
			box(bronze,9.236,y,-12.+side*3.08,.03,.013,1.14)
		for s in [-1,1]:
			box(bronze,9.23,3.58,-12.+side*3.08+s*.58,.022,.066,.066,Basis(Vector3.RIGHT,PI*.25))
	# A bandeira perpendicular dá uma segunda leitura na aproximação.
	var center := Vector3(9.08,3.6,-7.82)
	for y in [3.5,3.82]:
		box(iron,9.681,y,-7.82,.71,.049,.06)
		box(iron,9.988,y,-7.953,.068,.079,.29)
	tube(iron,center-Vector3.BACK*.135,center+Vector3.BACK*.135,.447)
	for side in [-1,1]:
		var out: Vector3 = Vector3.BACK*side
		tube(bronze,center+out*.13,center+out*.15,.425)
		tube(enamel,center+out*.15,center+out*.16,.403)
		tube(logo_light,center+out*.16,center+out*.169,.368)
		tube(enamel,center+out*.169,center+out*.175,.346)
		# Espiga desenhada no metal.
		var p := center+out*.181
		box(logo_light,p.x,p.y-.04,p.z,.017,.41,.012)
		for row in 3:
			for sign_x in [-1,1]:
				var seed := SphereMesh.new()
				seed.radial_segments = 12
				seed.rings = 6
				mesh_at(seed,logo_light,p+Vector3(sign_x*.073,-.118+.104*row,0),
					Basis(Vector3.BACK,-sign_x*.86).scaled_local(Vector3(.083,.092,.032)))
		var tip := SphereMesh.new()
		mesh_at(tip,logo_light,p+Vector3.UP*.207,Basis.from_scale(Vector3(.072,.076,.03)))

func _canopy():
	# A lona cede entre os braços, com um pequeno recorte arredondado na saia.
	var fabric := SurfaceTool.new()
	fabric.begin(Mesh.PRIMITIVE_TRIANGLES)
	fabric.set_material(cloth)
	cloth.set_shader_parameter("module_m", Vector2.ONE)
	for i in 320:
		var points := PackedVector3Array()
		for j in 2:
			var z := -16.+(i+j)*.025
			var sag := pow(sin((z+16.)*PI/2.),2.)
			var scallop := sin((z+16.)*PI/.4)
			points.append(Vector3(9.71,3.098,z))
			points.append(Vector3(8.75,2.945-.065*sag,z))
			points.append(Vector3(7.70,2.708,z))
			points.append(Vector3(7.70,2.538-.055*scallop*scallop,z))
		for k in 3:
			for index in [k,k+4,k+5,k,k+5,k+1]:
				fabric.add_vertex(points[index])
	fabric.generate_normals()
	mesh_at(fabric.commit(),cloth,Vector3.ZERO)
	for i in 5:
		var z := -15.97+i*1.985
		tube(iron,Vector3(9.55,3.,z),Vector3(7.736,2.656,z),.028)
		tube(steel,Vector3(9.56,2.572,z),Vector3(8.59,2.796,z),.017)
		box(iron,9.57,2.77,z,.068,.54,.068)
		box(bronze,9.502,2.59,z,.065,.083,.079)
	tube(iron,Vector3(7.74,2.677,-16.),Vector3(7.74,2.677,-8.),.044)
	for i in 20:
		box(bronze,7.692,2.63,-15.8+i*.4,.009,.182,.005)
	# Arremate do telhado, rufos e tubo de escoamento.
	box(steel,10.15,4.098,-12.,2.26,.055,8.18)
	for z in [-15.96,-8.04]:
		tube(iron,Vector3(10.67,.14,z),Vector3(10.67,3.13,z),.051)
		for y in [.29,1.73,2.95]:
			tube(steel,Vector3(10.67,y,z),Vector3(10.67,y+.037,z),.06)


func _lighting():
	# Dois circuitos sob a marquise, com a fonte escondida na calha.
	# A luz indireta fria da rua separa a saia e os pilares do céu.
	lamp(Vector3(6.43,3.45,-12.),Color("aec9fa"),.74,6.56,1.,.74)
	lamp(Vector3(8.88,3.29,-6.91),Color("ffcc92"),.43,3.67,.5,.06)
	for z in [-14.02,-9.22]:
		box(iron,9.21,2.879,z,.115,.07,1.5)
		box(bread_light,9.21,2.836,z,.085,.022,1.45)
		for end in [-1,1]:
			box(iron,9.21,2.967,z+end*.61,.035,.15,.036)
		lamp(Vector3(8.99,2.62,z),Color("ffbf81"),1.95,5.4,.52,.070,true)
		lamp(Vector3(8.85,3.62,z),Color("ffbe76"),.165,2.45,.15)
	for z in [-14.61,-12.91,-11.21,-9.51]:
		var hang := Vector3(11.54,2.46,z)
		tube(iron,hang+Vector3.UP*.12,hang+Vector3.UP*.74,.009)
		tube(bronze,hang+Vector3.UP*.09,hang+Vector3.UP*.215,.048)
		tube(iron,hang,hang+Vector3.UP*.14,.192,.038)
		tube(bronze,hang-Vector3.UP*.018,hang,.196)
		var opal := SphereMesh.new()
		opal.radial_segments = 18
		opal.rings = 8
		mesh_at(opal,bread_light,hang-Vector3.UP*.035,Basis.from_scale(Vector3(.152,.102,.152)))
		lamp(hang-Vector3.UP*.17,Color("ffcc8c"),1.05,3.9,.17)
	for z in [-14.38,-12.,-9.62]:
		box(iron,13.11,3.136,z,.16,.082,1.53)
		box(bread_light,13.11,3.086,z,.135,.021,1.42)
		lamp(Vector3(13.07,2.84,z),Color("ffe0b7"),1.06,4.35,.52,.018,true)
	for z in [-15.,-13.95,-12.9]:
		for y in [1.095,1.48]:
			lamp(Vector3(10.185,y,z),Color("ffcd87"),.18,1.16,.12)
	lamp(Vector3(10.68,2.21,-8.97),Color("ffdbb4"),.62,3.82,.16,.09)


func _oven():
	# Dois lastros contra a parede lateral. Vidro fumê sobre as resistências.
	var coil := material(Color("ff762c"),.76)
	box(iron,11.38,.99,-15.325,.875,1.66,.865)
	for i in 2:
		var y := .92+.51*i
		box(steel,11.38,y,-14.864,.865,.489,.094)
		box(iron,11.297,y,-14.801,.632,.298,.045)
		for row in 3:
			box(coil,11.296,y-.069+row*.063,-14.777,.576,.013,.005)
		box(iron,11.714,y,-14.8,.114,.395,.039)
		for j in 2:
			tube(steel,Vector3(11.71,y-.07+.135*j,-14.78),Vector3(11.71,y-.07+.135*j,-14.74),.032)
		tube(iron,Vector3(10.99,y+.182,-14.711),Vector3(11.599,y+.182,-14.711),.021)
		for x in [11.,11.59]:
			box(iron,x,y+.182,-14.767,.026,.031,.12)
	box(steel,11.38,2.27,-15.28,1.018,.182,.98)
	tube(steel,Vector3(11.38,2.29,-15.28),Vector3(11.38,3.204,-15.28),.173)
	for j in 11:
		box(iron,11.023+j*.071,2.27,-14.785,.032,.1,.02)

func _wall_details():
	# Quadro de fornadas do dia, sobre a parede de azulejos da vitrine.
	box(wood,10.337,2.067,-15.744,1.12,.756,.053)
	box(iron,10.337,2.067,-15.714,1.067,.70,.014)
	label("SAIU DO FORNO",Vector3(10.337,2.263,-15.7),.074,CREAM,0.)
	box(bronze,10.337,2.149,-15.7,.78,.009,.006)
	label("Pão de queijo",Vector3(10.337,2.022,-15.7),.08,Color("f2e7cd"),0.)
	label("Broa de milho",Vector3(10.337,1.863,-15.7),.08,Color("f2e7cd"),0.)
	# Trilho e placas do expediente no lado fixo da porta.
	box(enamel,9.623,1.38,-10.253,.029,.26,.494)
	for y in [1.26,1.50]:
		box(bronze,9.605,y,-10.253,.012,.008,.484)
	label("TODOS OS DIAS",Vector3(9.601,1.438,-10.253),.034,CREAM)
	label("6h às 23h",Vector3(9.601,1.338,-10.253),.046,CREAM)

func _planters():
	# Espadas-de-são-jorge ao pé das colunas. A nervura dobra as duas
	# metades da folha, para que o recorte do poste varie com a câmera.
	var leaf := material(Color.WHITE)
	leaf.vertex_color_use_as_albedo = true
	leaf.vertex_color_is_srgb = true
	leaf.cull_mode = BaseMaterial3D.CULL_DISABLED
	var clay := tiles(5,"9a4933")
	var soil := material(Color("281c13"))
	var blades := SurfaceTool.new()
	blades.begin(Mesh.PRIMITIVE_TRIANGLES)
	var rng := RandomNumberGenerator.new()
	rng.seed = 4163
	for z in [-15.68,-8.12]:
		var root := Vector3(8.93,.14,z)
		tube(clay,root,root+Vector3.UP*.366,.135,.199)
		tube(clay,root+Vector3.UP*.33,root+Vector3.UP*.396,.211,.213)
		tube(soil,root+Vector3.UP*.394,root+Vector3.UP*.399,.19)
		for i in 24:
			var forward := Vector3.FORWARD.rotated(Vector3.UP,2.4*i)
			var lateral := forward.cross(Vector3.UP)
			var base := root+forward*rng.randf_range(.015,.15)+Vector3.UP*.392
			var length := rng.randf_range(.43,1.03)
			var bend := rng.randf_range(.06,.29)
			var width := rng.randf_range(.026,.056)
			var last: Array[Vector3] = []
			for step in 11:
				var t := step*.1
				var center := base+Vector3.UP*length*t+forward*bend*t*t
				var row: Array[Vector3] = []
				for part in [-1.,-.8,0.,.8,1.]:
					var w := width*(1.-pow(t,5.))
					row.append(center+lateral*part*w+forward*absf(part)*w*.34)
				if step:
					var green := Color("225037").lerp(Color("679358"),rng.randf())
					for ix in 4:
						for pt in [last[ix],last[ix+1],row[ix],row[ix],last[ix+1],row[ix+1]]:
							blades.set_color(Color("a5af4d") if ix in [0,3] else green)
							blades.add_vertex(pt)
				last = row
	blades.generate_normals()
	mesh_at(blades.commit(),leaf,Vector3.ZERO)
