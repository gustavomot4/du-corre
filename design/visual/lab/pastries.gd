extends RefCounted

const CENTER := -13.905
const PITCH := .79
const PRICES := [
	["FRANCÊS   18,90/kg", "CROISSANT   8,50", "PÃO DE QUEIJO   4,50", "FRANCÊS   18,90/kg"],
	["CROISSANT   8,50", "QUINDIM   6,50", "CHOCOLATE   58,00", "MORANGO   64,00"]
]

var rng := RandomNumberGenerator.new()
var batches := {}
var shapes := {}
var steel: StandardMaterial3D
var trim: StandardMaterial3D
var dark: StandardMaterial3D
var lamp: StandardMaterial3D


func build(shop) -> void:
	rng.seed = 40319
	steel = shop.material(Color("bbc1bf"))
	steel.metallic = .53
	steel.roughness = .29
	trim = shop.material(Color("c3985c"))
	trim.metallic = .45
	dark = shop.material(Color("202322"))
	lamp = shop.material(Color("ffe0a8"))
	shop.glow(lamp, 1.32)
	_cabinet(shop)
	shapes = {
		"roll": _bread(false), "crescent": _bread(true),
		"cheese": _round([[.032,0,"a25527"],[.049,.021,"e9aa50"],[.043,.055,"ffd686"],
			[.025,.069,"e59640"],[.0001,.076,"edb453"]], 12, .066),
		"custard": _round([[.036,0,"8c4818"],[.044,.009,"f3be4b"],[.038,.039,"f89d08"],
			[.035,.043,"ffd036"],[.0001,.044,"ffa80d"]], 16),
		"berry": _round([[.009,0,"78131d"],[.017,.01,"c82029"],[.015,.025,"ed3441"],
			[.003,.041,"ae0517"],[.0001,.042,"a70912"]], 10, .04),
		"cream": _round([[.018,0,"ce995b"],[.024,.013,"fff0d3"],[.017,.027,"fff5df"],
			[.001,.04,"fff9ef"]], 16, .18),
		"chocolate": _cake(true), "strawberry": _cake(false)
	}
	for level in 2:
		var y := .77 + .392 * level
		var x := 10.335 + .066 * level
		shop.box(steel, x+.058,y-.022,CENTER,.77-.06*level,.032,3.18)
		shop.box(dark, x-.318,y-.032,CENTER,.038,.052,3.18)
		shop.box(trim, x-.339,y-.013,CENTER,.006,.009,3.18)
		if level == 1:
			shop.box(lamp,x-.28,y-.047,CENTER,.022,.016,3.1)
		for bay in 4:
			var z := CENTER + (bay-1.5)*PITCH
			_tray(shop,x,y,z,PRICES[level][bay])
			var at := Vector3(x,y+.005,z)
			if level == 1 and bay >= 2:
				_decorate(shop,at,bay == 2)
			elif level == 1 and bay == 1:
				_rows("custard",at,4,6,.123,.116)
			elif level == 0 and bay == 2:
				_rows("cheese",at,5,6,.108,.113)
				_rows("cheese",at+Vector3.UP*.057,4,5,.108,.113)
			elif (level == 0 and bay == 1) or level == 1:
				_rows("crescent",at,4,4,.132,.18)
			else:
				_rows("roll",at,5,4,.105,.173)
				_rows("roll",at+Vector3(.0,.062,.0),4,3,.105,.174)
	_assemble(shop)


func _cabinet(shop) -> void:
	var walnut: Material = shop.material(Color("733e28"))
	var teak: Material = shop.material(Color("925536"))
	shop.box(dark,10.425,.216,CENTER,.78,.112,3.06)
	shop.box(dark,10.398,.504,CENTER,.866,.464,3.218)
	shop.box(lamp,10.003,.265,CENTER,.026,.013,3.13)
	for n in 66:
		var z := CENTER + (n-32.5)*.048
		shop.box(teak if rng.randf() < .38 else walnut,9.959,.49,z,.029,.388,.039)
	for y in [.286,.699,.728]:
		shop.box(trim,10.385,y,CENTER,.898,.013,3.226)
	# A parte superior recua para expor o fundo da prateleira à altura dos olhos.
	for side in [-1,1]:
		var z: float = CENTER+side*1.594
		shop.box(dark,10.809,1.151,z,.054,.848,.046)
		shop.box(steel,10.007,1.151,z,.027,.856,.026,Basis(Vector3.BACK,-.15))
		shop.glass(Vector3(10.431,1.147,z),.74,.81,0.)
		shop.box(trim,10.40,.756,z,.88,.045,.028)
	shop.box(dark,10.452,1.591,CENTER,.794,.062,3.232)
	shop.box(steel,10.45,1.618,CENTER,.805,.021,3.234)
	shop.box(trim,10.052,1.575,CENTER,.012,.012,3.23)
	for x in [10.12,10.694]:
		shop.box(lamp,x,1.551,CENTER,.032,.019,3.128)


func _tray(shop, x: float, y: float, z: float, title: String) -> void:
	shop.box(steel,x,y,z,.56,.01,.745)
	for side in [-1,1]:
		shop.box(steel,x+.28*side,y+.012,z,.008,.024,.751)
		shop.box(steel,x,y+.012,z+.371*side,.56,.024,.009)
	shop.box(trim,x-.347,y-.013,z,.012,.084,.428)
	shop.box(dark,x-.354,y-.013,z,.006,.072,.412)
	shop.label(title,Vector3(x-.36,y-.013,z),.026,Color("fff0cd"))


