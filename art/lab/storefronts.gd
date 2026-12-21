extends RefCounted

const FACES := ["335b55", "814339", "3b5367", "775635", "583a43"]
const STOCK := ["a65332", "d9c794", "476966", "b98943", "824240", "677986", "ede1ca"]
var glass := StandardMaterial3D.new()
var rng := RandomNumberGenerator.new()
var iron: Material
var trim: Material
var color: Material
var sill: Material
var w: float
var hand: int


func _init():
	glass.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	glass.albedo_color = Color(.22, .35, .38, .17)
	glass.roughness = .12


func build(f, mode: int, variant: int, text: String, near: bool):
	rng.seed = variant
	hand = 1 if variant % 2 else -1
	var tint: String = FACES[rng.randi_range(0, FACES.size() - 1)]
	color = f.mat(tint)
	iron = f.mat("262c2e")
	trim = f.mat("a6a69b")
	sill = f.wall("484641", 4)
	var wall: Material = f.wall("d7ceba", 1 if mode == 0 else 0)
	w = f.width - .44
	var z := [-.15, -.34, -1.16][mode] as float
	# A soleira e o rebaixo encontram as duas ombreiras, mesmo nas lojas largas.
	for s: int in [-1, 1]:
		var x := s * (w * .5 + .09)
		f.box(wall, x, 2.055, -1.33, .18, 3.79, 2.74)
		f.box(sill, x, .45, .055, .185, .58, .065)
		f.box(iron, s * (w * .5 - .03), 1.55, z + .02, .064, 2.74, .12)
	f.box(sill, 0., .187, z * .5, w, .054, .24 - z)
	f.box(wall, 0., 3.41, -.72, w, 1.08, 1.49)
	f.box(wall, 0., 2.93, -1.35, w, .1, 2.7)
	f.box(iron, 0., 2.84, z, w, .105, .21)
	f.box(iron, 0., 2.39, z + .03, w, .066, .09)
	var door := hand * (.5 * w - 1.11)
	f.box(iron, door, 1.29, z + .025, .069, 2.2, .09)
	f.box(iron, 0., .256, z + .015, w, .103, .093)
	f.box(trim, door + hand * .13, 1.19, z + .123, .036, .63, .048)
	for y in [.92, 1.46]:
		f.box(trim, door + hand * .13, y, z + .075, .039, .032, .105)
	var n := ceili((w - 1.11) / 1.53)
	for i in range(1, n):
		var x := hand * (-w * .5 + i * (w - 1.11) / n)
		f.box(iron, x, 1.55, z + .022, .045, 2.61, .078)
	var letter := minf(.39, (w - .32) / (1.04 * maxi(1, text.length())))
	match mode:
		0:
			f.box(glass, 0., 1.55, z, w, 2.63, .018)
			f.box(color, 0., 3.339, .137, w + .18, .776, .285)
			f.box(f.mat("ffe5b0", .88), 0., 3.339, .287, w - .12, .617, .03)
			f.label(text, Vector3(0., 3.34, .314), letter, "342821", 1.)
			_display(f, near)
		1:
			f.box(f.mat("293a40"), 0., 1.55, z - .11, w, 2.63, .02)
			f.box(glass, 0., 1.55, z, w, 2.63, .019)
			f.box(color, 0., 3.4, .036, w - .03, .76, .031)
			f.box(trim, 0., 3.1, .058, w - .28, .022, .014)
			f.label(text, Vector3(0., 3.429, .072), letter * .86, "f0e6cc")
			_blinds(f, z, near)
		2:
			f.box(f.mat("1b2225"), 0., 1.55, z - .06, w, 2.63, .04)
			f.box(color, -hand * .555, .69, z, w - 1.11, .84, .033)
			f.label(text, Vector3(0., 3.579, .045), letter, tint)
			_awning(f, near)


