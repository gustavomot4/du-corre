extends RefCounted

# Coordenadas locais em metros. +X aponta para as fachadas nos dois lados.
const LOD := 32.0
const WIND := 0.055
const SIZE := Vector2(.44,.54)
const HEIGHTS := [10.6, 9.86, 10.12, 11.47, 10.93, 9.92]
const COMPACT := [false, true, true, false, false, true]
var leaves := ShaderMaterial.new()
var coverage := 0.


class Crown:
	var wood := SurfaceTool.new()
	var points := PackedVector3Array()
	var poses: Array[Transform3D] = []
	var tint := PackedColorArray()
	var bounds := AABB()
	var clear := true


func set_wind_time(seconds: float) -> void:
	leaves.set_shader_parameter("wind_time",seconds)


func build(lab) -> void:
	var bark := ShaderMaterial.new()
	bark.shader = preload("res://canopy_bark.gdshader")
	leaves.shader = preload("res://canopy.gdshader")
	leaves.set_shader_parameter("sprig",_cutout())
	var blade := QuadMesh.new()
	blade.size = SIZE
	blade.material = leaves
	var beds: Array = lab.tree_origins()
	for i in beds.size():
		var tree := MeshInstance3D.new()
		tree.name = "StreetTree%d" % i
		tree.position = beds[i]
		tree.add_to_group("v06_canopy")
		lab.add_child(tree)
		var crown := _grow(i,COMPACT[i])
		crown.wood.set_material(bark)
		tree.mesh = crown.wood.commit()
		# Rotação preserva o sentido das faces.
		if tree.position.x < 0.:
			tree.rotation.y = PI
		for far in [false,true]:
			var batch := MultiMesh.new()
			batch.transform_format = MultiMesh.TRANSFORM_3D
			batch.use_colors = true
			batch.mesh = blade
			batch.instance_count = crown.poses.size() / (3 if far else 1)
			var positions := PackedVector3Array()
			for j in batch.instance_count:
				var index: int = j*3 if far else j
				var pose := _pose(crown,index,far)
				positions.append(pose.origin)
				batch.set_instance_transform(j,pose)
				batch.set_instance_color(j,crown.tint[index])
			batch.set_meta("positions",hash(positions))
			var node := MultiMeshInstance3D.new()
			node.name = "DistantLeaves" if far else "Leaves"
			node.multimesh = batch
			# O mesmo centro de teste impede um intervalo vazio entre níveis.
			node.custom_aabb = crown.bounds
			if far:
				node.visibility_range_begin = LOD
			else:
				node.visibility_range_end = LOD
			tree.add_child(node)


func _pose(crown: Crown, index: int, far: bool) -> Transform3D:
	var pose := crown.poses[index]
	if far:
		pose.basis = pose.basis.scaled(Vector3.ONE * 1.64)
	return pose


# Folha composta desenhada no carregamento. Cada folíolo tem a própria
# nervura e duas faces com valores de luz diferentes.
func _cutout() -> Texture2D:
	var img := Image.create(192,192,false,Image.FORMAT_RGBA8)
	img.fill(Color(0.,0.,0.,0.))
	for y in range(34,190):
		img.fill_rect(Rect2i(95,y,3,1),Color(.61,.61,.61))
	for i in 9:
		var row := floori(i*.5)
		var start := Vector2(96.,164.-row*31.+(i%2)*5.)
		var edge := Vector2(85.-absf(row-1.)*9.,-31.-row*6.)
		if i%2 == 0:
			edge.x *= -1.
		if i == 8:
			start = Vector2(96.,58.)
			edge = Vector2(4.,-55.)
		for y in range(maxi(1,start.y+edge.y-22),mini(191,start.y+22)):
			for x in range(1,191):
				var v := Vector2(x,y)-start
				var t := edge.dot(v)/edge.length_squared()
				if t < 0. or t > 1.:
					continue
				var across := edge.cross(v)/edge.length() + sin(t*PI)*2.
				var radius := pow(sin(t*PI),.74)*(18.+2.*cos(i))*(1.21-.46*t)
				if absf(across) > maxf(.95,radius):
					continue
				var shade := .54 + .24*t + .13*float(across>0.) + .035*sin(i*2.3)
				if absf(across)<1.1:
					shade = .94
				img.set_pixel(x,y,Color(shade,shade,shade))
	var opaque := 0
	for y in 192:
		for x in 192:
			opaque += int(img.get_pixel(x,y).a > .5)
	coverage = float(opaque)/(192.*192.)
	img.generate_mipmaps()
	return ImageTexture.create_from_image(img)


