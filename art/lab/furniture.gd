extends RefCounted

# Usa o mesmo referencial das fachadas. +Z local aponta para a pista.
var roof_center := Vector3(-7.96,2.88,8.55)
var roof_size := Vector2(1.56,4.64)
var light_position := Vector3(-7.68,2.46,8.55)
var f := Fittings.new()
var zinc: StandardMaterial3D
var navy: StandardMaterial3D
var ink: StandardMaterial3D
var stripe: StandardMaterial3D


# Mede antes de compactar em MultiMesh, inclusive com o renderizador sem janela.
class Fittings extends "res://frontage.gd":
	var bounds: Array[AABB] = []
	var kinds: Array[String] = []

	func start(kind: String, side: int, x: float, z: float):
		begin(side,x,z,0.,0)
		kinds.append(kind)
		bounds.append(AABB())

	func measure(volume: AABB):
		var i := bounds.size()-1
		bounds[i] = bounds[i].merge(volume) if bounds[i].has_volume() else volume

	func box(m: Material,x: float,y: float,z: float,w: float,h: float,d: float,basis := Basis.IDENTITY):
		var size := Vector3(w,h,d)
		measure(frame * Transform3D(basis,Vector3(x,y,z)) * AABB(-size*.5,size))
		super.box(m,x,y,z,w,h,d,basis)

	func tube(m: Material,a: Vector3,b: Vector3,r: float):
		super.tube(m,a,b,r)
		measure(rods[m].back() * AABB(Vector3(-1,-.5,-1),Vector3(2,1,2)))


func build(lab, iron: Material):
	f.lab = lab
	f.masonry = lab.builder.masonry
	zinc = f.mat("b2b8b5")
	zinc.metallic = .66
	zinc.roughness = .34
	navy = f.mat("214652")
	navy.roughness = .28
	ink = f.mat("15222b")
	stripe = f.mat("f28c3e",.16)
	_garages(lab,iron)
	_shelter()
	for p: Vector2 in [Vector2(-1,11.43),Vector2(1,-5.34),Vector2(-1,-50.2),Vector2(1,-51.32)]:
		_bin(int(p.x),p.y)
	for p: Vector2 in [Vector2(1,.95),Vector2(-1,-.83),Vector2(1,-49.12),Vector2(-1,-51.38)]:
		_sign(int(p.x),p.y,p.y<-40)
	_fence(-1,-.35,1.97)
	_fence(1,1.51,2.57)
	_fence(1,-7.68,-6.03)
	_fence(-1,-49.6,-48.42)
	f.finish_tubes()


func validate(lab) -> bool:
	var occupied: Array[Rect2] = []
	for p: Vector3 in lab.tree_origins():
		occupied.append(Rect2(p.x-.5,p.z-.5,1.,1.))
	for s in [-1,1]:
		for i in 10:
			occupied.append(Rect2(s*7.48-.25,lab.pole_z(s,i)-.25,.5,.5))
	# Travessias e curvas, bar, rebaixos, padaria, oficina, portões e lojas.
	occupied.append(Rect2(-12,-40,24,20))
	for span: Vector2 in [Vector2(-16.2,-4),Vector2(2.21,5.79),Vector2(-48,-40),Vector2(-55.79,-52.21)]:
		occupied.append(Rect2(-11,span.x,4.,span.y-span.x))
	for span: Vector2 in [Vector2(-4.2,.2),Vector2(4,12),Vector2(-20,-8),Vector2(-48,-40),Vector2(-55.79,-52.21)]:
		occupied.append(Rect2(7,span.x,4.,span.y-span.x))
	for i in f.bounds.size():
		var b := f.bounds[i]
		var area := Rect2(b.position.x,b.position.z,b.size.x,b.size.z)
		# Limite em 8,80 m deixa pelo menos 1,41 m até o recuo mais curto.
		var left := absf(area.position.x)
		var right := absf(area.end.x)
		if minf(left,right)<7.16 or maxf(left,right)>8.8 or absf(b.position.y-.14)>.001:
			push_error("Fora da faixa de serviço: %s %s" % [f.kinds[i],b])
			return false
		for other in occupied:
			if area.grow(.04).intersects(other):
				push_error("Interferência: %s %s com %s" % [f.kinds[i],area,other])
				return false
		occupied.append(area)
	print("Mobiliário: ",f.bounds.size()," conjuntos, faixa livre e reservas conferidas")
	return f.kinds.count("stop")==1 and f.kinds.count("bin")==4 and f.kinds.count("sign")==4 and f.kinds.count("rail")==4


