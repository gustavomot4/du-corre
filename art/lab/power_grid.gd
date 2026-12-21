extends RefCounted

# Um trecho entre postes consecutivos. A flecha cresce com a distância real,
# inclusive nos dois desvios de implantação da esquina e da borracharia.
const STEPS := 16
const LINES := 6
const POLES := 10
const STEEL := Color("858e8d")
const ZINC := Color("a7aca6")
const DARK := Color("363c42")
const RUBBER := Color("15191f")
const OXIDE := Color("834d33")
const PORCELAIN := Color("55372f")
const YELLOW := Color("e2ac32")


# As ferragens compartilham material. A cor de cada peça é da instância.
class Batch:
	var parts: Array[Transform3D] = []
	var colors: Array[Color] = []

	func put(center: Vector3, size: Vector3, color: Color, basis := Basis.IDENTITY):
		parts.append(Transform3D(basis.scaled_local(size),center))
		colors.append(color)

	func rod(a: Vector3, b: Vector3, radius: float, color: Color):
		var axis := b-a
		put((a+b)*.5,Vector3(radius,axis.length(),radius),color,
			Basis(Quaternion(Vector3.UP,axis.normalized())))

	func mount(lab, mesh: Mesh, material: Material, id: String) -> MultiMeshInstance3D:
		var instances := MultiMesh.new()
		instances.transform_format = MultiMesh.TRANSFORM_3D
		instances.use_colors = true
		instances.mesh = mesh
		instances.instance_count = parts.size()
		for i in parts.size():
			instances.set_instance_transform(i,parts[i])
			instances.set_instance_color(i,colors[i])
		var node := MultiMeshInstance3D.new()
		node.name = id
		node.multimesh = instances
		node.material_override = material
		# O renderizador dummy devolve identidade para todas as instâncias.
		# Guardar exatamente os dados enviados, só no teste sem renderização.
		if DisplayServer.get_name()=="headless":
			node.set_meta("transforms",parts)
		lab.add_child(node)
		return node


var networks := {}
var boxes: Batch
var hardware: Batch
var sockets: Batch
var side: int
var base: Vector3


func _cylinder(sides: int, taper := 1.) -> CylinderMesh:
	var shape := CylinderMesh.new()
	shape.radial_segments = sides
	shape.rings = 0
	shape.height = 1.
	shape.top_radius = taper
	shape.bottom_radius = 1.
	return shape


# Deslocamentos a partir do poste. X positivo sempre aponta para a calçada.
func _p(x: float, y: float, z := 0.) -> Vector3:
	return base+Vector3(side*x,y,z)


func _collar(y: float, r: float, color: Color, height := .048):
	hardware.put(_p(0,y),Vector3(r,height,r),color)


func _head(lab, n: int, led: Material):
	# Braço curvado e chapa dupla, com o difusor e a luz nas cotas da V05.
	for y in [7.63,7.89]:
		_collar(y,.118,DARK)
	boxes.put(_p(-.112,7.76),Vector3(.05,.39,.138),STEEL)
	hardware.rod(_p(-.12,7.68),_p(-1.15,7.982),.044,STEEL)
	hardware.rod(_p(-1.15,7.982),_p(-2.57,7.997),.044,STEEL)
	hardware.rod(_p(-.12,7.89),_p(-1.15,7.982),.022,DARK)
	hardware.rod(_p(-2.24,7.997),_p(-2.53,7.997),.064,DARK)
	boxes.put(_p(-2.88,7.991),Vector3(1.01,.106,.365),DARK)
	boxes.put(_p(-2.75,8.056),Vector3(.59,.055,.313),STEEL)
	for rib in 7:
		boxes.put(_p(-2.81-.066*rib,8.081),Vector3(.022,.077,.271),DARK)
	hardware.put(_p(-2.598,8.119),Vector3(.048,.091,.048),Color("384c64"))
	lab.box(led,side*4.6,7.91,base.z,.93,.07,.31)
	var lamp: OmniLight3D = lab.light(Vector3(side*4.6,7.64,base.z),
		lab.COLD if n%4!=3 else lab.WARM,9.,14.)
	lamp.shadow_enabled = n<2 and not lab.switches.has("no-shadows")
	if n < 3:
		lab.reflector(lamp.position,lab.COLD,.59)


func _insulator(at: Vector3, count: int, pigment: Color):
	hardware.rod(at-Vector3.UP*.208,at,.03,pigment)
	for i in count:
		var ring := at-Vector3.UP*(.045+i*.046)
		hardware.put(ring,Vector3(.061,.025,.061),pigment)


