extends RefCounted

var shop
var timber: StandardMaterial3D
var oak: StandardMaterial3D
var ink: StandardMaterial3D
var lacquer: StandardMaterial3D
var chrome: StandardMaterial3D
var steel: StandardMaterial3D
var porcelain: StandardMaterial3D
var handle_finish: StandardMaterial3D
var paper: StandardMaterial3D
var amber: StandardMaterial3D
var kraft: StandardMaterial3D
var glass: StandardMaterial3D
var surfaces := {}
var rng := RandomNumberGenerator.new()

func finish(hex: String, rough: float, metal := 0.0) -> StandardMaterial3D:
	var m: StandardMaterial3D = shop.material(Color(hex))
	m.roughness = rough
	m.metallic = metal
	return m

func build(host) -> void:
	shop = host
	rng.seed = 24081984
	timber = finish("523122", .65)
	oak = finish("8c5b34", .56)
	ink = finish("151716", .77)
	lacquer = finish("174439", .24)
	chrome = finish("e0dbce", .17, .78)
	steel = finish("9a9b97", .26, .74)
	porcelain = finish("f6edda", .22)
	paper = finish("ead6af", .84)
	amber = finish("8e4930", .46)
	kraft = finish("ad8153", .9)
	glass = finish("364939", .17, .15)
	counter()
	espresso(-11.96)
	grinder(-12.82)
	register_at(-10.06)
	for i in 3:
		pouch(12.29 + .045 * (i % 2), 1.19, -9.62 + .19 * i, kraft)
	for i in 3:
		drinking_glass(12.30, 1.19, -13.22 - .085 * i)
	shelves()
	menu_board()
	# Uma superfície por material para toda a louça e as peças torneadas.
	var mesh := ArrayMesh.new()
	for m in surfaces:
		var buffer: SurfaceTool = surfaces[m]
		buffer.commit(mesh)
	var pieces := MeshInstance3D.new()
	pieces.name = "TurnedBarware"
	pieces.mesh = mesh
	shop.add_child(pieces)
	surfaces.clear()

func counter() -> void:
	var center := -11.84
	var panel: ShaderMaterial = shop.tiles(3,"78432b")
	var edge: ShaderMaterial = shop.tiles(3,"a66d38")
	shop.box(ink, 12.37, .225, center, .67, .13, 6.02)
	shop.box(panel, 12.36, .70, center, .74, .86, 6.12)
	# Painéis almofadados e rodapé recuado de um balcão de marcenaria.
	for i in 8:
		var z := center + (i - 3.5) * .748
		shop.box(edge, 11.985, .70, z, .027, .72, .718)
		shop.box(panel, 11.966, .70, z, .015, .605, .623)
	shop.box(edge, 11.972, 1.075, center, .045, .055, 6.10)
	shop.tube(chrome,Vector3(11.818,.355,-14.73),Vector3(11.818,.355,-8.9),.023)
	for i in 6:
		var z := -14.69+i*1.15
		shop.tube(chrome,Vector3(11.818,.355,z),Vector3(12.02,.355,z),.019)
		shop.tube(ink,Vector3(11.965,.355,z),Vector3(11.985,.355,z),.049)
	shop.box(ink, 12.36, 1.153, center, .86, .074, 6.17)
	shop.box(steel, 12.70, 1.195, -12.10, .10, .014, 2.92)

# Perfil axial em metros (raio, altura). Normais por segmento conservam
# a quina do pires e o aro fino mesmo quando a peça ocupa poucos pixels.
func lathe(m: Material, x: float, y: float, z: float, profile: Array, sides := 16) -> void:
	if not surfaces.has(m):
		var surface := SurfaceTool.new()
		surface.begin(Mesh.PRIMITIVE_TRIANGLES)
		surface.set_material(m)
		surfaces[m] = surface
	var st: SurfaceTool = surfaces[m]
	for j in range(profile.size() - 1):
		var lo: Vector2 = profile[j]
		var hi: Vector2 = profile[j + 1]
		var normal := Vector2(hi.y - lo.y, lo.x - hi.x).normalized()
		for i in sides:
			var a := TAU * i / sides
			var b := TAU * (i + 1) / sides
			for v in [Vector3(a,lo.x,lo.y),Vector3(b,lo.x,lo.y),Vector3(b,hi.x,hi.y),
					Vector3(a,lo.x,lo.y),Vector3(b,hi.x,hi.y),Vector3(a,hi.x,hi.y)]:
				st.set_normal(Vector3(cos(v.x) * normal.x, normal.y, sin(v.x) * normal.x))
				st.add_vertex(Vector3(x + v.y * cos(v.x), y + v.z, z + v.y * sin(v.x)))

