extends RefCounted

# O módulo assume a laje do térreo em 4 m. O lote fornece os materiais
# compartilhados e transforma as peças da casa para a orientação da rua.
const PLASTER := ["d5c5a8", "aabcb2", "ddbd98", "b5bbc2", "d3d0c2", "cca797"]
const TILE := ["416665", "835044", "546777", "a58256"]
const TRIM := ["314b45", "553b32", "384453", "675748"]
const SIDES := [-1, 1]

var lot
var rng := RandomNumberGenerator.new()
var width: float
var style: int
var hand: int
var detailed: bool
var tower: bool
var paint: Material
var accent: Material
var coping: Material
var frame: Material
var iron: Material
var shadow: Material
var metal: Material


func build(f, kind: int, floors: int, variant: int, close_up: bool):
	lot = f
	rng.seed = variant
	tower = kind == 2
	width = f.width - (.84 if tower else .34)
	style = variant % 3
	hand = f.corner if f.corner != 0 else SIDES[rng.randi_range(0, 1)]
	var color := rng.randi_range(0, TILE.size() - 1)
	paint = f.wall(PLASTER[rng.randi_range(0, PLASTER.size() - 1)])
	accent = f.wall("a66246", 2) if tower and style == 2 else f.wall(TILE[color], 1)
	coping = f.wall("d5cfc0", 3)
	frame = f.mat("b8b5a9" if tower and style != 2 else TRIM[color])
	iron = f.mat("353938")
	shadow = f.mat("25282a")
	metal = f.mat("9d9c8f")
	var pitch := 2.94 if tower else 3.25
	var height := pitch * floors
	var top := 4. + height
	var half := width * .5
	f.box(paint, 0., 4. + height * .5, -6., width, height, 12.)
	f.box(coping, 0., 4.08, -5.9, width + .16, .16, 12.38)
	for s: int in SIDES:
		# As empenas trazem junta vertical, prumada e caixa da escada.
		f.box(accent, s * (half + .03), 4. + height * .5, -6., .06, height, 2.4)
		f.box(metal, s * (half + .065), 4. + height * .5, -7.33, .09, height, .09)
		f.box(coping, s * (half + .04), 4. + height * .5, -4.74, .08, height, .14)
		if tower or style == 0:
			f.box(coping, s * (half - .37), 4. + height * .5, .082, .21, height, .17)
	for level in floors:
		# As escolhas de um apartamento não mudam a iluminação dos vizinhos
		# quando o lote ganha ou perde ferragens finas.
		rng.seed = variant * 8191 + level * 709
		detailed = close_up and level < 5
		var y := 4. + pitch * level
		_service_windows(y)
		if tower:
			_apartment(y)
		else:
			_townhouse(y)
		if detailed:
			f.box(iron, .14 - half, y + .62, .09, .14, .046, .18)
	var pitched := not tower and style == 1
	var drain := Vector3(.14 - half, top + (-.31 if pitched else .05), .09)
	f.tube(metal, Vector3(.14 - half, 4., .09), drain, .055)
	if pitched:
		f.tube(metal, drain, Vector3(drain.x, top - .19, .555), .055)
	else:
		f.tube(metal, drain, Vector3(drain.x, top + .05, -.28), .055)
	_roof(top, close_up)
	lot = null


# O mesmo caixilho se encaixa na frente, nas laterais ou no fundo.
func _window(x: float, bottom: float, z: float, w: float, h: float,
		face := Basis.IDENTITY, fine := false):
	var center := Vector3(x, bottom + h * .5, z)
	var at := center + face.z * .017
	lot.box(shadow, at.x, at.y, at.z, w + .12, h + .12, .047, face)
	at = center + face.z * .049
	lot.box(lot.pane(rng.randi()), at.x, at.y, at.z, w, h, .025, face)
	at = center + face.z * .092
	lot.box(frame, at.x, at.y, at.z, .052, h + .05, .068, face)
	if not fine:
		return
	for s: int in SIDES:
		var edge := at + face.x * (s * (w * .5 + .02))
		lot.box(frame, edge.x, edge.y, edge.z, .061, h + .1, .081, face)
		lot.box(frame, at.x, at.y + s * (h * .5 + .02), at.z, w, .06, .084, face)
		if w > 2.45:
			edge = at + face.x * s * w * .25
			lot.box(frame, edge.x, at.y, edge.z, .031, h, .043, face)
	lot.box(coping, at.x, bottom - .082, at.z, w + .26, .065, .235, face)
	if h > 1.6:
		lot.box(frame, at.x, bottom + h - .37, at.z, w, .04, .042, face)