# Os dois pórticos ficam no alinhamento da fachada e delimitam o vão da garagem.
func _garages(lab,iron: Material):
	for s in [-1,1]:
		var z := -2. if s>0 else -14.
		var x: float = s*10.47
		for end in [-1,1]:
			lab.box(iron,x+.24*s,1.56,z+end*1.7,.78,2.84,.2)
			for i in 4:
				lab.box(stripe,x-.16*s,.43+i*.22,z+end*1.7,.025,.08,.17,Basis(Vector3.RIGHT,.5))
		lab.box(iron,x+.24*s,2.95,z,.78,.26,3.6)
		lab.box(f.mat("ffc985",3.2),x-.16*s,2.91,z,.05,.07,1.2)
		lab.light(Vector3(x-.53*s,2.64,z),lab.WARM,1.65,5.)


func _shelter():
	f.start("stop",-1,-roof_center.x,roof_center.z)
	var glass := f.mat("7cbcc2")
	glass.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	glass.albedo_color.a = .19
	glass.roughness = .12
	glass.metallic = .34
	var enamel := f.wall("2a5059",4)
	var lamp := f.mat("ffe0b5",4.3)
	var frost := f.mat("b0d3cc",.1)
	for x in [-2.04,-.50,1.04,2.04]:
		f.box(ink,x,1.445,-.625,.099,2.55,.122)
		f.box(enamel,x,1.43,-.556,.073,2.48,.027)
		f.box(zinc,x,.16,-.625,.235,.04,.25)
		for k in [-1,1]:
			f.tube(ink,Vector3(x+k*.09,.18,-.55),Vector3(x+k*.09,.199,-.55),.017)
		f.tube(zinc,Vector3(x,2.11,-.61),Vector3(x,2.693,.42),.034)
		f.box(ink,x,2.69,0,.095,.103,1.48)
		f.box(zinc,x,2.14,-.539,.115,.122,.04)
	for x in [-1.27,.27]:
		f.box(glass,x,1.46,-.626,1.46,2.22,.014)
		for y in [.35,2.57]:
			f.box(zinc,x,y,-.625,1.46,.044,.05)
		for y in [1.24,1.32]:
			f.box(frost,x,y,-.613,1.45,.015,.009)
		for j in 24:
			f.box(frost,x-.69+.06*j,1.28,-.613,.036,.028,.009,Basis(Vector3.BACK,.33))
		f.box(ink,x,2.665,.216,1.32,.164,.161)
		f.box(lamp,x,2.58,.216,1.29,.019,.123)
	# Chapa superior dobrada, pingadeira contínua e arremates laterais.
	f.box(navy,0,2.79,-.035,roof_size.y,.102,roof_size.x-.07)
	f.box(zinc,0,roof_center.y-.02,0,roof_size.y,.04,roof_size.x)
	for i in 22:
		f.box(zinc,-2.205+.21*i,2.889,0,.016,.022,1.53)
	for s in [-1,1]:
		f.box(ink,s*2.29,2.727,0,.059,.26,1.56)
		f.box(stripe,s*2.293,2.614,0,.052,.048,1.56)
	f.box(ink,0,2.697,.69,4.60,.32,.106)
	f.box(stripe,0,2.555,.744,4.59,.038,.012)
	f.box(navy,-.79,2.715,.746,3.01,.26,.014)
	f.label("PRAÇA  DO  REGATO",Vector3(-.66,2.705,.759),.158,"fdf4de",1.)
	f.label("218   CENTRO",Vector3(1.51,2.705,.755),.142,"ffba57",1.)
	_bus_icon(-2.06,2.705,.759)
	_map()
	_bench()
	var light: OmniLight3D = f.lab.light(light_position,Color("ffd59c"),3.9,5.8)
	light.light_specular = .45


