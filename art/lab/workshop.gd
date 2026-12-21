extends RefCounted


func build(f) -> void:
	var iron: Material = f.mat("484540")
	var zinc: Material = f.mat("9a9990")
	var enamel: Material = f.mat("87432d")
	var cream: Material = f.wall("d3bd91", 0)
	var blue: Material = f.wall("425e62", 0)
	var rubber: Material = _rubber()
	var tire := _tire_mesh()
	_shell(f, iron, zinc, cream, blue)
	_signs(f, iron, enamel, cream, rubber, tire)
	_service_bay(f, iron, zinc, enamel, rubber, tire)
	_fittings(f, iron, zinc, enamel, rubber, tire)
	_lighting(f, iron)


func _shell(f, iron: Material, zinc: Material, cream: Material, blue: Material) -> void:
	var slab: Material = f.wall("736f63", 3)
	f.box(slab, 0, 0.08, -6, 8, 0.16, 12)
	for x in [-3.88, 3.88]:
		f.box(cream, x, 2.40, -6, 0.24, 4.50, 12)
		f.box(blue, x, 0.88, -6, 0.25, 1.44, 12)
	f.box(cream, 0, 2.4, -11.86, 7.7, 4.5, 0.28)
	f.box(blue, 0, 0.88, -11.70, 7.65, 1.44, 0.12)
	# O vão maior recebe veículos. O portão estreito guarda o estoque de câmaras.
	for x in [-3.82, 1.18, 3.83]:
		f.box(slab, x, 2.41, -0.14, 0.33, 4.50, 0.28)
		f.box(blue, x, 0.83, 0.015, 0.34, 1.33, 0.035)
	f.box(cream, 0, 4.60, -0.14, 8, 1.35, 0.29)
	f.box(iron, 0, 5.28, -0.14, 8, 0.09, 0.36)
	f.box(zinc, 0, 4.58, -6.15, 7.95, 0.1, 11.70)
	for z in [-1.15, -4.65, -8.2, -11.45]:
		f.box(iron, 0, 4.33, z, 7.65, 0.10, 0.10)
		for x in [-3.69, 3.69]:
			f.box(iron, x, 2.33, z, 0.15, 4.34, 0.15)
			f.box(zinc, x, 4.24, z, 0.29, 0.12, 0.23)
		for k in range(8):
			var start := Vector3(-3.79 + 0.95*k, 4.33, z)
			var tip := start + Vector3(0.475, 0.22, 0)
			f.tube(iron, start, tip, 0.022)
			f.tube(iron, tip, start + Vector3(0.95, 0, 0), 0.022)
	for x in [-3.67,-1.85,0,1.85,3.67]:
		f.box(iron, x, 4.492, -6, 0.065, 0.11, 11.84)
	for shutter in [[-1.31, 4.63, 3.00], [2.5, 2.32, 0.19]]:
		var x := float(shutter[0])
		var width := float(shutter[1])
		var sill := float(shutter[2])
		f.box(zinc, x, (sill+3.95)/2, -0.18, width, 3.95-sill, 0.055)
		for rib in range(ceili((3.95-sill)/0.082)):
			f.box(iron, x, sill + 0.082*rib, -0.145, width, 0.014, 0.019)
		for sign_x in [-1, 1]:
			f.box(iron, x+sign_x*(width/2-0.035), 2.06, -0.075, 0.055, 3.79, 0.08)
	f.box(iron, 2.5, 0.79, -0.125, 0.29, 0.034, 0.06)
	# A chapa cai para a calha de borda, sustentada por mãos-francesas.
	var pitch := Basis(Vector3.RIGHT, 0.075)
	f.box(zinc, 0, 3.64, 0.75, 7.91, 0.06, 1.73, pitch)
	for i in range(63):
		f.box(iron, -3.87 + i*0.125, 3.683, 0.75, 0.020, 0.024, 1.73, pitch)
	f.box(iron, 0, 3.55, 1.60, 7.96, 0.15, 0.09)
	for x in [-3.72, -1.22, 1.27, 3.71]:
		if x < -1.3 or x > 1:
			f.box(iron, x, 3.39, 0.045, 0.125, 0.72, 0.08)
			f.tube(iron, Vector3(x, 3.03, 0), Vector3(x, 3.53, 1.5), 0.028)
		f.tube(iron, Vector3(x, 3.6, 0), Vector3(x, 3.53, 1.5), 0.033)
	f.box(iron, 0, 3.62, -0.012, 7.87, 0.15, 0.19)
	for z in [-2.4, -5.7, -9.1]:
		f.box(slab, 3.97, 2.38, z, 0.06, 4.48, 0.21)
	for z in [-7.65, -10.4]:
		f.box(iron, 4.007, 3.27, z, 0.044, 0.76, 1.54)
		for i in range(7):
			f.box(zinc, 4.043, 2.97+i*0.096, z, 0.08, 0.048, 1.45)
	for z in [-0.46, -11.57]:
		f.tube(zinc, Vector3(4.01, 0.24, z), Vector3(4.01, 4.61, z), 0.051)
		for y in [0.51, 2.36, 4.21]:
			f.box(iron, 4.045, y, z, 0.055, 0.035, 0.15)
	# A água do box cai na canaleta entre a porta e a bancada.
	f.box(iron, -1.27, 0.163, -1.72, 3.66, 0.006, 0.16)
	for bar in range(58):
		f.box(zinc, -3.04+bar*0.062, 0.169, -1.72, 0.025, 0.009, 0.145)
	var exposed: Material = f.wall("837d6c", 3)
	for z in [-1.9, -6.4, -8.7, -10.62]:
		for flake in range(9):
			var along := float(z) + 0.058*flake
			var height := 0.045 + 0.083*absf(sin(along*39.7))
			f.box(exposed, 4.007, 0.19+0.55*height, along, 0.012, height, 0.064)