func _service_windows(y: float):
	for s: int in SIDES:
		var face := Basis(Vector3.UP, s * PI * .5)
		var x := width * .5 * s
		_window(x + .06 * s, y + 1.3, -6., 1.28, .75, face)
		lot.box(coping, x + .08 * s, y + .09, -6., .1, .13, 12.)
		if lot.corner == s:
			_window(x, y + .91, -1.96, 2.15, 1.48, face, detailed)
			_window(x, y + .91, -9.84, 1.8, 1.48, face, detailed)
		if tower and lot.corner != s:
			_window(x, y + 1.37, -9.48, 1.03, .86, face)
		_window(width * s * .26, y + .98, -12., 1.96, 1.33, Basis(Vector3.UP, PI))


func _apartment(y: float):
	var bay := (width - 1.08) * .5
	var span := minf(4.35, bay - .32)
	match style:
		0:
			# Fita contínua de caixilhos com brises de concreto sobre a verga.
			lot.box(accent, 0., y + .43, .022, width - .98, .72, .056)
			lot.box(coping, 0., y + .83, .13, width - .91, .096, .28)
			for s: int in SIDES:
				_window(s * bay * .5, y + .98, 0., bay - .22, 1.37, Basis.IDENTITY, detailed)
			for row in 3:
				lot.box(coping, 0., y + 2.5 + row * .15, .25, width - .88, .076, .52,
						Basis(Vector3.RIGHT, .12))
			for i in 5:
				lot.box(coping, (i - 2.) * bay * .5, y + 2.67, .21, .075, .59, .45)
			if detailed and rng.randf() < .49:
				_condenser(hand * bay * .7, y + .46)
		1:
			lot.box(accent, 0., y + 1.47, .11, .38, 2.94, .24)
			for s: int in SIDES:
				var x := s * bay * .5
				_window(x, y + .22, 0., span - .43, 2.14, Basis.IDENTITY, detailed)
				_balcony(x, y, span, 1.22, true)
				lot.box(coping, x - s * (span * .5 - .08), y + 1.49, .642, .158, 2.9, 1.28)
		2:
			var x := hand * (width * .5 - span * .5 - .58)
			_window(x, y + .22, 0., span - .55, 2.19, Basis.IDENTITY, detailed)
			_balcony(x, y, span, 1.35, false)
			var wing := width - span - 1.36
			var center := -hand * (span * .5 + .12)
			var count := 2 if wing > 4.5 else 1
			var step := wing / count
			for i in count:
				var offset := center + (i - (count - 1.) * .5) * step
				var w := minf(2.47, step - .6)
				_window(offset, y + .98, 0., w, 1.29, Basis.IDENTITY, detailed)
				_shade(offset, y + 2.35, w)
			lot.box(accent, x - hand * (span * .5 + .12), y + 1.47, .33, .27, 2.94, .68)
			if detailed and rng.randf() < .37:
				_condenser(center, y + .48)


func _townhouse(y: float):
	var count := roundi(width / 4.)
	if style == 0:
		count = 3 if width < 13. else 5
	var step := (width - 1.05) / count
	var span := minf(1.82, step - .64)
	var middle := floori((count - 1.) * .5)
	if style == 2:
		_balcony(0., y, width - .85, 1.12, true)
		for s: int in SIDES:
			lot.box(accent, s * (width * .5 - .51), y + 1.63, .57, .17, 3.24, 1.18)
	for i in count:
		var x := step * (i - (count - 1.) * .5)
		var door := i == middle and style != 1
		var bottom := y + (.22 if door else .92)
		_window(x, bottom, 0., span, y + 2.59 - bottom, Basis.IDENTITY, detailed)
		match style:
			0:
				lot.box(coping, x, y + 2.75, .13, span + .47, .16, .275)
				lot.box(accent, x, y + 2.89, .06, span + .21, .12, .14)
				if door:
					_balcony(x, y, span + .55, .73, false)
				elif detailed:
					for j in 2:
						lot.box(iron, x, y + .99 + .25 * j, .168, span + .13, .033, .045)
					for j in 6:
						lot.box(iron, x + (j - 2.5) * span / 5., y + 1.05, .166, .022, .4, .029)
			1:
				# Venezianas externas de madeira com uma folha por lado.
				for s: int in SIDES:
					var pivot := x + s * (span * .5 + .38)
					lot.box(frame, pivot, y + 1.75, .078, .62, 1.77, .105)
					if detailed:
						for row in 7:
							lot.box(frame, pivot, y + 1.07 + .227 * row, .14, .5, .159, .064,
									Basis(Vector3.RIGHT, .36))
				lot.box(coping, x, y + .8, .145, span + .48, .112, .3)
				if i == 0:
					_condenser(x, y + .45)
			2:
				_shade(x, y + 2.64, span)
	lot.box(coping, 0., y + 3.15, .18, width + .12, .2, 2.16 if style == 2 else .4)


func _shade(x: float, top: float, w: float):
	var drop := rng.randf_range(.13, 1.25)
	lot.box(metal, x, top - drop * .5, .145, w + .064, drop, .046)
	lot.box(frame, x, top - drop, .173, w + .074, .043, .053)
	if detailed:
		for i in floori(drop / .095):
			lot.box(frame, x, top - (i + .5) * .095, .17, w, .012, .018)


func _balcony(x: float, y: float, w: float, depth: float, solid: bool):
	lot.box(coping, x, y + .1, depth * .5, w, .2, depth + .16)
	lot.box(shadow, x, y + .052, depth + .08, w, .019, .017)
	var base := y + .2
	var sill := .78 if solid else .14
	lot.box(accent, x, base + sill * .5, depth, w - .08, sill, .12)
	lot.box(coping, x, base + sill, depth, w - .034, .063, .161)
	lot.box(iron, x, base + 1.1, depth, w - .11, .059, .065)
	var rail := w - .19
	var bars := ceili(rail / (.14 if detailed and not solid else 1.05))
	for i in bars + 1:
		lot.box(iron, x + (float(i) / bars - .5) * rail, base + (1.1 + sill) * .5,
				depth, .031, 1.1 - sill, .032)
	for s: int in SIDES:
		var edge := x + s * rail * .5
		lot.box(accent, edge, base + .43, depth * .5, .119, .86, depth - .01)
		lot.box(iron, edge, base + 1.1, depth * .5, .051, .059, depth)
		lot.box(iron, edge, base + .97, .09, .035, .28, .042)
	if not solid and not detailed:
		for i in 3:
			lot.box(iron, x, base + .42 + i * .22, depth, rail, .048, .035)
	if not detailed:
		return
	if rng.randf() < .46:
		var px := x + w * .5 - .51
		var pz := depth - .43
		lot.box(lot.mat("995539"), px, base + .22, pz, .34, .44, .31)
		lot.box(lot.mat("bd7253"), px, base + .44, pz, .38, .082, .35)
		for i in 11:
			var tilt := Basis(Vector3.UP, i * 2.4) * Basis(Vector3.RIGHT, .24 + .083 * i)
			var length := minf(rng.randf_range(.7, 1.03), .46 / maxf(.1, tilt.y.z))
			var leaf := Vector3(px, base + .46, pz) + tilt.y * length * .5
			lot.box(lot.mat("456345" if i % 2 else "617741"), leaf.x, leaf.y, leaf.z,
					.096, length, .03, tilt)
	if rng.randf() < .21:
		var cloth: Material = lot.mat("b05d47" if rng.randf() < .5 else "a5b7ba")
		lot.box(cloth, x - .29, base + .736, depth + .086, .64, .8, .021)
		lot.box(cloth, x - .29, base + 1.14, depth, .64, .021, .19)