func _bus_icon(x: float,y: float,z: float):
	var white := f.mat("fff4d7",.68)
	f.box(white,x,y,z,.16,.153,.01)
	f.box(navy,x,y+.011,z+.007,.132,.067,.006)
	f.box(navy,x,y+.061,z+.007,.086,.009,.006)
	for s in [-1,1]:
		f.box(white,x+s*.051,y-.082,z,.022,.032,.01)
		f.box(navy,x+s*.049,y-.05,z+.007,.023,.019,.006)


func _map():
	var ivory := f.mat("f6efd8",.55)
	var grid := f.mat("c4c8bb",.31)
	var routes := [f.mat("dd482b",.15),f.mat("177b7b",.14),f.mat("4c519e",.2)]
	f.box(ink,1.54,1.45,-.598,.93,2.38,.126)
	f.box(zinc,1.54,1.47,-.524,.886,1.803,.025)
	f.box(ivory,1.54,1.47,-.506,.843,1.76,.019)
	f.box(navy,1.54,2.231,-.493,.843,.235,.01)
	f.label("LINHAS",Vector3(1.54,2.251,-.482),.105,"fff3cc",1.)
	# Diagrama esquemático. Os três itinerários se cruzam nesta parada.
	for j in 9:
		f.box(grid,1.232+j*.077,1.48,-.494,.006,.58,.003)
		f.box(grid,1.54,1.19+j*.073,-.494,.741,.006,.003)
	var hub := Vector2(1.54,1.48)
	var lines := [
		[Vector2(-.35,-.19),Vector2(-.19,-.19),Vector2(0,0),Vector2(.16,.16),Vector2(.35,.16)],
		[Vector2(-.26,.32),Vector2(-.26,.09),Vector2(-.17,0),Vector2(.18,0),Vector2(.32,-.14),Vector2(.32,-.32)],
		[Vector2(-.14,-.33),Vector2(-.14,-.14),Vector2(0,0),Vector2(0,.19),Vector2(.12,.31)]
	]
	for i in 3:
		var y := 1.045-.145*i
		f.box(routes[i],1.262,y,-.49,.204,.114,.014)
		f.label(["218","623","N12"][i],Vector3(1.26,y,-.478),.069,"fff4d6",1.)
		f.label(["Centro","Jd. da Mata","Vila Azul"][i],Vector3(1.64,y,-.485),.061,"172d39",1.)
		for j in lines[i].size()-1:
			var a: Vector2 = hub+lines[i][j]
			var b: Vector2 = hub+lines[i][j+1]
			var mid := (a+b)*.5
			f.box(routes[i],mid.x,mid.y,-.488+i*.004,a.distance_to(b)+.01,.021,.005,Basis(Vector3.BACK,(b-a).angle()))
			f.tube(ink,Vector3(mid.x,mid.y,-.48),Vector3(mid.x,mid.y,-.471),.021)
			f.tube(ivory,Vector3(mid.x,mid.y,-.471),Vector3(mid.x,mid.y,-.467),.012)
	f.tube(ink,Vector3(1.54,1.48,-.48),Vector3(1.54,1.48,-.461),.047)
	f.tube(stripe,Vector3(1.54,1.48,-.461),Vector3(1.54,1.48,-.455),.029)
	f.label("Você está aqui",Vector3(1.54,1.962,-.481),.062,"1b3842",1.)
	f.label("PONTO   084",Vector3(1.54,.435,-.528),.064,"fff3ce",1.)


func _bench():
	var timber := [f.wall("a15c32"),f.wall("99532a"),f.wall("b97346")]
	f.box(ink,-.56,.503,-.25,2.76,.088,.085)
	for k in 6:
		var x := -1.86+k*.52
		f.box(ink,x,.525,-.261,.106,.055,.466)
		f.tube(zinc,Vector3(x,.516,-.475),Vector3(x,1.05,-.562),.019)
		if k%2==0 or k==5:
			f.box(ink,x,.331,-.25,.079,.344,.09)
			f.box(zinc,x,.155,-.25,.152,.03,.248)
			f.tube(zinc,Vector3(x,.52,-.085),Vector3(x,.79,-.085),.017)
			f.tube(zinc,Vector3(x,.79,-.085),Vector3(x,.79,-.52),.017)
	for i in 5:
		var x := -1.6+.52*i
		f.box(ink,x,.877,-.515,.537,.309,.028,Basis(Vector3.RIGHT,-.15))
		for j in 5:
			f.box(timber[(i+j)%3],x,.58,-.428+.084*j,.475,.057,.075)
		for j in 4:
			f.box(timber[(i+j)%3],x,.732+j*.091,-.445-.014*j,.475,.08,.052,Basis(Vector3.RIGHT,-.15))
		for s in [-1,1]:
			f.tube(zinc,Vector3(x+s*.199,.916,-.46),Vector3(x+s*.199,.916,-.44),.009)