func _rack(n: int) -> PackedVector3Array:
	var height := 7.31+.048*sin(3.7*n+side)
	var cross := height-.231
	var paint := OXIDE if n%4==1 else STEEL
	var clay := PORCELAIN if n%3!=2 else Color("92aaa5")
	_collar(cross,.12,DARK)
	_collar(cross-.36,.124,paint)
	boxes.put(_p(.18,cross),Vector3(1.023,.09,.113),paint)
	hardware.rod(_p(.08,cross-.36),_p(.538,cross),.024,DARK)
	hardware.rod(_p(-.08,cross-.36),_p(-.242,cross),.021,DARK)
	# Armação secundária na face oposta à pista, abaixo da plataforma do trafo.
	var bottom := 5.25+.063*cos(n*2.3-side)
	boxes.put(_p(.133,bottom+.24),Vector3(.046,.684,.08),DARK)
	for y in [bottom-.03,bottom+.49]:
		_collar(y,.129,STEEL)
	var anchors := PackedVector3Array()
	for i in LINES:
		var point: Vector3
		if i<3:
			point = _p(-.234+i*.399,height)
			_insulator(point,4,clay)
		else:
			point = _p(.277,bottom+.237*(i-3))
			hardware.rod(point-Vector3.RIGHT*side*.144,point,.032,clay)
			for k in 2:
				var center := point-Vector3.RIGHT*side*(.041+k*.059)
				hardware.rod(center-Vector3.RIGHT*.011,center+Vector3.RIGHT*.011,.061,clay)
		# O centro da luva é o eixo de passagem do cabo.
		sockets.rod(point-Vector3.BACK*.061,point+Vector3.BACK*.061,.034,DARK)
		anchors.append(point)
	return anchors


func _transformer(points: PackedVector3Array, tanks: Batch):
	var paint := Color("9ba7a2") if side<0 else Color("7f8e8e")
	var center := _p(0,6.35,.52)
	_collar(6.04,.13,DARK,.09)
	_collar(6.55,.13,DARK,.09)
	for s in [-1,1]:
		boxes.put(_p(.18*s,5.954,.389),Vector3(.067,.074,.87),STEEL)
		hardware.rod(_p(.08*s,5.64),_p(.18*s,5.946,.64),.026,DARK)
		boxes.put(_p(.153*s,6.54,.16),Vector3(.048,.081,.285),DARK)
	boxes.put(_p(0,5.954),Vector3(.434,.074,.095),STEEL)
	tanks.put(center,Vector3(.297,.732,.297),paint)
	for y in [6.012,6.668,6.724]:
		hardware.put(_p(0,y,.52),Vector3(.325,.043,.325),DARK if y==6.668 else paint)
	# Aletas radiais ao redor da cuba, com vão para a placa de identificação.
	for i in 22:
		var angle := i*TAU/22.
		var normal := Vector3(sin(angle),0,cos(angle))
		if normal.z<-.76 or normal.z>.84:
			continue
		boxes.put(center+normal*.331,Vector3(.017,.51,.107),paint,Basis(Vector3.UP,angle))
	var tag := _p(0,6.35,.821)
	boxes.put(tag,Vector3(.227,.176,.018),DARK)
	boxes.put(tag+Vector3.BACK*.012,Vector3(.201,.143,.011),YELLOW)
	for j in 3:
		boxes.put(tag+Vector3(0,.027-.034*j,.021),Vector3(.142-.022*j,.015,.009),DARK)
	for i in 3:
		var stud := _p((i-1)*.176,6.945,.506)
		_insulator(stud,3,PORCELAIN)
		var bend := stud+Vector3(0,.117+.047*i,0)
		hardware.rod(stud,bend,.017,OXIDE)
		hardware.rod(bend,points[i],.012,RUBBER)
		var outlet := _p(.238,6.19,.38+i*.13)
		var elbow := outlet+Vector3(side*(.224+.064*i),0,0)
		hardware.rod(outlet,elbow,.022,DARK)
		hardware.rod(elbow,points[i+3],.014,RUBBER)


func _junction(n: int):
	var y := 3.82+.15*(n%4)
	for h in [y-.169,y+.169]:
		_collar(h,.14,STEEL)
	var lid := Color("687379") if n%2 else Color("343c41")
	boxes.put(_p(-.202,y),Vector3(.162,.478,.304),DARK)
	boxes.put(_p(-.287,y),Vector3(.043,.451,.282),lid)
	for i in 6:
		boxes.put(_p(-.311,y-.152+i*.034),Vector3(.015,.013,.208),RUBBER)
	boxes.put(_p(-.31,y+.122),Vector3(.013,.044,.108),YELLOW)
	# Reserva de cabo presa à lateral e eletroduto até a armadura.
	hardware.rod(_p(.148,y),_p(.132,5.29),.023,DARK)
	hardware.rod(_p(.148,y),_p(.087,y,.165),.016,RUBBER)
	hardware.rod(_p(.087,y,.165),_p(-.207,y,.131),.016,RUBBER)
	var center := _p(.01,y-.44,.167)
	for j in 16:
		var a := j*TAU/16.
		var b := (j+1)*TAU/16.
		hardware.rod(center+Vector3(sin(a),cos(a),0)*.26,
			center+Vector3(sin(b),cos(b),0)*.26,.029,RUBBER)
	hardware.rod(_p(-.25,y-.44,.167),_p(-.233,y-.203,.116),.015,DARK)
	hardware.rod(_p(.27,y-.44,.167),_p(.147,y+.08),.015,DARK)


