extends RefCounted

const SHOPS := [
	["ARMARINHOS", "PONTO BAINHA", "7a4538", "edd7ae"],
	["CHAVES", "PLANTÃO DA CHAVE", "e4b957", "322e28"],
	["CASA DE TINTAS", "TINTAS DO ALTO", "285566", "f0e5c9"],
	["MÓVEIS", "MARCENARIA 72", "715034", "f3cc84"],
	["BAZAR", "IRMANDADE", "426253", "f8d299"],
	["PET SHOP", "BANHO E TOSA", "719598", "263139"],
	["SAPATARIA", "SOLA NOVA", "6c3b39", "dbc397"],
	["ELÉTRICA", "LUZ DA VÁRZEA", "d1b868", "343a3b"],
	["VIDRAÇARIA", "VIDROS REGATO", "496974", "dedabf"],
	["ESTAMPAS", "ESTAMPA DA VILA", "824a3a", "e5cfaa"],
	["CALHAS", "CALHAS DA MATA", "536261", "eed49e"],
	["FERRAGENS", "FERRO E LATA", "9f6237", "f7edce"]
]
const SERVICES := [
	["EMPÓRIO 68","DROGARIA LESTE","ARMAZÉM DO ZECA","ADEGA LIRA","CASA DO CAFÉ","DOCES DA ANA","QUITANDA","MERCADINHO","PERFUMARIA","CASA DO GRÃO","ADEGA DA VILA","TEMPEROS","EMPÓRIO DO SUL"],
	["ÓTICA","DENTISTA","DESPACHANTE","COSTUREIRA","FOTO 3 × 4","LOCAÇÕES","CÓPIAS","PAPELARIA","LAVANDERIA","CHAVEIRO","AFIAÇÃO","GRÁFICA"],
	["CONSERTO DE TV","CALÇADOS","PEÇAS & CIA","BAZAR DA RITA","BARBEARIA","BRECHÓ","TECIDOS","BIKE E PEÇAS","MOLDURAS","O RELOJOEIRO","OFICINA DO SOM","CARIMBOS","ESTOFADOS"]
]
const FACES := ["cfba97","8d9b94","b2ac9d","b99a78","c3b29f","a2afb3"]
const GATES := ["777973","46585a","744e40","70665b","505455"]
var f
var iron: Material
var stone: Material
var silver: Material