# Cada segmento é testado pelo invólucro inteiro, incluindo a espessura
# do ramo, a rotação dos recortes e a amplitude máxima do vento.
func _safe(box: AABB) -> bool:
	if box.end.x > 2.71:
		return false
	if box.position.x <= .34 and box.end.x >= -.96 and box.end.y >= 4.36 and box.position.y <= 7.8:
		return false
	if box.position.x <= .2 and box.end.y >= 7.8 and box.position.y <= 8.48:
		return false
	return box.position.x > -1. or box.position.y > 4.5


func _limb(c: Crown, path: Array, radii: Array, sides := 6) -> void:
	var axis := Vector3.FORWARD
	var distance := 0.
	var base := c.points.size()
	for k in path.size():
		var p: Vector3 = path[k]
		var prev: Vector3 = path[maxi(0,k-1)]
		var next: Vector3 = path[mini(k+1,path.size()-1)]
		var tangent := (next-prev).normalized()
		if absf(axis.dot(tangent)) > .97:
			axis = Vector3.RIGHT
		axis = axis.slide(tangent).normalized()
		distance += p.distance_to(prev)
		var envelope := AABB(prev,Vector3.ZERO).expand(p).grow(1.074*maxf(radii[k],radii[maxi(k-1,0)]))
		c.clear = c.clear and _safe(envelope)
		for j in sides+1:
			var u := float(j)/sides
			var n := axis.rotated(tangent,u*TAU)
			var v: Vector3 = p+n*radii[k]*(1.+.073*cos(u*TAU*4.+distance))
			c.wood.set_normal(n)
			c.wood.set_uv(Vector2(u,distance))
			c.wood.add_vertex(v)
			c.points.append(v)
			if k>0 and j>0:
				var a := base+(k-1)*(sides+1)+j-1
				var b := a+sides+1
				for index in [a,b,a+1,a+1,b,b+1]:
					c.wood.add_index(index)


func _grow(id: int, compact: bool) -> Crown:
	var c := Crown.new()
	c.wood.begin(Mesh.PRIMITIVE_TRIANGLES)
	var rng := RandomNumberGenerator.new()
	rng.seed = hash(["bed",id])
	var h: float = HEIGHTS[id]
	var bend := rng.randf_range(-.37,.37)
	var fork := Vector3(.82,3.72,bend)
	var knuckle := Vector3(1.12,6.11,bend+.2)
	var arch := Vector3(.91,8.82,bend)
	_limb(c,[Vector3(0,.08,0), Vector3(.01,.29,.01),Vector3(.02,.68,.06),
		Vector3(.11,1.78,bend*.51), Vector3(.29,2.75,bend),fork,
		Vector3(.95,4.57,bend+.18),knuckle,Vector3(.97,7.51,bend-.21),arch],
		[.365,.265,.214,.201,.19,.166,.15,.133,.117,.078],16)
	var turn := rng.randf_range(0.,TAU)
	for i in 11:
		rng.seed = hash(["limb",id,i])
		var angle := turn+i*2.4
		var spread := .74 if compact else 1.
		var origin := arch
		var tip := Vector3(-.57+1.67*cos(angle)*spread,h+rng.randf_range(-.35,.23),
			2.38*sin(angle)*spread)
		var elbow := origin.lerp(tip,.44)+Vector3(.04,-.21,.28*sin(angle))
		if i<4:
			origin = fork if i<2 else knuckle
			var side := 1. if i%2 else -1.
			tip = Vector3(1.53+rng.randf_range(-.18,.19),5.86+i*.81,(1.81+i*.13)*spread*side)
			elbow = origin.lerp(tip,.53)+Vector3(-.05,-.35,.14*side)
		elif i==10:
			tip = Vector3(.14,h+1.12,-.12)
			elbow = origin.lerp(tip,.57)+Vector3(-.23,.12,.16)
		var crook := elbow.lerp(tip,.59)+Vector3(.1,.11,-.12)
		_limb(c,[origin,elbow,crook,tip],[.074,.054,.035,.019],8)
		for b in 7:
			var p := crook if b<3 else tip
			var a := angle+b*2.4
			var reach := rng.randf_range(.44,.96)
			var end := p+Vector3(reach*cos(a),rng.randf_range(-.47,.91),reach*sin(a))
			if i<4:
				end.x = clampf(end.x,.93,2.16)
			else:
				end.y = maxf(end.y,9.04)
			var hinge := p.lerp(end,.54)+Vector3(.04,-.08,.06)
			_limb(c,[p,hinge,end],[.023,.015,.004],5)
			_cluster(c,rng,end,id)
	return c