func cup(x: float, y: float, z: float, handle_side: float) -> void:
	lathe(porcelain, x, y, z, [Vector2(.028,0),Vector2(.042,.028),
		Vector2(.047,.077),Vector2(.042,.077),Vector2(.034,.030),Vector2(0,.016)])
	var handle := TorusMesh.new()
	handle.inner_radius = .014
	handle.outer_radius = .023
	handle.rings = 14
	handle.ring_segments = 8
	# O toro possui índices. O perfil torneado da louça usa triângulos soltos.
	# Misturá-los na mesma superfície descarta os vértices que ficaram sem índice.
	if not surfaces.has(handle_finish):
		var surface := SurfaceTool.new()
		surface.begin(Mesh.PRIMITIVE_TRIANGLES)
		surface.set_material(handle_finish)
		surfaces[handle_finish] = surface
	var st: SurfaceTool = surfaces[handle_finish]
	st.append_from(handle,0,Transform3D(Basis(Vector3.BACK,PI*.5),Vector3(x,y+.048,z+.052*handle_side)))

func espresso(z: float) -> void:
	var x := 12.31
	for dz in [-.44,.44]:
		for dx in [-.22,.21]:
			shop.box(ink,x+dx,1.22,z+dz,.075,.059,.072)
	shop.box(steel,x,1.276,z,.58,.073,1.04)
	shop.box(ink,x-.132,1.317,z,.27,.021,.89)
	for i in 24:
		shop.box(chrome,x-.132,1.331,z+(i-11.5)*.036,.246,.011,.009)
	shop.box(steel,x+.132,1.499,z,.222,.351,1.01)
	for side in [-1,1]:
		var edge: float = z + side * .491
		shop.box(lacquer,x,1.513,edge,.567,.374,.043)
		shop.box(chrome,x,1.708,edge,.565,.019,.046)
	shop.box(lacquer,x+.006,1.685,z,.557,.116,1.025)
	shop.box(chrome,x-.278,1.680,z,.025,.108,.943)
	for dz in [-.228,.154]:
		var group: float = z + dz
		lathe(chrome,x-.157,1.548,group,[Vector2(.049,0),Vector2(.063,.025),Vector2(.061,.076)])
		shop.tube(chrome,Vector3(x-.158,1.57,group),Vector3(x-.25,1.56,group+.023),.012)
		shop.tube(ink,Vector3(x-.25,1.56,group+.023),Vector3(x-.353,1.55,group+.052),.015,.019)
		shop.box(chrome,x-.159,1.535,group,.013,.035,.014)
		for i in 4:
			shop.box(ink,x-.295,1.685,group+(i-1.5)*.031,.011,.025,.022)
		cup(x-.151,1.338,group,1)
	# Manômetro, luz-piloto, cantos cromados e registro de vapor.
	var pilot := shop.material(Color("ffa548"),1.8) as StandardMaterial3D
	for end in [-1,1]:
		var edge: float = z+end*.432
		shop.tube(chrome,Vector3(x-.289,1.675,edge),Vector3(x-.31,1.675,edge),.034)
		shop.tube(ink,Vector3(x-.309,1.675,edge),Vector3(x-.329,1.675,edge),.027)
		shop.tube(chrome,Vector3(x-.26,1.321,z+end*.488),Vector3(x-.26,1.737,z+end*.488),.028)
	shop.tube(ink,Vector3(x-.284,1.681,z-.036),Vector3(x-.301,1.681,z-.036),.043)
	shop.tube(paper,Vector3(x-.30,1.681,z-.036),Vector3(x-.303,1.681,z-.036),.037)
	shop.box(ink,x-.304,1.686,z-.026,.003,.004,.026,Basis(Vector3.RIGHT,-.52))
	for j in 3:
		shop.box(pilot,x-.297,1.69,z+.036+j*.014,.008,.008,.008)
	for dz in [-.27,.27]:
		for h in [1.38,1.45,1.52,1.59]:
			shop.box(ink,x+.018,h,z+dz,.013,.009,.242)
	for i in 5:
		for level in range(2 if i == 1 or i == 4 else 1):
			cup(x+.033,1.744+level*.056,z-.299+i*.177,1)
	shop.box(chrome,x+.23,1.787,z,.012,.012,.94)
	for end in [-.46,.46]:
		shop.box(chrome,x+.23,1.762,z+end,.012,.053,.012)
	# Bico de vapor e coqueteleira de leite junto ao grupo direito.
	shop.box(chrome,x-.225,1.493,z+.376,.014,.265,.014,Basis(Vector3.RIGHT,-.23))
	lathe(steel,x-.199,1.334,z+.36,[Vector2(.044,0),Vector2(.05,.098),
		Vector2(.047,.098),Vector2(.041,.01),Vector2(0,.008)])