func _rows(kind: String, at: Vector3, depth: int, count: int, dx: float, dz: float) -> void:
	for i in depth:
		for j in count:
			if rng.randf() < .09 and (i == 0 or at.y > .8):
				continue
			var pos := at + Vector3((i-(depth-1)*.5)*dx,0,(j-(count-1)*.5)*dz)
			pos.x += rng.randf_range(-.004,.004)
			pos.z += rng.randf_range(-.008,.008)
			_place(kind,pos,rng.randf_range(-.25,.25),rng.randf_range(.82,1.04))


func _decorate(shop, at: Vector3, chocolate: bool) -> void:
	for side in [-1,1]:
		var p := at+Vector3(.047*side,0,.178*side)
		shop.box(trim,p.x,p.y+.004,p.z,.324,.008,.324)
		p.y += .008
		_place("chocolate" if chocolate else "strawberry",p)
		for n in 14:
			var a := n*TAU/14.
			var edge := Vector3(sin(a),0,cos(a))
			_place("cream",p+edge*.12+Vector3.UP*.146,a)
			if not chocolate or n%2 == 0:
				_place("berry",p+edge*.084+Vector3.UP*.147,a,1.06)


func _place(kind: String, p: Vector3, yaw := 0., size := 1.) -> void:
	if not batches.has(kind):
		batches[kind] = []
	var basis := Basis(Vector3.UP,yaw).scaled(Vector3.ONE*size)
	batches[kind].append(Transform3D(basis,p))


func _assemble(shop) -> void:
	for kind in batches:
		var batch := MultiMesh.new()
		batch.mesh = shapes[kind]
		batch.transform_format = MultiMesh.TRANSFORM_3D
		batch.use_colors = true
		batch.instance_count = batches[kind].size()
		for i in batch.instance_count:
			batch.set_instance_transform(i,batches[kind][i])
			var k := rng.randf_range(.71,1.)
			batch.set_instance_color(i, Color(k,k,k))
		var node := MultiMeshInstance3D.new()
		node.multimesh = batch
		shop.add_child(node)
	batches.clear()


func _bread(crescent: bool) -> ArrayMesh:
	var points := PackedVector3Array()
	var colors := PackedColorArray()
	var sides := 12 if crescent else 18
	var steps := 32 if crescent else 12
	for j in steps+1:
		var t := 2.*j/steps-1.
		var r := pow(maxf(.001,1.-t*t),.43)
		var fold := fposmod(t*4.+.5,1.)
		if crescent:
			r *= (.81+.19*fold)*(1.-.43*absf(t))
		for i in sides:
			var a := i*TAU/sides
			var x := sin(a)*r*.047
			var y := cos(a)*r*.041
			var color := Color("c3621d").lerp(Color("f5a640"),rng.randf())
			if crescent:
				x += .062*(t*t-.38)
				color = Color("883612").lerp(color,smoothstep(.0,.47,fold))
			elif cos(a) > .6 and absf(t) < .94:
				# O corte abre uma aba assimétrica e deixa o miolo à mostra.
				if i == 0 or i == sides-1:
					y -= .007*r
					color = Color("ffe2a0")
				elif i == 1:
					y += .011*r
					x -= .006*r
					color = Color("9c4319")
			points.append(Vector3(x,maxf(0.,y+r*.036),t*.082))
			colors.append(color.darkened(.38*maxf(0.,-cos(a))))
	return _surface(points,colors,sides,.72)


func _cake(chocolate: bool) -> ArrayMesh:
	var sponge := "582412" if chocolate else "db9444"
	var icing := "391913" if chocolate else "fff1cf"
	var glaze := "522017" if chocolate else "b5191b"
	var profile := [[.0001,0,sponge]]
	for n in 3:
		var y := n*.045
		profile.append_array([[.149,y,sponge],[.149,y+.029,sponge],
			[.15,y+.03,icing],[.15,y+.044,icing]])
	profile.append_array([[.153,.137,glaze],[.146,.148,glaze],[.0001,.148,glaze]])
	return _round(profile,40)


func _round(profile: Array, sides: int, fluting := 0.) -> ArrayMesh:
	var points := PackedVector3Array()
	var colors := PackedColorArray()
	for ring in profile:
		for i in sides:
			var a := TAU*i/sides
			var r: float = ring[0]*(1.+fluting*(1. if i%2 else -1.))
			points.append(Vector3(-sin(a)*r,ring[1],cos(a)*r))
			colors.append(Color(ring[2]).darkened(rng.randf_range(0.,.085)))
	return _surface(points,colors,sides,.36)


# A mesma faixa de quadriláteros fecha as voltas do bolo e as seções do pão.
func _surface(points: PackedVector3Array, colors: PackedColorArray, sides: int, rough: float) -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for i in points.size():
		st.set_color(colors[i])
		st.add_vertex(points[i])
	for i in points.size()-sides:
		var next := i+1 if (i+1)%sides else i+1-sides
		for index in [i,next,i+sides,next,next+sides,i+sides]:
			st.add_index(index)
	st.generate_normals()
	var m := ShaderMaterial.new()
	m.shader = preload("res://crust.gdshader")
	m.set_shader_parameter("rough",rough)
	st.set_material(m)
	return st.commit()
