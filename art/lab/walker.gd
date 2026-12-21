extends RefCounted

# +X local é o sentido da caminhada. +Z é o lado direito, voltado ao motorista.
const COAT := 0x387477
const CUFF := 0x1c454d
const DENIM := 0x33425c
const LINING := 0xd07842
const CANVAS := 0x903f32
const WEBBING := 0x342734
const SKIN := 0xad6341
const HAIR := 0x241b20
const RUBBER := 0x20232c
const CREAM := 0xede1c7
const STEEL := 0x81888a
const GRIP := Vector3(.305,1.295,.164)
const SIDES := 12
const RINGS := [.008,1./6.,2./6.,.5,4./6.,5./6.,.954,1.]
const SPEED := 1.12
const PERIOD := 1.12
const STANCE := .60
const ANKLE := Vector3(-.062,.111,0)
const HIP := Vector3(0,.884,0)

var root: Node3D
var tool := SurfaceTool.new()
var frame := Transform3D.IDENTITY
var contacts: Array[Vector3] = []
var bounds := AABB(Vector3.UP,Vector3.ZERO)
var torso: Node3D
var carrying: Node3D
var swinging: Node3D
var still := Node3D.new()
var moving := Node3D.new()
var legs: Array[Node3D] = []


func build(lab):
	root = Node3D.new()
	root.name = "Walker"
	root.position = Vector3(.3,0,-21)
	root.rotation.y = -.12
	lab.add_child(root)
	still.name = "Still"
	moving.name = "Step"
	root.add_child(still)
	root.add_child(moving)
	moving.hide()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_stride()
	_finish(still,"Stance",.72)
	_shadow(still,[[Vector3.ZERO,.73,.31,.31],[contacts[0]-Vector3(.14,0,0),.25,.107,.84],
			[contacts[1]-Vector3(.05,0,0),.176,.095,.74]])
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_jacket()
	_head()
	_backpack()
	torso = _finish(root,"Commuter",.72)
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_free_arm()
	swinging = _finish(torso,"LeftArm",.72)
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_right_arm()
	_umbrella()
	carrying = _finish(torso,"RightArm",.72)
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_fabric()
	_finish(carrying,"RainCover",.31,true)


# As duas tomadas usam o mesmo relógio. Só há montagem das pernas no primeiro quadro.
func walk(seconds: float):
	still.visible = seconds < 0.
	moving.visible = not still.visible
	if seconds < 0.:
		root.transform = Transform3D(Basis(Vector3.UP,-.12),Vector3(.3,0,-21))
		torso.transform = Transform3D.IDENTITY
		carrying.transform = Transform3D.IDENTITY
		swinging.transform = Transform3D.IDENTITY
		return
	if legs.is_empty():
		_make_legs()
	root.transform = Transform3D(Basis.IDENTITY,Vector3(.3+(seconds-6.)*SPEED,0,-21))
	var phase := seconds/PERIOD
	var angle := phase*TAU
	var rise := -.022*cos(2.*angle-.42)
	var hip := HIP+Vector3(0,rise,-.021*sin(angle))
	var twist := Basis(Vector3.UP,.062*cos(angle))*Basis(Vector3.BACK,-.018*sin(2.*angle))
	torso.transform = Transform3D(twist,hip).translated_local(-HIP)
	swinging.transform = _pivot(Vector3(.01,1.354,-.19),.411-.374*cos(angle-.13))
	carrying.transform = _pivot(Vector3(.05,1.354,.19),.048*cos(angle-.35)-.018*sin(2.*angle))
	for i in 2:
		var side := 2*i-1
		_step(legs[i],fposmod(phase+.5*i,1.),hip+Vector3(0,0,.088*side),.088*side)


func _pivot(p: Vector3, angle: float) -> Transform3D:
	return Transform3D(Basis(Vector3.BACK,angle),p).translated_local(-p)


func _make_legs():
	_shadow(moving,[[Vector3.ZERO,.73,.31,.31]])
	var leg := Node3D.new()
	leg.name = "LeftLeg"
	moving.add_child(leg)
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_loft(DENIM,[[0,-.459,0,.048,.046],[0,-.429,0,.075,.071],[0,-.388,0,.081,.075],
		[0,-.356,0,.075,.068],[0,-.203,0,.095,.089],[0,-.054,0,.119,.097],[0,.057,0,.107,.101]])
	_finish(leg,"Thigh",.72)
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_loft(DENIM,[[0,-.411,0,.061,.055],[0,-.369,0,.066,.059],[0,-.325,0,.071,.062],
		[0,-.3,0,.057,.055],[-.009,-.16,0,.078,.072],[0,-.066,0,.074,.067],
		[0,.003,0,.081,.073],[0,.041,0,.052,.048]])
	_finish(leg,"Shin",.72)
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	_sneaker()
	_finish(leg,"Shoe",.72)
	_shadow(leg,[[Vector3.ZERO,.24,.102,.82]])
	legs.append(leg)
	var other := leg.duplicate() as Node3D
	other.name = "RightLeg"
	moving.add_child(other)
	legs.append(other)


func _step(leg: Node3D, phase: float, hip: Vector3, z: float):
	# Durante o apoio a sola recua exatamente a velocidade da raiz. Nos extremos
	# da passada, o giro acontece em torno do calcanhar e da ponta ainda no chão.
	var swing := clampf((phase-STANCE)/(1.-STANCE),0.,1.)
	var x := .361+SPEED*PERIOD*(smoothstep(0.,1.,swing)-phase)
	var lift := .061*pow(sin(PI*swing),2.)
	var pitch := .148*(1.-smoothstep(0.,.086,phase))-.57*smoothstep(.415,.631,phase)
	pitch += .718*smoothstep(.647,.965,phase)
	var pivot := Vector3(-.139 if pitch > 0. else .139,0,0)
	var shoe := _pivot(pivot,pitch).translated(Vector3(x,lift,z))
	leg.get_node("Shoe").transform = shoe
	var shadow := leg.get_node("Footing") as MeshInstance3D
	shadow.position = Vector3(x-.12*sin(pitch),0,z)
	shadow.transparency = minf(.92,10.*lift+.32*absf(pitch))
	# Interseção dos arcos do fêmur e da tíbia no plano da passada.
	var ankle := shoe*ANKLE
	var axis := ankle-hip
	var length := axis.length()
	var along := (.416*.416-.397*.397+length*length)/(2.*length)
	var bend := sqrt(maxf(0.,.416*.416-along*along))
	var knee := hip+axis.normalized()*along+Vector3(-axis.y,axis.x,0).normalized()*bend
	leg.get_node("Thigh").transform = _bone(hip,knee)
	leg.get_node("Shin").transform = _bone(knee,ankle)


func _bone(a: Vector3,b: Vector3) -> Transform3D:
	return Transform3D(Basis(Quaternion(Vector3.DOWN,(b-a).normalized())),a)


func validate(lab) -> bool:
	if not is_instance_valid(root) or root.get_parent() != lab or contacts.size() != 2:
		return false
	var world := root.transform * bounds
	if absf(world.position.y) > .001 or world.end.y < 2. or world.end.y > 2.3:
		return false
	for foot in contacts:
		var p := root.transform * foot
		if absf(p.y) > .001 or absf(p.z+21.) > 1.65 or absf(p.x) > 6.68:
			return false
	var area := Rect2(Vector2(world.position.x,world.position.z),Vector2(world.size.x,world.size.z))
	for center: Vector2 in lab.traffic_centers:
		var half := Vector2(2.4,1.1) if center.x > 5 else Vector2(1.1,2.4)
		if area.intersects(Rect2(center-half,half*2)):
			return false
	print("Pedestre na faixa: ",world,", dois apoios no asfalto")
	return root.get_child_count() == 3


func _finish(parent: Node3D,label: String, roughness: float, reversible := false) -> MeshInstance3D:
	var mat := StandardMaterial3D.new()
	mat.vertex_color_use_as_albedo = true
	mat.roughness = roughness
	if reversible:
		mat.cull_mode = BaseMaterial3D.CULL_DISABLED
		mat.backlight_enabled = true
		mat.backlight = Color(.24,.17,.09)
	tool.set_material(mat)
	tool.generate_normals()
	tool.index()
	# A prova sem janela mede os próprios vértices, sem depender do renderizador.
	if not moving.is_ancestor_of(parent):
		for p: Vector3 in tool.commit_to_arrays()[Mesh.ARRAY_VERTEX]:
			bounds = bounds.expand(p)
	var node := MeshInstance3D.new()
	node.name = label
	node.mesh = tool.commit()
	parent.add_child(node)
	frame = Transform3D.IDENTITY
	return node


func _triangle(a: Vector3,b: Vector3,c: Vector3):
	tool.add_vertex(a)
	tool.add_vertex(b)
	tool.add_vertex(c)