func _signs(f, iron: Material, enamel: Material, cream: Material, rubber: Material, tire: Mesh) -> void:
	var oxblood: Material = f.wall("813f31", 0)
	f.box(oxblood, -3.01, 4.58, 0.018, 1.80, 1.17, 0.065)
	f.label("24", Vector3(-3.01, 4.72, 0.065), 0.51, "f3ddaa")
	f.label("HORAS", Vector3(-3.01, 4.22, 0.065), 0.19, "f3ddaa")
	f.label("BORRACHARIA", Vector3(0.83, 4.92, 0.041), 0.23, "663b2f")
	f.label("DO VIADUTO", Vector3(0.83, 4.42, 0.041), 0.50, "343c38")
	for x in [-1.49, 3.14]:
		f.box(enamel, x, 4.91, 0.055, 1.10, 0.035, 0.02)
	# Pintura lateral voltada ao fluxo transversal da esquina.
	f.box(cream, 4.008, 2.69, -3.43, 0.025, 1.71, 4.73)
	f.box(enamel, 4.026, 1.86, -3.43, 0.015, 0.075, 4.76)
	f.label("PNEUS", Vector3(4.034, 2.98, -3.43), 0.63, "743725", 0, PI/2)
	f.label("CONSERTO A FRIO", Vector3(4.034, 2.19, -3.43), 0.226, "354240", 0, PI/2)
	# A placa na coluna fecha o desenho do lote acima da marquise.
	f.tube(iron, Vector3(3.66, 3.48, 0.18), Vector3(3.66, 6.23, 0.18), 0.045)
	f.tube(iron, Vector3(3.66, 6.22, 0.18), Vector3(3.00, 6.22, 0.18), 0.034)
	for x in [3.07, 3.25]:
		f.tube(iron, Vector3(x, 6.20, 0.18), Vector3(x, 6.01, 0.18), 0.012)
	f.mesh(tire, rubber, Vector3(3.16, 5.73, 0.18), Basis(Vector3.RIGHT, PI/2))
	f.box(enamel, 3.16, 5.73, 0.26, 0.47, 0.23, 0.06)
	f.label("AR", Vector3(3.16, 5.73, 0.30), 0.16, "ffe7aa")