func _bin(side: int,z: float):
	f.start("bin",side,7.62,z)
	var body := f.mat("d96824")
	body.roughness = .46
	f.box(ink,0,.158,-.228,.192,.036,.175)
	f.tube(zinc,Vector3(0,.17,-.228),Vector3(0,1.18,-.228),.039)
	f.box(ink,0,.77,-.194,.13,.34,.1)
	f.tube(body,Vector3(0,.39,0),Vector3(0,.925,0),.195)
	f.tube(ink,Vector3(0,.919,0),Vector3(0,.94,0),.212)
	f.tube(body,Vector3(0,1.082,0),Vector3(0,1.138,0),.214)
	f.tube(body,Vector3(0,1.138,0),Vector3(0,1.161,0),.178)
	for s in [-1,1]:
		f.box(body,.169*s,1.008,0,.035,.168,.113)
		f.tube(ink,Vector3(.17*s,.825,0),Vector3(.207*s,.825,0),.026)
	for i in 12:
		var axis := Vector3(sin(i*PI/6.),0,cos(i*PI/6.))*.193
		f.tube(body,axis+Vector3.UP*.412,axis+Vector3.UP*.64,.009)
	f.box(navy,0,.758,.195,.239,.096,.016)
	f.label("LIXO",Vector3(0,.758,.206),.052,"fff8dc",.2)


func _sign(side: int,z: float,parking: bool):
	f.start("sign",side,7.6,z)
	f.box(ink,0,.155,0,.165,.03,.165)
	f.tube(zinc,Vector3(0,.17,0),Vector3(0,2.782,0),.032)
	# A face indica o limite ao tráfego que se aproxima no respectivo sentido.
	f.frame.basis *= Basis(Vector3.UP,PI*.5)
	for y in [2.368,2.613]:
		f.box(ink,0,y,.032,.252,.035,.048)
	f.tube(zinc,Vector3(0,2.49,.048),Vector3(0,2.49,.074),.309)
	f.tube(f.mat("c5291d",.22),Vector3(0,2.49,.074),Vector3(0,2.49,.082),.30)
	f.tube(f.mat("fff7e2",.37),Vector3(0,2.49,.082),Vector3(0,2.49,.086),.243)
	if parking:
		f.label("E",Vector3(0,2.49,.092),.304,"141923",.2)
		f.box(f.mat("c5291d",.22),0,2.49,.102,.555,.044,.01,Basis(Vector3.BACK,-.78))
	else:
		f.label("50",Vector3(0,2.522,.094),.19,"141923",.2)
		f.label("km/h",Vector3(0,2.35,.094),.054,"141923",.2)


func _fence(side: int,a: float,b: float):
	f.start("rail",side,7.355,(a+b)*.5)
	var bays := ceili((b-a)/1.2)
	var step := (b-a)/bays
	for i in bays+1:
		var x := -(b-a)*.5+i*step
		f.box(ink,x,.158,0,.166,.036,.168)
		f.tube(navy,Vector3(x,.176,0),Vector3(x,1.17,0),.041)
		f.tube(zinc,Vector3(x,1.17,0),Vector3(x,1.192,0),.046)
		f.tube(stripe,Vector3(x,.918,0),Vector3(x,.97,0),.043)
		if i==bays:
			break
		for y in [.32,1.03,1.125]:
			f.tube(navy,Vector3(x,y,0),Vector3(x+step,y,0),.027)
		var count := ceili(step/.137)
		for j in range(1,count):
			var u := x+j*step/count
			f.tube(navy,Vector3(u,.32,0),Vector3(u,1.03,0),.012)
			f.tube(zinc,Vector3(u,.959,0),Vector3(u,.982,0),.015)