func grinder(z: float) -> void:
	var x := 12.36
	shop.box(ink,x,1.209,z,.255,.038,.213)
	lathe(lacquer,x+.027,1.227,z,[Vector2(.088,0),Vector2(.105,.04),Vector2(.084,.244),
		Vector2(.092,.288),Vector2(.075,.32)])
	lathe(steel,x+.027,1.54,z,[Vector2(.075,0),Vector2(.073,.045)])
	lathe(amber,x+.027,1.577,z,[Vector2(.048,0),Vector2(.108,.079),Vector2(.119,.224)])
	lathe(ink,x+.027,1.800,z,[Vector2(.121,0),Vector2(.119,.016),Vector2(0,.023)])
	shop.box(steel,x-.095,1.429,z,.124,.045,.064,Basis(Vector3.BACK,.29))
	shop.box(chrome,x-.081,1.338,z,.097,.015,.070)

func drinking_glass(x: float, y: float, z: float) -> void:
	lathe(steel,x,y,z,[Vector2(.029,0),Vector2(.038,.105),Vector2(.035,.105),
		Vector2(.025,.015),Vector2(0,.013)])

func register_at(z: float) -> void:
	shop.box(ink,12.31,1.225,z,.36,.07,.43)
	shop.box(steel,12.32,1.331,z,.104,.152,.129)
	var tilt := Basis(Vector3.BACK,-.15)
	shop.box(ink,12.33,1.486,z,.042,.237,.345,tilt)
	shop.box(lacquer,12.305,1.489,z,.007,.193,.297,tilt)
	shop.box(ink,12.04,1.21,z+.23,.125,.04,.08)
	shop.box(paper,12.047,1.234,z+.23,.061,.008,.051)

func pouch(x: float, base: float, z: float, m: Material) -> void:
	shop.box(m,x,base+.115,z,.096,.23,.146)
	shop.box(m,x,base+.244,z,.066,.033,.144)
	shop.box(timber,x,base+.264,z,.037,.014,.151)
	shop.box(paper,x-.050,base+.135,z,.006,.076,.084)
	shop.box(ink,x-.055,base+.151,z,.006,.011,.050)
	shop.box(ink,x-.055,base+.13,z,.006,.004,.058)
	shop.box(ink,x-.055,base+.118,z,.006,.004,.04)
	for side in [-1,1]:
		shop.box(m,x,base+.24,z+side*.052,.087,.061,.017,Basis(Vector3.RIGHT,.54*side))

func bottle(x: float, y: float, z: float) -> void:
	lathe(glass,x,y,z,[Vector2(.035,0),Vector2(.039,.009),Vector2(.039,.169),
		Vector2(.034,.193),Vector2(.016,.220),Vector2(.015,.278)])
	lathe(paper,x,y,z,[Vector2(.040,.061),Vector2(.040,.130)])
	lathe(amber,x,y,z,[Vector2(.017,.255),Vector2(.017,.295),Vector2(0,.296)])

func shelves() -> void:
	for bay in [-14.38,-9.51]:
		var wine: bool = bay < -13
		for level in [1.48,2.04]:
			shop.box(oak,13.98,level,bay,.37,.05,1.88)
			for dz in [-.7,.7]:
				shop.box(ink,14.102,level-.091,bay+dz,.049,.153,.035)
				shop.box(ink,13.978,level-.038,bay+dz,.27,.028,.035)
			for i in (10 if wine else 7):
				if (i==3 and level>2.) or (i==6 and level<2.):
					continue
				var z: float = bay-.71+i*(.148 if wine else .216)
				var x := 13.961 + rng.randf_range(-.025,.04)
				if wine and (level > 2 or i < 4):
					bottle(x,level+.025,z)
				else:
					pouch(x,level+.025,z,kraft if (i+int(level))%3 else amber)

func menu_board() -> void:
	var z := -11.96
	shop.box(timber,14.13,2.39,z,.09,1.21,2.59)
	shop.box(ink,14.077,2.39,z,.019,1.143,2.515)
	var cream := Color("f9ecd1")
	shop.label("CAFÉ DO BALCÃO",Vector3(14.059,2.746,z),.128,cream)
	shop.box(oak,14.063,2.598,z,.012,.012,2.16)
	var names := ["Café coado","Média com leite","Pão na chapa"]
	var prices := ["4,50","6,00","7,50"]
	for i in names.size():
		var y := 2.483-i*.182
		var item: Label3D = shop.label(names[i],Vector3(14.058,y,z-1.036),.089,cream)
		item.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT
		var price: Label3D = shop.label(prices[i],Vector3(14.058,y,z+1.036),.089,cream)
		price.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