# Cada seção descreve centro e dois raios em metros, da base para o alto.
func _loft(color: int, rows: Array, sides := SIDES):
	tool.set_color(Color.hex(color << 8 | 255))
	var previous := PackedVector3Array()
	var center := Vector3.ZERO
	for row: Array in rows:
		var ring := PackedVector3Array()
		center = Vector3(row[0],row[1],row[2])
		for i in sides:
			var angle := TAU*i/sides
			ring.append(frame * (center+Vector3(row[3]*cos(angle),0,row[4]*sin(angle))))
		for i in sides:
			var j := (i+1)%sides
			if previous.is_empty():
				_triangle(frame*center,ring[j],ring[i])
			else:
				_triangle(previous[i],previous[j],ring[j])
				_triangle(previous[i],ring[j],ring[i])
		previous = ring
	for i in sides:
		_triangle(frame*center,previous[i],previous[(i+1)%sides])


func _oval(color: int, p: Vector3, x: float,y: float,z: float):
	var rows := []
	for i in 7:
		var angle := (i-3)*.49
		rows.append([p.x,p.y+y*sin(angle),p.z,x*cos(angle),z*cos(angle)])
	_loft(color,rows,10)


func _line(color: int, path: Array, r: float):
	var saved := frame
	for i in range(1,path.size()):
		var axis: Vector3 = path[i]-path[i-1]
		frame = saved * Transform3D(Basis(Quaternion(Vector3.UP,axis.normalized())),path[i-1])
		_loft(color,[[0,-r*.28,0,r,r],[0,axis.length()+r*.28,0,r,r]],6)
	frame = saved


func _stride():
	_loft(DENIM,[[.27,.104,-.088,.061,.055],[.266,.145,-.088,.063,.055],
		[.24,.178,-.087,.066,.064],[.243,.198,-.087,.057,.055],[.196,.33,-.09,.076,.07],
		[.18,.42,-.092,.074,.069],[.178,.465,-.09,.083,.073],[.158,.51,-.09,.071,.069],
		[.105,.676,-.096,.094,.089],[.022,.85,-.088,.118,.099],[.012,.94,-.08,.116,.105]])
	_loft(DENIM,[[-.356,.164,.092,.066,.059],[-.33,.21,.092,.067,.066],
		[-.303,.223,.091,.055,.053],[-.303,.245,.091,.067,.059],[-.221,.37,.088,.08,.072],
		[-.14,.47,.086,.074,.067],[-.134,.49,.086,.08,.074],[-.135,.525,.085,.072,.07],
		[-.10,.67,.087,.098,.084],[-.046,.832,.088,.122,.098],[-.018,.94,.085,.103,.102]])
	_shoe(Vector3(.325,0,-.088),0.)
	_shoe(Vector3(-.39,0,.092),-.55)


func _shoe(base: Vector3, pitch: float):
	# O pé de trás gira na ponta da sola, preservando o apoio quando o calcanhar sobe.
	var toe := Vector3(.139,0,0)
	frame = Transform3D(Basis(Vector3.BACK,pitch),base+toe).translated_local(-toe)
	contacts.append(frame * toe)
	_sneaker()


func _sneaker():
	_loft(RUBBER,[[0,0,0,.139,.053],[0,.013,0,.142,.057]])
	_loft(CREAM,[[0,.011,0,.143,.057],[0,.035,0,.142,.058]])
	_loft(0x574346,[[0,.034,0,.14,.056],[-.002,.059,0,.136,.054],
		[-.044,.094,0,.087,.052],[-.065,.14,0,.062,.049]])
	for side in [-1,1]:
		_line(CREAM,[Vector3(-.089,.071,.05*side),Vector3(-.038,.055,.055*side),
			Vector3(.044,.062,.05*side)],.006)
	for i in 4:
		_line(0xcebba2,[Vector3(.066-.019*i,.08+.009*i,-.022),
			Vector3(.066-.019*i,.08+.009*i,.022)],.0035)
	frame = Transform3D.IDENTITY


func _jacket():
	_loft(CUFF,[[0,.842,0,.152,.19],[0,.89,0,.158,.197]])
	_loft(COAT,[[0,.866,0,.16,.201],[-.007,.906,0,.168,.214],
		[.007,.958,0,.154,.193],[.013,.977,0,.161,.197],[.025,1.047,0,.138,.179],
		[.041,1.19,0,.148,.192],[.05,1.329,0,.143,.229],[.062,1.391,0,.118,.207],
		[.072,1.44,0,.088,.105]])
	_line(CUFF,[Vector3(.163,.878,0),Vector3(.165,1.046,0),Vector3(.194,1.265,0),
		Vector3(.184,1.391,0)],.008)
	# Forro aparente no capuz recolhido.
	_oval(CUFF,Vector3(-.043,1.395,0),.131,.076,.165)
	_oval(LINING,Vector3(.032,1.439,0),.147,.052,.135)