func _cluster(c: Crown, rng: RandomNumberGenerator, center: Vector3, id: int) -> void:
	var base := Color(.135,.253,.047) if id%2==0 else Color(.089,.21,.065)
	var tone := rng.randf_range(.65,1.23)*lerpf(.76,1.06,clampf((center.y-5.)/6.,0.,1.))
	for j in 24:
		var dir := Vector3(rng.randfn(),rng.randfn()*.78,rng.randfn()).normalized()
		var p := center+dir*rng.randf_range(.07,.75)
		var size := rng.randf_range(.81,1.25)
		var basis := Basis.from_euler(Vector3(rng.randf_range(-1.27,1.27),rng.randf()*TAU,rng.randf()*TAU))
		var radius := size*SIZE.length()*.5*(1.64 if c.poses.size()%3==0 else 1.)+WIND
		var box := AABB(p,Vector3.ZERO).grow(radius)
		if not _safe(box):
			continue
		c.bounds = box if c.poses.is_empty() else c.bounds.merge(box)
		c.poses.append(Transform3D(basis.scaled(Vector3.ONE*size),p))
		var color := base*(tone*rng.randf_range(.64,1.31)*(1.+dir.y*.21))
		color.a = 1.
		c.tint.append(color)


func validate(lab) -> bool:
	var trees: Array = lab.get_tree().get_nodes_in_group("v06_canopy")
	if lab.switches.has("no-trees"):
		return trees.is_empty()
	var beds: Array = lab.tree_origins()
	if trees.size()!=6 or beds.size()!=6:
		return false
	var totals := Vector2i.ZERO
	var areas := Vector2.ZERO
	var wood_faces := 0
	for i in 6:
		var tree: MeshInstance3D = trees[i]
		var crown := _grow(i,COMPACT[i])
		var changed := _grow(i,not COMPACT[i] if i==0 else COMPACT[i])
		var same := crown.points==changed.points and crown.poses==changed.poses
		if same != (i!=0) or tree.position!=beds[i] or not crown.clear or not changed.clear:
			push_error("Poda ou folga incorreta no canteiro %d" % i)
			return false
		var arrays := tree.mesh.surface_get_arrays(0)
		if arrays[Mesh.ARRAY_VERTEX]!=crown.points:
			return false
		wood_faces += arrays[Mesh.ARRAY_INDEX].size()/3
		var near: MultiMeshInstance3D = tree.get_node("Leaves")
		var far: MultiMeshInstance3D = tree.get_node("DistantLeaves")
		if near.visibility_range_end!=LOD or far.visibility_range_begin!=LOD or near.custom_aabb!=far.custom_aabb:
			return false
		var near_count := near.multimesh.instance_count
		if near_count < 900 or near_count!=crown.poses.size() or far.multimesh.instance_count!=near_count/3:
			return false
		var bounds := [AABB(),AABB()]
		for level in 2:
			var batch: MultiMesh = [near,far][level].multimesh
			totals[level] += batch.instance_count
			var positions := PackedVector3Array()
			for j in batch.instance_count:
				# O renderizador nulo devolve identidade ao ler os MultiMesh.
				var t := _pose(crown,j if level==0 else j*3,level==1)
				positions.append(t.origin)
				var span := SIZE*Vector2(t.basis.x.length(),t.basis.y.length())
				var box := AABB(t.origin,Vector3.ZERO).grow(span.length()*.5+WIND)
				if not _safe(box):
					return false
				areas[level] += span.x*span.y
				bounds[level] = box if j==0 else bounds[level].merge(box)
			if hash(positions)!=batch.get_meta("positions"):
				return false
		if bounds[0].size.distance_to(bounds[1].size)>.95:
			return false
	print("V06 árvores: 6 canteiros, poda isolada, folga e LOD OK. Madeira ",wood_faces,
		" triângulos. Folhagem perto/longe ",totals," recortes, ",areas.round(),
		" m² brutos, ",(areas*coverage).round()," m² de folhas no nível base")
	return coverage>.23 and coverage<.76 and areas.y<areas.x
