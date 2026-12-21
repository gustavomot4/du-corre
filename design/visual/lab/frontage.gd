extends RefCounted

# Coordenadas locais de quem olha para o prédio. +Z aponta para a rua.
var width := 8.
var corner := 0
var frame := Transform3D.IDENTITY
var lab
var masonry: StandardMaterial3D
var paints := {}
var finishes := {}
var windows := {}
var rods := {}
var lamps := {}
var extent := 0.
var rod_count := 0
var unit_count := 0
var shop_ids := [0,0,0,0]


func begin(side: int, x: float, z: float, span: float, end: int):
	frame = Transform3D(Basis(Vector3.UP,-side*PI*.5),Vector3(x*side,0,z))
	width = span
	corner = end
	extent = 0.


func mat(hex_string: String, emission := 0.) -> StandardMaterial3D:
	var key := hex_string+"_"+str(emission)
	if not paints.has(key):
		paints[key] = lab.material(Color(hex_string), emission)
	return paints[key]


func wall(hex_string: String, finish := 0) -> ShaderMaterial:
	var key := hex_string+str(finish)
	if not finishes.has(key):
		var m := ShaderMaterial.new()
		m.shader = preload("res://rendered_wall.gdshader")
		m.set_shader_parameter("pigment",Color(hex_string))
		m.set_shader_parameter("finish",finish)
		m.set_shader_parameter("diffuse_map",masonry.albedo_texture)
		m.set_shader_parameter("normal_map",masonry.normal_texture)
		finishes[key] = m
	return finishes[key]


func pane(seed_value: int) -> ShaderMaterial:
	unit_count += 1
	var id := posmod(seed_value,12)
	if not windows.has(id):
		var m := ShaderMaterial.new()
		m.shader = preload("res://rooms.gdshader")
		m.set_shader_parameter("id",float(id))
		windows[id] = m
	return windows[id]


func box(m: Material,x: float,y: float,z: float,w: float,h: float,d: float,basis := Basis.IDENTITY):
	var p := frame * Vector3(x,y,z)
	extent = maxf(extent,y+.5*h)
	lab.box(m,p.x,p.y,p.z,w,h,d,frame.basis*basis)


func tube(m: Material,a: Vector3,b: Vector3,r: float):
	if not rods.has(m):
		rods[m] = []
	var diff := b-a
	var basis := Basis(Quaternion(Vector3.UP,diff.normalized()))
	rods[m].append(frame * Transform3D(basis.scaled_local(Vector3(r,diff.length(),r)),(a+b)*.5))
	rod_count += 1


func finish_tubes():
	var shape := CylinderMesh.new()
	shape.radial_segments = 12
	shape.rings = 0
	shape.height = 1.
	shape.top_radius = 1.
	shape.bottom_radius = 1.
	for m in rods:
		var mm := MultiMesh.new()
		mm.mesh = shape
		mm.transform_format = MultiMesh.TRANSFORM_3D
		mm.instance_count = rods[m].size()
		for i in mm.instance_count:
			mm.set_instance_transform(i,rods[m][i])
		var group := MultiMeshInstance3D.new()
		group.multimesh = mm
		group.material_override = m
		lab.add_child(group)
	rods.clear()


func mesh(shape: Mesh, m: Material, at: Vector3, basis := Basis.IDENTITY) -> MeshInstance3D:
	var part := MeshInstance3D.new()
	part.mesh = shape
	part.material_override = m
	part.transform = frame * Transform3D(basis,at)
	lab.add_child(part)
	return part


func label(text: String,at: Vector3,height: float,hex_string: String,glow := 0.,yaw := 0.) -> Label3D:
	var plaque := Label3D.new()
	plaque.text = text
	plaque.font_size = 128
	plaque.pixel_size = height/95.
	plaque.modulate = Color(hex_string)
	plaque.shaded = glow <= 0.
	plaque.outline_size = 0
	plaque.alpha_cut = Label3D.ALPHA_CUT_OPAQUE_PREPASS
	plaque.transform = frame * Transform3D(Basis(Vector3.UP,yaw),at)
	plaque.visibility_range_end = 78. if height < .12 else 150.
	lab.add_child(plaque)
	return plaque


func lamp(at: Vector3,hex_string: String,power: float,radius: float,shadows := false) -> OmniLight3D:
	var light: OmniLight3D = lab.light(frame*at,Color(hex_string),power,radius)
	light.reparent(lab.retail)
	light.shadow_enabled = shadows and not lab.switches.has("no-shadows")
	light.shadow_bias = .042
	light.shadow_normal_bias = .23
	light.light_specular = .53
	lamps[light] = power
	return light