func _right_arm():
	_loft(COAT,[[.029,1.053,.233,.081,.064],[.027,1.101,.239,.089,.074],
		[.029,1.134,.241,.074,.065],[.033,1.169,.237,.087,.073],
		[.048,1.308,.213,.097,.078],[.051,1.383,.189,.074,.066],[.05,1.408,.175,.042,.045]])
	_loft(CREAM,[[.04,1.239,.225,.096,.08],[.044,1.273,.22,.098,.08]])
	_line(CUFF,[Vector3(.21,1.199,.192),GRIP],.047)
	var elbow := Vector3(.032,1.111,.24)
	var axis := GRIP-elbow
	frame = Transform3D(Basis(Quaternion(Vector3.UP,axis.normalized())),elbow)
	_loft(COAT,[[0,-.035,0,.063,.066],[0,.057,0,.079,.079],[0,.081,0,.068,.064],
		[0,.129,0,.076,.071],[0,.238,0,.058,.055],[0,.256,0,.049,.052]])
	frame = Transform3D.IDENTITY
	_oval(SKIN,GRIP,.049,.06,.044)
	for i in 4:
		_oval(0xc67c55,GRIP+Vector3(.031,.031-.021*i,.006),.023,.013,.033)
	_oval(SKIN,GRIP+Vector3(.003,.029,.035),.032,.019,.016)


func _free_arm():
	_loft(COAT,[[-.222,.811,-.22,.054,.048],[-.222,.849,-.222,.065,.051],
		[-.175,.99,-.238,.069,.065],[-.138,1.082,-.234,.073,.072],
		[-.13,1.123,-.226,.084,.073],[.006,1.338,-.195,.093,.085],[.022,1.4,-.168,.056,.053]])
	_line(CUFF,[Vector3(-.22,.836,-.22),Vector3(-.237,.781,-.221)],.048)
	_oval(SKIN,Vector3(-.231,.735,-.22),.042,.079,.03)


func _head():
	_oval(SKIN,Vector3(.087,1.474,0),.07,.106,.069)
	frame = Transform3D(Basis(Vector3.UP,-.22)*Basis(Vector3.BACK,-.084),Vector3(.111,1.601,0))
	_loft(SKIN,[[.055,-.119,0,.039,.04],[.029,-.096,0,.075,.065],
		[.005,-.039,0,.098,.078],[0,-.011,0,.104,.083],
		[-.004,.017,0,.099,.079],[-.009,.041,0,.109,.079],[-.018,.096,0,.074,.062]])
	_loft(HAIR,[[-.038,-.048,0,.068,.072],[-.032,.024,0,.092,.089],
		[-.014,.054,0,.122,.091],[-.009,.091,0,.116,.086],[-.013,.124,0,.081,.068]])
	for i in 15:
		var t := TAU*i/15
		_oval(HAIR,Vector3(.085*cos(t)-.012,.095+.009*sin(4*t),.059*sin(t)),.038,.039,.036)
	_oval(HAIR,Vector3(-.016,.117,0),.092,.036,.072)
	for s in [-1,1]:
		_oval(SKIN,Vector3(-.008,-.014,.081*s),.019,.032,.012)
		_oval(HAIR,Vector3(.092,.005,.036*s),.006,.004,.014)
		_line(HAIR,[Vector3(.098,.022,.016*s),Vector3(.088,.026,.047*s),
			Vector3(.073,.021,.062*s)],.004)
	_loft(0xb66a46,[[.101,-.038,0,.016,.016],[.11,-.029,0,.015,.014],[.097,.016,0,.005,.006]],8)
	_line(0x6b3430,[Vector3(.101,-.068,-.022),Vector3(.109,-.069,0),Vector3(.101,-.068,.022)],.003)
	_loft(0x412928,[[.046,-.126,0,.041,.039],[.038,-.104,0,.061,.065],
		[.024,-.085,0,.078,.071]])
	frame = Transform3D.IDENTITY