func _service_bay(f, iron: Material, zinc: Material, enamel: Material, rubber: Material, tire: Mesh) -> void:
	var upright := Basis(Vector3.RIGHT, PI/2)
	for stack in [[-3.10, -0.59, 4], [-2.50, -1.05, 3], [0.64, -0.74, 2], [-2.96, -5.01, 5]]:
		for level in range(int(stack[2])):
			var at := Vector3(float(stack[0])+0.025*sin(level), 0.269+0.215*level, float(stack[1]))
			f.mesh(tire, rubber, at, Basis(Vector3.UP, level*0.73))
	var display := Vector3(-3.13, 1.344, -0.59)
	f.mesh(tire, rubber, display, upright)
	_hub(f, zinc, iron, display + Vector3(0,0,0.03))
	f.mesh(tire, rubber, Vector3(2.45, 0.505, 0.16), Basis(Vector3.RIGHT, 1.41))
	_hub(f, zinc, iron, Vector3(2.45, 0.505, 0.18))
	# Bancada ao fundo, ferramentas no painel e nichos para insumos.
	f.box(iron, -0.5, 1.07, -6.08, 4.04, 0.10, 0.84)
	for x in [-2.41, 1.42]:
		for z in [-5.74,-6.42]:
			f.box(iron, x, 0.63, z, 0.076, 0.90, 0.076)
	f.box(f.wall("715a40", 0), -0.50, 1.84, -6.50, 4.08, 1.38, 0.11)
	for i in range(8):
		var x := -1.84 + i*0.109
		var y := 1.93 + 0.09*sin(i*3.71)
		var length := 0.16 + 0.08*fmod(i*0.69, 1)
		f.tube(zinc, Vector3(x,y,-6.4), Vector3(x+0.045,y-length,-6.4), 0.014)
		for hand in [-1, 1]:
			f.tube(zinc, Vector3(x,y,-6.4), Vector3(x+hand*0.034,y+0.047,-6.4), 0.012)
	for i in range(7):
		var x := -0.75 + i*0.122
		f.box(iron, x, 1.86, -6.41, 0.053, 0.09, 0.05)
		f.box(enamel if i%3 else rubber, x, 1.80, -6.37, 0.041, 0.14, 0.042)
		f.box(zinc, x, 1.65, -6.37, 0.011, 0.17, 0.014)
	for i in range(5):
		var x := 0.25 + i*0.18
		f.box(f.mat("927149"), x, 1.90, -6.40, 0.040, 0.24+i*0.015, 0.04)
		f.box(iron, x, 2.045+i*0.007, -6.395, 0.128, 0.045, 0.057)
	for i in range(47):
		for j in range(11):
			f.box(iron, -2.44+i*.084, 1.34+j*.102, -6.44, .012, .012, .028)
	f.box(enamel, -0.63, 0.58, -5.99, 0.88, 0.78, 0.70)
	for i in range(5):
		f.box(iron, -0.63, 0.32+i*0.13, -5.627, 0.77, 0.026, 0.035)
	f.box(iron, -2.04, 1.19, -5.94, 0.28, 0.20, 0.24)
	f.tube(zinc, Vector3(-2.17,1.23,-5.82), Vector3(-2.17,1.07,-5.66), 0.012)
	for level in [0.43,1.16,1.89,2.62]:
		f.box(zinc, 2.88, level, -8.69, 1.46, 0.052, 0.66)
		for i in range(5):
			var bottom := Vector3(2.34+i*0.26, level+0.03, -8.55)
			f.tube(enamel if i%3 == 1 else iron, bottom, bottom+Vector3.UP*(0.18+i*0.022), 0.076)
	for x in [2.20, 3.56]:
		for z in [-8.98,-8.4]:
			f.box(iron, x, 1.39, z, 0.035, 2.46, 0.035)
	_compressor(f, enamel, iron, zinc, rubber)


func _hub(f, zinc: Material, iron: Material, center: Vector3) -> void:
	f.tube(zinc, center-Vector3.BACK*0.04, center+Vector3.BACK*0.04, 0.195)
	for i in range(8):
		var offset := Vector3(cos(i*TAU/8), sin(i*TAU/8), 0)*0.133
		f.tube(iron, center+offset+Vector3.BACK*0.041, center+offset+Vector3.BACK*0.045, 0.032)
	f.tube(zinc, center+Vector3.BACK*0.043, center+Vector3.BACK*0.085, 0.062)