func _display(f, near: bool):
	var span := w - 1.25
	var cx := -hand * .54
	f.box(f.wall("cac4aa"), 0., 1.54, -2.626, w, 2.74, .112)
	f.box(color, cx, .584, -.708, span, .839, .64)
	f.box(sill, cx, 1.04, -.708, span + .07, .081, .701)
	f.box(trim, cx, .89, -.38, span, .027, .026)
	var lamp: Material = f.mat("ffebc9", 2.8)
	f.box(trim, 0., 2.832, -1.06, w * .67, .115, .248)
	f.box(lamp, 0., 2.757, -1.06, w * .65, .042, .19)
	f.lamp(Vector3(0., 2.39, -1.32), "ffebca", 1.83, 4.95)
	# Embalagens agrupadas por lote, com alturas e rótulos por fileira.
	var count := mini(23, floori(span / .14)) if near else 6
	var dx := span / count
	for row in 4:
		var y := .95 + .423 * row
		f.box(trim, cx, y, -2.352, span + .061, .055, .423)
		var product: Material = color
		var h := .25
		for i in count:
			if i % (3 if near else 1) == 0:
				product = f.mat(STOCK[rng.randi_range(0, STOCK.size() - 1)])
				h = rng.randf_range(.17, .341)
			var x := cx + (i + .5) * dx - span * .5
			f.box(product, x, y + .028 + h * .5, -2.289, dx * .89, h, .223)
			if near:
				f.box(f.mat("e1cba5"), x, y + h * .56, -2.172, dx * .72, .061, .013)
	# Grade de enrolar recolhida em parte sobre a bandeira da vitrine.
	for i in (9 if near else 4):
		f.box(iron, 0., 2.78 - i * (.056 if near else .144), -.012, w, .022, .035)
	for i in (15 if near else 5):
		f.box(iron, (i + .5) * w / (15 if near else 5) - w * .5, 2.58, -.01, .021, .53, .034)
	if near:
		for i in 12:
			var x := cx - .41 * span + i * span * .055
			f.box(f.mat(STOCK[i / 3]), x, 1.195, -.617, span * .05, .228, .144)
		for s: int in [-1, 1]:
			f.box(iron, cx + s * span * .5, 1.4, -2.41, .047, 2.47, .21)


func _blinds(f, z: float, near: bool):
	var span := w - 1.11
	var cx := -.555 * hand
	var count := ceili(span / (.101 if near else .216))
	var dx := span / count
	var blind: Material = f.mat("a19d8c" if hand > 0 else "849295")
	for i in count:
		var angle := .39 + .064 * sin(i)
		f.box(blind, cx + (i + .5) * dx - span * .5, 1.368, z - .059, dx, 1.964, .012,
				Basis(Vector3.UP, angle))
	f.box(color, 0., 1.175, z + .013, w, .275, .006)
	f.box(trim, 0., 1.38, z + .013, w, .036, .006)
	f.box(sill, cx, .311, z + .04, span, .234, .23)
	if near:
		for i in 9:
			f.box(iron, hand * (w * .5 - .56), 2.461 + i * .038, z, 1.04, .015, .043)
		f.box(trim, hand * (w * .5 + .09), 1.458, .089, .13, .26, .058)
		f.box(iron, hand * (w * .5 + .09), 1.491, .127, .089, .11, .025)


func _awning(f, near: bool):
	var tilt := Basis(Vector3.RIGHT, .457)
	f.box(color, 0., 2.925, .411, w + .21, .042, .986, tilt)
	f.box(color, 0., 2.583, .844, w + .21, .26, .043)
	f.box(trim, 0., 2.487, .868, w + .21, .019, .012)
	for s: int in [-1, 1]:
		var x := s * (w * .5 + .047)
		f.tube(iron, Vector3(x, 2.35, .02), Vector3(x, 2.676, .82), .022)
	f.box(iron, 0., 2.66, .812, w + .18, .055, .053)
	if near:
		for i in ceili(w / .49):
			var x := i * .49 - w * .5 + .025
			f.box(trim, x, 2.949, .42, .019, .008, .982, tilt)
			f.box(trim, x, 2.584, .868, .019, .25, .007)
	var bars := ceili(w / (.128 if near else .219))
	for i in bars:
		f.box(iron, (i + .5) * w / bars - w * .5, 1.524, -.036, .034, 2.683, .043)
	for y in [.226, .86, 1.33, 2.19, 2.81]:
		f.box(iron, 0., y, -.018, w, .052, .056)
	f.box(iron, 0., 1.532, .009, .071, 2.67, .046)
	f.box(trim, 0., 1.223, .054, .17, .17, .053)