func _backpack():
	_loft(WEBBING,[[-.206,.948,0,.086,.14],[-.202,1.021,0,.113,.177],
		[-.168,1.321,0,.107,.171],[-.143,1.389,0,.076,.124]])
	_loft(CANVAS,[[-.225,1.025,0,.107,.181],[-.219,1.169,0,.101,.186],
		[-.182,1.312,0,.107,.172],[-.152,1.39,0,.067,.129]])
	_loft(0x73302b,[[-.309,.974,0,.042,.123],[-.302,1.031,0,.071,.145],
		[-.289,1.16,0,.068,.143],[-.282,1.183,0,.046,.123]])
	for s in [-1,1]:
		_line(WEBBING,[Vector3(-.214,1.25,.132*s),Vector3(-.096,1.406,.139*s),
			Vector3(.046,1.423,.131*s),Vector3(.158,1.36,.124*s),
			Vector3(.152,1.194,.138*s),Vector3(.098,1.114,.17*s),
			Vector3(-.159,1.035,.155*s)],.021)
		_line(LINING,[Vector3(-.238,1.041,.177*s),Vector3(-.212,1.176,.186*s),
			Vector3(-.173,1.324,.17*s)],.005)
		_line(STEEL,[Vector3(-.208,1.182,.191*s),Vector3(-.221,1.142,.194*s)],.006)
	_line(CREAM,[Vector3(-.35,1.139,-.085),Vector3(-.363,1.139,0),Vector3(-.35,1.139,.085)],.009)


# As varetas e o pano compartilham o perfil. A escavação aumenta rumo à bainha.
func _sail(panel: int, u: float, t: float) -> Vector3:
	var theta := TAU*(panel+u)/10.
	var scallop := 4.*u*(1.-u)*t*t
	var radius := .598*t-.035*scallop
	return Vector3(radius*cos(theta),.797-.262*t*t-.012*scallop,radius*sin(theta))


func _tilt():
	frame = Transform3D(Basis(Quaternion(Vector3.UP,Vector3(-.19,1,-.145).normalized())),GRIP)


func _umbrella():
	_tilt()
	_line(STEEL,[Vector3.ZERO,Vector3(0,.81,0)],.008)
	_line(RUBBER,[Vector3(0,.818,0),Vector3(0,.868,0)],.012)
	_line(WEBBING,[Vector3(0,.06,0),Vector3(0,-.128,0),Vector3(-.016,-.15,0),
		Vector3(-.048,-.16,0),Vector3(-.071,-.14,0),Vector3(-.073,-.111,0)],.015)
	_oval(RUBBER,Vector3(0,.541,0),.022,.035,.022)
	for i in 10:
		var path := []
		for t in RINGS:
			path.append(_sail(i,0,t)-Vector3.UP*.005)
		_line(WEBBING,path,.004)
		_line(STEEL,[Vector3(0,.54,0),path[3]],.0033)
		_oval(RUBBER,path.back(),.009,.013,.009)
	_oval(WEBBING,Vector3(0,.8,0),.037,.018,.037)


func _fabric():
	_tilt()
	for i in 10:
		for j in 4:
			for k in RINGS.size()-1:
				var t: float = RINGS[k]
				var next: float = RINGS[k+1]
				var color := 0xd67a13 if i%2 else 0xf4aa23
				if k == RINGS.size()-2:
					color = 0x8e481c
				tool.set_color(Color.hex(color << 8 | 255))
				var a := frame*_sail(i,j*.25,t)
				var b := frame*_sail(i,(j+1)*.25,t)
				var c := frame*_sail(i,(j+1)*.25,next)
				var d := frame*_sail(i,j*.25,next)
				_triangle(a,d,c)
				_triangle(a,c,b)


func _shadow(parent: Node3D,blobs: Array) -> MeshInstance3D:
	var mat := StandardMaterial3D.new()
	mat.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.vertex_color_use_as_albedo = true
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	tool.set_material(mat)
	for blob: Array in blobs:
		var p: Vector3 = blob[0]+Vector3.UP*.003
		for i in 24:
			tool.set_color(Color(0,0,0,blob[3]))
			tool.add_vertex(p)
			tool.set_color(Color(0,0,0,0))
			for j in [i,i+1]:
				var t: float = TAU*j/24.
				tool.add_vertex(p+Vector3(blob[1]*cos(t),0,blob[2]*sin(t)))
	var shadow := MeshInstance3D.new()
	shadow.name = "Footing"
	shadow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	shadow.mesh = tool.commit()
	parent.add_child(shadow)
	return shadow