func build(front, kind: int, variant: int, near: bool, garage: bool):
	f = front
	iron = f.mat("2a3130")
	stone = f.wall("838179",3)
	silver = f.mat("a9a89b")
	var w: float = f.width
	var face: Material = f.wall(FACES[variant%6])
	var footing: Material = f.wall("514c42",4)
	var closed := garage or kind==2
	var setback := .46 if closed else 2.75
	f.box(face,0,2.,-(12.+setback)*.5,w-.012,4.,12.-setback)
	f.box(stone,0,.08,-setback*.5,w,.16,setback+.44)
	if closed:
		f.box(face,0,3.54,-.16,w-.01,.92,.68)
	else:
		f.box(stone,0,3.98,-1.31,w-.02,.076,2.88)
	for s in [-1,1]:
		f.box(face,(w*.5-.133)*s,1.63,-.1,.26,2.96,.72)
		f.box(footing,(w*.5-.133)*s,.4,-.085,.28,.53,.75)
	if garage or kind==2:
		_residence(w,variant,near,garage)
	else:
		var count := ceili(w/7.95) if w>8. else (2 if w==8. and variant%2==1 else 1)
		var unit := w/count
		for i in count:
			var x: float = (i+.5)*unit-w*.5
			var mode := (variant+2*i+int(absf(f.frame.origin.z)/8.))%4
			if w==4.:
				mode=2
			if f.corner:
				mode=0
			# Os nomes são distribuídos por atividade em vez de se repetirem na mesma quadra.
			if mode<3:
				var title: String = SERVICES[mode][f.shop_ids[mode]%SERVICES[mode].size()]
				f.shop_ids[mode]+=1
				var saved: Transform3D = f.frame
				f.frame=saved.translated_local(Vector3(x,0,0))
				f.width=unit
				preload("res://storefronts.gd").new().build(f,mode,variant+i,title,near)
				f.width=w
				f.frame=saved
				continue
			var id: int = f.shop_ids[3]%SHOPS.size()
			f.shop_ids[3]+=1
			f.box(face,x,2.,-1.48,unit,4.,2.46)
			var sign: Array = SHOPS[id]
			f.box(stone,x-unit*.5+.105,1.66,.015,.21,3.,.43)
			_shutter(x+.06,unit-.37,variant+i,near)
			var signboard: Material = f.wall(sign[2])
			f.box(signboard,x,3.51,.25,unit-.07,.74,.21)
			f.label(sign[1] if unit>5. else sign[0],Vector3(x,3.52,.369),.31,sign[3])
			f.box(iron,x,3.07,.46,unit-.01,.085,1.19 if i==0 else .84)
			if near:
				f.box(signboard,x,3.,1.04 if i==0 else .86,unit-.03,.17,.036)
				f.box(iron,x,3.89,.31,unit-.09,.034,.28)
				for k in [-1,1]:
					f.tube(iron,Vector3(x+k*(unit*.5-.3),2.83,.13),Vector3(x+k*(unit*.5-.3),3.03,.86),.021)
				if i==0 and variant%2==0:
					f.box(f.mat("ffecb7",1.7),x,2.98,.53,1.22,.052,.11)
					f.lamp(Vector3(x,2.72,.89),"ffdc9d",1.2,4.2)
	if near:
		_service(w,variant)
	if kind==0:
		var peak := 4.25+.26*(variant%4)
		f.box(face,0,peak-.39,-.04,w-.018,.78,.29)
		f.box(stone,0,peak,-.04,w-.006,.095,.39)
		f.box(f.mat("696967"),0,4.105,-6.17,w-.19,.095,11.48,Basis(Vector3.RIGHT,.016))
		for i in int(w/.22):
			f.box(silver,i*.22-w*.5+.14,4.16,-6.17,.03,.034,11.48,Basis(Vector3.RIGHT,.016))
	if f.corner:
		f.box(face,(w*.5-.068)*f.corner,2.,-1.39,.128,3.88,2.74)
		_flank(f.corner,w,variant)
	elif not closed:
		for s in [-1,1]:
			f.box(face,(w*.5-.043)*s,2.,-1.39,.08,3.89,2.74)


func _shutter(x: float,w: float,v: int,near: bool):
	var zinc: Material = f.mat(GATES[v%5])
	f.box(zinc,x,1.625,-.09,w,2.92,.09)
	for s in [-1,1]:
		f.box(iron,x+(w*.5-.04)*s,1.625,.005,.089,2.96,.17)
	f.box(iron,x,.207,.013,w,.09,.12)
	var ribs := 34 if near else 12
	for j in ribs:
		f.box(zinc,x,.23+float(j)*2.86/ribs,-.028,w-.15,.043,.042,Basis(Vector3.RIGHT,.5))
	if near:
		f.box(iron,x,.62,.005,.29,.07,.038)
		f.tube(silver,Vector3(x-.115,.62,.057),Vector3(x+.115,.62,.057),.014)
		f.box(silver,x,.255,.08,.074,.13,.049)


func _residence(w: float,v: int,near: bool,garage: bool):
	var rock: Material = f.wall("7b7165" if v%2 else "655d4e",4)
	var bronze: Material = f.mat("b7955d")
	var glass: Material = f.mat("293735")
	var gate: Material = f.mat(GATES[v%5])
	var x := -2. if garage and w==8. else 0.
	var left := x-1.79
	var right := x+1.79
	f.box(gate,x,1.59,-.216,3.58,2.87,.115)
	for j in 29:
		if v%2:
			f.box(iron,x, .24+j*.096,-.12,3.54,.054,.1,Basis(Vector3.RIGHT,-.28))
		else:
			f.box(iron,x-1.68+j*.12,1.57,-.12,.043,2.8,.11)
	for span: Vector2 in [Vector2(-w*.5,left),Vector2(right,w*.5)]:
		var section := span.y-span.x
		if section<.45:
			continue
		var mid := (span.x+span.y)*.5
		if mid<0. or section<1.85:
			f.box(rock,mid,1.6,-.08,section,3.,.38)
			if section>1.7:
				f.label(str(84+v%308),Vector3(mid,1.85,.133),.23,"d9c393")
		else:
			f.box(glass,mid,1.57,-.26,section,2.76,.07)
			f.box(f.mat("ffc686",.83),mid,2.66,-.206,section,.34,.036)
			var pitch := ceili(section/.123)
			for j in pitch:
				f.box(iron,span.x+.04+section*j/pitch,1.55,.077,.027,2.74,.067)
			for y in [.23,1.24,2.84]:
				f.box(iron,mid,y,.06,section,.056,.097)
			for k in [span.x+.12,span.y-.14]:
				f.box(rock,k,1.62,.038,.26,2.97,.42)
			f.box(bronze,mid-.43,1.25,.19,.034,.56,.046)
			f.box(iron,mid+.61,1.48,.17,.21,.37,.093)
			for j in 6:
				f.box(silver,mid+.61,1.53+j*.013,.222,.146,.006,.008)
			f.box(f.mat("ffbd68",1.),mid+.6,1.4,.222,.027,.02,.01)
			if near:
				f.lamp(Vector3(mid,2.56,.57),"ffcb87",1.46,4.4)
	f.box(rock,0,3.61,.2,w-.04,.75,.14)
	f.box(stone,0,3.16,.57,w,.14,1.62)
	f.box(iron,0,3.19,1.38,w,.17,.066)
	if near:
		var name: String = ["EDIFÍCIO   IPÊ  DO  VALE","RESIDENCIAL   PRAÇA  ALTA","ED.   PÁTIO  DAS  AVES","VILA   DA  SERRA"][v%4]
		f.label(name,Vector3(0,3.58,.292),.195,"e7c38f")