func _compressor(f, enamel: Material, iron: Material, zinc: Material, rubber: Material) -> void:
	var tank := CapsuleMesh.new()
	tank.radius = 0.235
	tank.height = 1.16
	tank.radial_segments = 24
	tank.rings = 8
	f.mesh(tank, enamel, Vector3(0.34, 0.56, -2.54), Basis(Vector3.FORWARD, PI/2))
	for x in [-0.02,0.68]:
		f.box(iron, x, 0.26, -2.54, 0.11, 0.20, 0.33)
	f.box(iron, 0.34, 0.81, -2.54, 0.76, 0.067, 0.36)
	f.tube(iron, Vector3(0.08,0.96,-2.60), Vector3(0.42,0.96,-2.60), 0.13)
	for fin in range(6):
		f.box(zinc, 0.58, 0.89+fin*0.042, -2.53, 0.24, 0.022, 0.21)
	f.tube(zinc, Vector3(0.68,1.11,-2.53), Vector3(0.78,0.72,-2.44), 0.022)
	f.tube(iron, Vector3(0.82,0.78,-2.46), Vector3(0.82,0.78,-2.39), 0.068)
	f.tube(f.mat("d0c9ad"), Vector3(0.82,0.78,-2.39), Vector3(0.82,0.78,-2.38), 0.054)
	f.tube(iron, Vector3(0.82,0.78,-2.376), Vector3(0.846,0.805,-2.376), 0.005)
	var previous := Vector3(0.86,0.55,-2.53)
	for i in range(37):
		var u := i/36.0
		var current := Vector3(0.37+0.54*cos(2.7*TAU*u),0.18+0.02*u, -2.23+0.47*sin(2.7*TAU*u)+0.82*u)
		f.tube(rubber, previous, current, 0.018)
		previous = current


func _lighting(f, iron: Material) -> void:
	var light_strip: Material = f.mat("e6eada", 1.75)
	for z in [-0.85, -5.75, -10.35]:
		f.box(iron, -0.87, 3.77, z, 1.45, 0.075, 0.23)
		for dz in [-0.052,0.052]:
			f.box(light_strip, -0.87, 3.718, z+dz, 1.34, 0.036, 0.033)
		for x in [-1.45,-0.29]:
			f.tube(iron, Vector3(x,3.80,z), Vector3(x,4.48,z), 0.008)
		f.lamp(Vector3(-0.87,3.51,z), "d1e9e3", 1.45 if z < -1 else 1.95, 6, z > -1)
	var amber: Material = f.mat("edd2a4", 1.35)
	f.box(iron, 0.55, 5.19, 0.32, 1.14, 0.09, 0.23)
	f.box(amber, 0.55, 5.135, 0.32, 1.02, 0.025, 0.135)
	f.lamp(Vector3(0.55,5.04,0.60), "ffd9ab", 0.43, 3.6)