func _condenser(x: float, y: float):
	lot.box(metal, x, y, .235, .79, .49, .34)
	for s: int in SIDES:
		lot.box(iron, x + .29 * s, y - .26, .22, .049, .05, .45)
		lot.box(iron, x + .29 * s, y - .105, .05, .049, .35, .12)
	lot.tube(shadow, Vector3(x - .116, y, .397), Vector3(x - .116, y, .412), .193)
	if detailed:
		for i in 8:
			lot.box(metal, x - .116, y + (i - 3.5) * .047, .42, .39, .013, .017)
		lot.tube(metal, Vector3(x - .116, y, .409), Vector3(x - .116, y, .437), .055)
		lot.tube(iron, Vector3(x + .39, y, .23), Vector3(x + .53, y - .07, 0.), .025)


func _roof(y: float, near: bool):
	if not tower and style == 1:
		_tile_roof(y, near)
		return
	var h := .76 if tower else .52
	for s: int in SIDES:
		lot.box(paint, s * (width * .5 - .071), y + h * .5, -6., .15, h, 12.)
		lot.box(coping, s * (width * .5 - .071), y + h, -6., .26, .088, 12.)
	lot.box(paint, 0., y + h * .5, -11.93, width, h, .16)
	lot.box(accent, 0., y + h * .5, -.059, width, h, .18)
	lot.box(coping, 0., y + h, .09, width + .23, .12, .45)
	if not tower and style == 0:
		for i in 2:
			var w := width * (.62 - i * .26)
			lot.box(paint, 0., y + h + .18 + i * .31, .012, w, .36, .23)
			lot.box(coping, 0., y + h + .33 + i * .31, .055, w + .18, .08, .38)
	if tower:
		var x := width * .125 * hand
		lot.box(coping, 0., y - .066, .58, width + .21, .18, 1.71)
		lot.box(paint, x, y + 1.62, -5.74, 4.2, 3.24, 4.72)
		lot.box(coping, x, y + 3.3, -5.74, 4.48, .16, 5.)
		lot.box(accent, x + .47, y + 4.06, -6.39, 2.85, 1.54, 3.)
		lot.box(coping, x + .47, y + 4.85, -6.39, 3.07, .13, 3.26)
		for i in 5:
			lot.box(iron, x - .78, y + 1.72 + i * .16, -3.34, 1.47, .112, .13)
	var mast := Vector3(-width * .23, y, -2.65)
	var tip := mast + Vector3.UP * (6.36 if tower else 2.36)
	lot.tube(metal, mast, tip, .042)
	lot.box(iron, tip.x, tip.y, tip.z, 1.76, .034, .043)
	for i in 6:
		lot.box(metal, tip.x + (i - 2.5) * .32, tip.y, tip.z, .025, .025, 1.28 - i * .16)


func _tile_roof(y: float, near: bool):
	var clay: Material = lot.mat("974c36")
	var ridge: Material = lot.mat("ba694a")
	# O oitão recebe fiadas cada vez mais curtas sob as duas águas.
	for i in 15:
		lot.box(paint, 0., y + .05 + i * .1, -6., width, .106, 12. - .8 * i)
	for s: int in SIDES:
		var tilt := Basis(Vector3.RIGHT, s * atan(.25))
		lot.box(clay, 0., y + .74, -6. + s * 3.26, width + .26, .175, 6.76, tilt)
		if near:
			var count := ceili(width / .22)
			for i in count:
				var x := ((i + .5) / count - .5) * width
				lot.box(ridge, x, y + .84, -6. + s * 3.26, .088, .071, 6.77, tilt)
		lot.box(frame, 0., y - .14, -6. + s * 6.53, width + .28, .184, .092)
	lot.box(metal, 0., y - .18, .611, width + .22, .11, .15)
	lot.tube(ridge, Vector3(-width * .5, y + 1.65, -6.), Vector3(width * .5, y + 1.65, -6.), .125)