func _span(wires: Batch, start: Vector3, finish: Vector3, line: int):
	var distance := absf(start.z-finish.z)
	var sag := minf(.595,distance*(.016+.002*(line%3) if line<3 else .026-.002*(line%3)))
	var previous := start
	for j in range(1,STEPS+1):
		var t := float(j)/STEPS
		var next := start.lerp(finish,t)-Vector3.UP*(4.*sag*t*(1.-t))
		wires.rod(previous,next,.011 if line>=3 else .014,Color.WHITE)
		previous = next


func build_side(lab, s: int, wall: Material, iron: Material, led: Material) -> void:
	side = s
	boxes = Batch.new()
	hardware = Batch.new()
	sockets = Batch.new()
	var shafts := Batch.new()
	var tanks := Batch.new()
	var wires := Batch.new()
	var previous := PackedVector3Array()
	for n in POLES:
		base = Vector3(side*7.48,0,lab.pole_z(side,n))
		shafts.put(_p(0,4.032),Vector3(.159,8.064,.159),Color.WHITE)
		_collar(.245,.164,DARK,.219)
		_collar(.391,.157,OXIDE if n%4==0 else STEEL)
		_collar(8.058,.111,STEEL,.068)
		_head(lab,n,lab.lamp_lens(side,n,led))
		var anchors := _rack(n)
		if n%5 == (0 if side<0 else 2):
			_transformer(anchors,tanks)
		if (n+side)%3!=1:
			_junction(n)
		if n>0:
			for i in LINES:
				_span(wires,previous[i],anchors[i],i)
		previous = anchors
	var finish := StandardMaterial3D.new()
	finish.vertex_color_use_as_albedo = true
	finish.vertex_color_is_srgb = true
	finish.metallic = .21
	finish.roughness = .52
	var suffix := "Left" if side<0 else "Right"
	boxes.mount(lab,BoxMesh.new(),finish,"GridBrackets"+suffix)
	hardware.mount(lab,_cylinder(12),finish,"GridEquipment"+suffix)
	networks[side] = {
		"shafts":shafts.mount(lab,_cylinder(16,.647),wall,"GridMasts"+suffix),
		"tanks":tanks.mount(lab,_cylinder(24),finish,"GridTanks"+suffix),
		"sockets":sockets.mount(lab,_cylinder(8),finish,"GridClamps"+suffix),
		"wires":wires.mount(lab,_cylinder(6),iron,"GridWires"+suffix)
	}
	boxes = null
	hardware = null
	sockets = null


func _part(group: MultiMeshInstance3D, i: int) -> Transform3D:
	if group.has_meta("transforms"):
		return group.transform*group.get_meta("transforms")[i]
	return group.transform*group.multimesh.get_instance_transform(i)


# Releitura das peças montadas, independente dos pontos usados pelo gerador.
func validate(lab) -> bool:
	var worst := 0.
	var spans := 0
	var clamps := 0
	var transformers := 0
	for s in [-1,1]:
		if not networks.has(s):
			return false
		var net: Dictionary = networks[s]
		for group in net.values():
			if not is_instance_valid(group) or group.get_parent()!=lab:
				return false
		var rods: MultiMesh = net.wires.multimesh
		if net.shafts.multimesh.instance_count!=POLES or net.sockets.multimesh.instance_count!=POLES*LINES:
			return false
		if rods.instance_count!=(POLES-1)*LINES*STEPS:
			return false
		clamps += net.sockets.multimesh.instance_count
		transformers += net.tanks.multimesh.instance_count
		for n in POLES:
			var mast := _part(net.shafts,n).origin
			var position := Vector3(7.48*s,mast.y,lab.pole_z(s,n))
			if mast.distance_to(position)>.001:
				return false
			for i in LINES:
				var index := n*LINES+i
				var start := _part(net.sockets,index).origin
				if absf(start.z-mast.z)>.001 or absf(start.x-mast.x)>.60:
					return false
				if n==POLES-1:
					continue
				var end := _part(net.sockets,index+LINES).origin
				var last := start
				for j in STEPS:
					var piece := _part(net.wires,index*STEPS+j)
					var extent: Vector3 = piece.basis.y*rods.mesh.height*.5
					worst = maxf(worst,last.distance_to(piece.origin-extent))
					last = piece.origin+extent
					var r: float = piece.basis.x.length()*rods.mesh.top_radius
					if not last.is_finite() or absf(last.x)-r<7.2 or absf(last.x)+r>8.15:
						return false
					if last.y-r<4.55 or last.y+r>7.55:
						return false
					if j==STEPS/2-1 and last.y>=(start.y+end.y)*.5-.1:
						return false
				worst = maxf(worst,last.distance_to(end))
				spans += 1
	print("Grid: %d tanks, %d clamps, %d spans, worst joint %.5f mm" %
		[transformers,clamps,spans,worst*1000.])
	return spans==108 and transformers==4 and worst<=.001