func _fittings(f, iron: Material, zinc: Material, enamel: Material, rubber: Material, tire: Mesh) -> void:
	var ochre: Material = f.mat("b58c45")
	var paper: Material = f.mat("d0c2a0")
	var sage: Material = f.wall("6b7871", 0)
	# A parede da saleta serve de apoio ao painel. À direita resta a passagem para o depósito.
	f.box(sage, -0.98, 2.13, -6.65, 5.53, 3.95, .18)
	f.box(iron, -0.98, 4.12, -6.65, 5.60, .12, .24)
	for x in [-2.98, -1.15, .68]:
		f.box(iron, x, 3.17, -6.54, 1.49,.60,.05)
		for i in range(5):
			f.box(f.mat("8d9d93"), x, 2.95+i*.109,-6.50,1.39,.067,.044)
	# Desmontadora de pneus com coluna, braço de pato, mesa e pedais.
	var mx := -2.11
	var mz := -3.37
	f.box(enamel,mx,.53,mz,.72,.69,.78)
	f.box(iron,mx,.225,mz,.80,.095,.86)
	f.box(f.mat("a35a39"),mx,.54,mz+.403,.61,.41,.028)
	f.label("PNEUMÁTICA",Vector3(mx,.58,mz+.427),.052,"ead7a8")
	for i in range(3):
		f.box(iron,mx-.21+i*.19,.258,mz+.52,.126,.054,.25,Basis(Vector3.RIGHT,-.22))
		for j in range(4):
			f.box(zinc,mx-.21+i*.19,.287+j*.004,mz+.46+j*.039,.10,.012,.012)
	f.box(iron,mx,.89,mz,.58,.07,.61)
	f.tube(zinc,Vector3(mx,.9,mz),Vector3(mx,.965,mz),.303)
	for i in range(4):
		var angle := i*PI*.5+.47
		f.box(iron,mx+.23*cos(angle),.998,mz+.23*sin(angle),.085,.062,.129,Basis(Vector3.UP,-angle))
	f.box(enamel,mx-.03,1.03,mz-.43,.20,1.66,.20)
	f.box(iron,mx-.028,1.84,mz-.19,.15,.12,.56)
	f.tube(zinc,Vector3(mx,1.82,mz+.047),Vector3(mx,1.12,mz+.047),.027)
	f.box(iron,mx+.033,1.10,mz+.047,.114,.058,.06)
	f.box(ochre,mx-.04,1.51,mz-.322,.134,.17,.021)
	f.tube(rubber,Vector3(mx-.125,1.60,mz-.43),Vector3(mx-.19,1.08,mz-.38),.018)
	f.tube(rubber,Vector3(mx-.19,1.08,mz-.38),Vector3(mx-.31,.83,mz-.24),.018)
	# Macaco hidráulico baixo, rodas de ferro e concha de elevação.
	f.box(ochre,-.49,.29,-3.55,.29,.16,.74)
	f.box(iron,-.49,.41,-3.62,.16,.10,.56,Basis(Vector3.RIGHT,.24))
	f.tube(iron,Vector3(-.49,.42,-3.87),Vector3(-.49,.49,-3.87),.095)
	f.tube(zinc,Vector3(-.49,.30,-3.22),Vector3(-.45,1.12,-2.90),.024)
	f.tube(rubber,Vector3(-.45,1.12,-2.90),Vector3(-.44,1.26,-2.84),.031)
	for x in [-.69,-.34]:
		for z in [-3.79,-3.32]:
			f.tube(iron,Vector3(x,.234,z),Vector3(x+.045,.234,z),.072)
	# Pano no tampo, bandeja magnética de porcas e frascos de cola e solução.
	var cloth: Material = f.wall("9a8679",0)
	f.box(cloth,-1.20,1.135,-5.82,.49,.033,.39,Basis(Vector3.UP,.16))
	f.box(cloth,-1.17,1.062,-5.639,.43,.15,.035)
	f.tube(zinc,Vector3(-.56,1.13,-5.88),Vector3(-.56,1.16,-5.88),.13)
	for i in range(9):
		f.box(iron,-.56+.078*cos(i*2.39),1.17,-5.88+.078*sin(i*2.39),.026,.017,.024)
	for i in range(4):
		var x := .55+i*.16
		var h := .16+.07*fmod(i*.73,1)
		f.tube(enamel if i%2 else zinc,Vector3(x,1.13,-6.03),Vector3(x,1.13+h,-6.03),.051)
		f.tube(paper,Vector3(x,1.17,-6.03),Vector3(x,1.23,-6.03),.052)
		f.tube(iron,Vector3(x,1.13+h,-6.03),Vector3(x,1.16+h,-6.03),.033)
	for i in range(3):
		var x := -.18+i*.39
		f.box(ochre,x,1.23,-6.24,.36,.19,.29)
		f.box(iron,x,1.27,-6.086,.23,.05,.012)
	var bulletins := [["CALIBRAGEM","A FRIO"],["RODÍZIO","DE PNEUS"],["VÁLVULAS","E CÂMARAS"]]
	for i in range(3):
		var z := -1.53-i*1.02
		f.box(paper,-3.745,2.06,z,.022,.74,.69)
		f.box(enamel,-3.725,2.31,z,.017,.127,.65)
		f.label(bulletins[i][0],Vector3(-3.719,2.14,z),.071,"393e35",0,PI/2)
		f.label(bulletins[i][1],Vector3(-3.719,2.00,z),.068,"793e30",0,PI/2)
		for line in range(4):
			f.box(iron,-3.723,1.83+line*.027,z,.010,.010,.30+.059*sin(line))
	f.box(iron,2.48,2.28,-.116,1.29,.81,.053)
	f.box(ochre,2.48,2.28,-.083,1.24,.76,.024)
	f.label("PLANTÃO",Vector3(2.48,2.44,-.064),.139,"453d31")
	f.label("BORRACHEIRO",Vector3(2.48,2.22,-.064),.083,"493e2e")
	f.label("CHAME AO LADO",Vector3(2.48,2.06,-.064),.065,"493e2e")
	for x in [1.06,1.29]:
		for i in range(30):
			var y := .22+i*.044
			f.box(f.mat("a29376"),x+.012*sin(i*2.8),y,.043,.017+.032*absf(cos(i*4.8)),.013,.014)
	var display_basis := Basis(Vector3.RIGHT,PI/2).scaled(Vector3(.94,.94,.91))
	f.mesh(tire,rubber,Vector3(-2.95,1.86,-6.34),display_basis)
	f.label("MEIA-VIDA",Vector3(-2.95,1.39,-6.29),.070,"eee5cc")
	var stain := PlaneMesh.new()
	stain.size = Vector2(1,1)
	var oil := ShaderMaterial.new()
	var shader := Shader.new()
	shader.code = """shader_type spatial;
render_mode depth_draw_never;
void fragment() {
	vec2 p=UV*2.0-1.0;
	float edge=length(p)+0.10*sin(p.x*14.0+p.y*9.0)+0.06*sin(p.y*22.0);
	ALBEDO=vec3(0.042,0.034,0.026);
	ROUGHNESS=0.4;
	ALPHA=(1.0-smoothstep(0.52,0.96,edge))*0.48;
}"""
	oil.shader = shader
	for i in range(14):
		var sx := .23+.89*fmod(i*.723,1)
		var sz := .17+.81*fmod(i*.367,1)
		f.mesh(stain,oil,Vector3(-2.98+3.83*fmod(i*.618,1),.169+i*.00012,-.74-5.13*fmod(i*.453,1)),Basis.IDENTITY.scaled(Vector3(sx,1,sz)))