func _service(w: float,v: int):
	# Ramal aparente, cinta, leitura do relógio e caixa de entrada do lote.
	var x := -w*.5+.14
	var pipe: Material = f.mat("898c81")
	f.tube(pipe,Vector3(x,.17,.34),Vector3(x,3.99,.34),.052)
	for y in [.27,1.13,2.48,3.85]:
		f.box(iron,x,y,.33,.134,.037,.16)
	var edge := w*.5-.15
	f.tube(silver,Vector3(edge,.19,.31),Vector3(edge,3.14,.31),.018)
	f.box(pipe,edge,1.45,.312,.295,.486,.154)
	f.box(iron,edge,1.49,.392,.229,.286,.026)
	f.tube(silver,Vector3(edge,1.52,.407),Vector3(edge,1.52,.432),.092)
	f.box(iron,edge,1.54,.436,.103,.032,.012)
	f.label(str(127+v%230),Vector3(edge,2.15,.323),.088,"ffedcd")


func _flank(s: int,w: float,v: int):
	var x := w*.5*s
	if s<0:
		var paint := ShaderMaterial.new()
		paint.shader = preload("res://viaduct.gdshader")
		paint.set_shader_parameter("plaster",f.masonry.albedo_texture)
		f.box(paint,x-.018,2.,-6.,.062,3.91,11.94)
		f.box(stone,x,3.98,-6.,.27,.112,12.)
		for z in [-.73,-6.32,-11.54]:
			f.tube(iron,Vector3(x-.142,.15,z),Vector3(x-.142,4.04,z),.061)
			for y in [.38,2.48,3.71]:
				f.box(silver,x-.14,y,z,.15,.042,.16)
		f.box(f.mat("243f68"),x-.113,3.36,-1.86,.086,.47,2.08)
		f.label("R.  DO  CORTUME",Vector3(x-.161,3.37,-1.86),.116,"efe6cf",.7,-PI/2.)
		f.box(iron,x-.36,3.96,-7.,.76,.09,1.52)
		f.box(f.mat("ffe7bd",1.4),x-.64,3.895,-7.,.11,.065,1.29)
		f.lamp(Vector3(x-.74,3.57,-7.),"ffe5b2",2.94,6.3)
		return
	var dark: Material = f.mat("394445")
	var tile: Material = f.wall("60726e" if v%2 else "795643",1)
	f.box(tile,x,.59,-6.,.031,1.18,11.96)
	f.box(stone,x,3.9,-6.,.072,.16,12.)
	for i in 3:
		var z := -2.-i*3.64
		f.box(dark,x,2.13,z,.092,1.23,1.94)
		for j in 13:
			f.box(silver,x+.08*s,2.13,z-.87+j*.145,.04,1.26,.028)
		f.box(stone,x+.09*s,1.47,z,.27,.09,2.04)
	f.box(f.mat("253e64"),x+.07*s,3.07,-1.69,.077,.46,2.49)
	f.label("R.  DO  CORTUME",Vector3(x+.118*s,3.08,-1.69),.14,"f0efe2",.7,s*PI*.5)