func _rubber() -> ShaderMaterial:
	var shader := Shader.new()
	shader.code = """shader_type spatial;
varying vec3 pos;
void vertex() { pos=VERTEX; }
void fragment() {
	float radius=length(pos.xz);
	float angle=atan(pos.z,pos.x);
	float cut=1.0-smoothstep(0.06,0.18,abs(fract(angle*5.72958+abs(pos.y)*13.0)-0.5));
	float crown=smoothstep(0.311,0.338,radius);
	float ring=1.0-smoothstep(0.0007,0.0021,abs(radius-0.253));
	float dust=0.5+0.25*sin(angle*7.0+radius*48.0)+0.2*sin(angle*19.0-pos.y*47.0);
	ALBEDO=vec3(0.037,0.039,0.038)*(0.76+dust*0.55)*(1.0-cut*crown*0.68)+vec3(ring*0.009);
	ROUGHNESS=0.83-0.17*crown+cut*crown*0.12;
}"""
	var material := ShaderMaterial.new()
	material.shader = shader
	return material


func _tire_mesh() -> ArrayMesh:
	# Um único perfil fechado forma o talão, a lateral abaulada e as estrias.
	var profile := PackedVector2Array([
		Vector2(.182,-.077), Vector2(.204,-.096), Vector2(.246,-.107), Vector2(.280,-.110),
		Vector2(.310,-.099), Vector2(.330,-.083), Vector2(.341,-.067), Vector2(.342,-.048),
		Vector2(.334,-.043), Vector2(.342,-.038), Vector2(.342,-.009), Vector2(.334,-.004),
		Vector2(.342,.002), Vector2(.342,.038), Vector2(.334,.043), Vector2(.342,.048),
		Vector2(.341,.067), Vector2(.330,.083), Vector2(.310,.099), Vector2(.280,.110),
		Vector2(.246,.107), Vector2(.204,.096), Vector2(.182,.077),
	])
	var vertices := PackedVector3Array()
	var normals := PackedVector3Array()
	var indices := PackedInt32Array()
	const SEGMENTS := 120
	for row in range(profile.size()):
		var p := profile[row]
		var tangent := (profile[(row+1)%profile.size()] - profile[posmod(row-1,profile.size())]).normalized()
		for col in range(SEGMENTS):
			var angle := TAU*col/SEGMENTS
			var radius := p.x
			if radius > 0.325 and posmod(col+roundi(absf(p.y)*39), 5) == 0:
				radius -= 0.006
			vertices.append(Vector3(radius*cos(angle), p.y, radius*sin(angle)))
			normals.append(Vector3(tangent.y*cos(angle), -tangent.x, tangent.y*sin(angle)))
			var a := row*SEGMENTS+col
			var b := row*SEGMENTS+(col+1)%SEGMENTS
			var c := ((row+1)%profile.size())*SEGMENTS+col
			var d := ((row+1)%profile.size())*SEGMENTS+(col+1)%SEGMENTS
			indices.append_array(PackedInt32Array([a,b,c, b,d,c]))
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_INDEX] = indices
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh
