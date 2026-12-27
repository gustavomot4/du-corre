# The inside of the engine at full tilt: four pistons, their rods and crankshaft, the
# valves and the camshafts, cut open. It fires on the sixteenth notes of the song, so a
# turn of the crankshaft takes two of them. Metres, five times the real size.
extends Node3D

const BORE := 0.40
const PITCH := 0.47
const THROW := 0.21
const ROD := 0.74
const DECK := 1.34
## Which cylinder fires at each half turn, from the front.
const ORDER: Array[int] = [0, 2, 3, 1]
const ROUND := 40
const LIFT := 0.075

## Turns of the crankshaft so far.
var turns := 0.0

var _crank := Node3D.new()
var _cams: Array[Node3D] = []
var _pistons: Array[Node3D] = []
var _rods: Array[Node3D] = []
var _valves := []
var _fires: Array[MeshInstance3D] = []
var _flashes: Array[OmniLight3D] = []
var _steel := _metal(Color(0.62, 0.64, 0.67), 0.26)
var _forged := _metal(Color(0.34, 0.35, 0.37), 0.42)
var _alloy := _metal(Color(0.74, 0.75, 0.77), 0.34)
var _bronze := _metal(Color(0.78, 0.50, 0.24), 0.3)
var _block := _metal(Color(0.12, 0.125, 0.135), 0.55)


func _ready() -> void:
	add_child(_crank)
	for i in 4:
		_build_cylinder(i)
	_build_crank()
	_build_cams()
	_build_block()
	_build_lights()
	pose(0.0)


## Puts every part where it is after this many turns, with the fire at `power`.
func pose(now: float, power := 1.0) -> void:
	turns = now
	_crank.rotation.z = -now * TAU
	for i in 4:
		var at := now * TAU + (0.0 if i in [0, 3] else PI)
		var pin := Vector2(sin(at) * THROW, cos(at) * THROW)
		var up := pin.y + sqrt(ROD * ROD - pin.x * pin.x)
		var x := _x_of(i)
		_pistons[i].position = Vector3(0.0, up, x)
		_rods[i].position = Vector3(pin.x, pin.y, x)
		_rods[i].rotation.z = asin(clampf(pin.x / ROD, -1.0, 1.0))
		# 0 when it fires, 1 two turns of the crankshaft later.
		var phase := fposmod(now * 0.5 - ORDER.find(i) * 0.25, 1.0)
		var fire := exp(-phase * 13.0) * power
		_fires[i].visible = fire > 0.02
		var room := maxf(DECK - up - 0.16, 0.03)
		_fires[i].position = Vector3(0.0, DECK - room * 0.5, x)
		_fires[i].scale = Vector3(1.0, room / 0.2, 1.0)
		(_fires[i].material_override as StandardMaterial3D).emission_energy_multiplier = fire * 5.5
		_flashes[i].light_energy = fire * 3.2
		_flashes[i].position = Vector3(-0.12, DECK - room * 0.5, x)
		for side in 2:
			# The exhaust valve opens in the third quarter and the other in the last.
			var middle := 0.625 if side == 0 else 0.875
			var open := (
				maxf(cos((phase - middle) * TAU * 1.9), 0.0) if absf(phase - middle) < 0.14 else 0.0
			)
			var valve: Node3D = _valves[i][side]
			valve.position = valve.get_meta(&"shut") - valve.basis.y * open * LIFT
	for side in 2:
		_cams[side].rotation.z = -now * PI


func _x_of(i: int) -> float:
	return (i - 1.5) * PITCH


func _build_cylinder(i: int) -> void:
	var x := _x_of(i)
	var piston := Node3D.new()
	var r := BORE * 0.5 - 0.006
	_lathe(
		piston,
		[
			Vector2(0.0, 0.135),
			Vector2(r * 0.55, 0.13),
			Vector2(r * 0.62, 0.15),
			Vector2(r * 0.96, 0.15),
			Vector2(r, 0.142),
			Vector2(r, 0.118),
			Vector2(r - 0.014, 0.116),
			Vector2(r - 0.014, 0.102),
			Vector2(r, 0.1),
			Vector2(r, 0.082),
			Vector2(r - 0.014, 0.08),
			Vector2(r - 0.014, 0.066),
			Vector2(r, 0.064),
			Vector2(r, 0.044),
			Vector2(r - 0.014, 0.042),
			Vector2(r - 0.014, 0.026),
			Vector2(r, 0.024),
			Vector2(r, -0.12),
			Vector2(r - 0.03, -0.125),
			Vector2(r - 0.03, 0.0),
		],
		_alloy
	)
	for high: float in [0.109, 0.073, 0.034]:
		_ring(piston, r + 0.003, 0.012, high, _forged)
	_pin(piston, Vector3.ZERO, 0.045, BORE * 0.8, _steel)
	add_child(piston)
	_pistons.append(piston)

	var rod := Node3D.new()
	_box(rod, Vector3(0, ROD * 0.5, 0), Vector3(0.07, ROD * 0.78, 0.075), _forged)
	for side: float in [-1.0, 1.0]:
		_box(rod, Vector3(side * 0.045, ROD * 0.5, 0), Vector3(0.028, ROD * 0.8, 0.105), _steel)
	_pin(rod, Vector3.ZERO, 0.125, 0.12, _steel)
	_pin(rod, Vector3.ZERO, 0.132, 0.05, _forged)
	_pin(rod, Vector3(0, ROD, 0), 0.075, 0.1, _bronze)
	for side: float in [-1.0, 1.0]:
		_box(rod, Vector3(side * 0.135, -0.01, 0), Vector3(0.05, 0.16, 0.08), _steel)
	add_child(rod)
	_rods.append(rod)

	var pair := []
	for side in 2:
		var valve := Node3D.new()
		var tilt := 0.32 if side == 0 else -0.32
		valve.basis = Basis(Vector3.BACK, -tilt)
		var foot := Vector3(0.1 if side == 0 else -0.1, DECK + 0.02, x)
		_lathe(
			valve,
			[
				Vector2(0.0, -0.01),
				Vector2(0.082, -0.01),
				Vector2(0.084, 0.006),
				Vector2(0.03, 0.045),
				Vector2(0.014, 0.09),
				Vector2(0.013, 0.42),
				Vector2(0.0, 0.42),
			],
			_steel
		)
		_lathe(
			valve,
			[Vector2(0.0, 0.43), Vector2(0.06, 0.43), Vector2(0.062, 0.36), Vector2(0.05, 0.35)],
			_alloy
		)
		_spring(valve, 0.048, 0.18, 0.35, _bronze if side == 1 else _steel)
		valve.position = foot
		valve.set_meta(&"shut", foot)
		add_child(valve)
		pair.append(valve)
	_valves.append(pair)

	var fire := MeshInstance3D.new()
	var puff := CylinderMesh.new()
	puff.top_radius = BORE * 0.46
	puff.bottom_radius = BORE * 0.46
	puff.height = 0.2
	fire.mesh = puff
	var hot := StandardMaterial3D.new()
	hot.shading_mode = BaseMaterial3D.SHADING_MODE_PER_PIXEL
	hot.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	hot.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	hot.albedo_color = Color(0, 0, 0, 0.55)
	hot.emission_enabled = true
	hot.emission = Color(1.0, 0.42, 0.10)
	fire.material_override = hot
	add_child(fire)
	_fires.append(fire)
	var flash := OmniLight3D.new()
	flash.light_color = Color(1.0, 0.5, 0.16)
	flash.omni_range = 1.5
	flash.light_specular = 1.2
	add_child(flash)
	_flashes.append(flash)


func _build_crank() -> void:
	for i in 5:
		_pin(_crank, Vector3(0, 0, (i - 2.0) * PITCH), 0.105, 0.12, _steel)
	for i in 4:
		var way := 1.0 if i in [0, 3] else -1.0
		_pin(_crank, Vector3(0, way * THROW, _x_of(i)), 0.1, 0.15, _steel)
		for side: float in [-1.0, 1.0]:
			var z := _x_of(i) + side * 0.115
			_box(_crank, Vector3(0, way * 0.1, z), Vector3(0.2, 0.36, 0.07), _forged)
			# The weight on the other side is a slice of a disc.
			_slice(_crank, Vector3(0, 0, z), 0.31, 0.075, -way, _forged)
	_pin(_crank, Vector3(0, 0, -2.0 * PITCH - 0.2), 0.3, 0.1, _block)
	_pin(_crank, Vector3(0, 0, -2.0 * PITCH - 0.27), 0.09, 0.08, _bronze)
	for i in 8:
		var at := Vector2.from_angle(i * TAU / 8.0) * 0.2
		_pin(_crank, Vector3(at.x, at.y, -2.0 * PITCH - 0.26), 0.022, 0.04, _steel)


func _build_cams() -> void:
	for side in 2:
		var cam := Node3D.new()
		var way := 1.0 if side == 0 else -1.0
		cam.position = Vector3(way * 0.262, DECK + 0.545, 0.0)
		_pin(cam, Vector3.ZERO, 0.035, PITCH * 4.3, _steel)
		for i in 4:
			var lobe := ORDER.find(i) * 0.25 + (0.625 if side == 0 else 0.875)
			var turn := lobe * TAU
			var nose := Vector2(-sin(turn), -cos(turn))
			for step in 7:
				var k := step / 6.0
				_pin(
					cam,
					Vector3(nose.x * 0.055 * k, nose.y * 0.055 * k, _x_of(i)),
					lerpf(0.062, 0.026, k),
					0.075,
					_steel
				)
		for i in 5:
			_pin(cam, Vector3(0, 0, (i - 2.0) * PITCH), 0.05, 0.06, _bronze)
		_gear(cam, Vector3(0, 0, -2.0 * PITCH - 0.2), 0.2)
		add_child(cam)
		_cams.append(cam)


# Only the far half: the near one is what was cut away.
func _build_block() -> void:
	for i in 4:
		var liner := MeshInstance3D.new()
		liner.mesh = _shell(BORE * 0.5 + 0.004, BORE * 0.5 + 0.03, 0.62)
		liner.material_override = _forged
		liner.position = Vector3(0.0, DECK - 0.62, _x_of(i))
		add_child(liner)
	_box(self, Vector3(0.31, DECK - 0.31, 0), Vector3(0.1, 0.62, PITCH * 4.2), _block)
	for i in 5:
		_box(self, Vector3(0.14, DECK - 0.31, (i - 2.0) * PITCH), Vector3(0.3, 0.6, 0.035), _block)
	_box(self, Vector3(0.36, 0.2, 0), Vector3(0.06, 0.9, PITCH * 4.2), _block)
	_box(self, Vector3(0.3, DECK + 0.16, 0), Vector3(0.12, 0.26, PITCH * 4.2), _block)
	for i in 6:
		_pin_up(self, Vector3(0.24, DECK - 0.02, (i - 2.5) * PITCH * 0.8), 0.024, 0.12, _steel)


func _build_lights() -> void:
	for spec: Array in [
		[Vector3(-2.2, 2.7, -1.6), Color("dfe9ff"), 0.7],
		[Vector3(-1.6, 0.5, 2.6), Color("ff1f3d"), 2.4],
		[Vector3(-1.3, 1.7, -3.0), Color("2a6bff"), 3.6],
		[Vector3(-2.4, -0.6, 0.2), Color("7f9cff"), 0.8],
	]:
		var lamp := SpotLight3D.new()
		lamp.spot_range = 8.0
		lamp.spot_angle = 50.0
		lamp.light_color = spec[1]
		lamp.light_energy = spec[2]
		lamp.light_specular = 0.8
		add_child(lamp)
		var way := Vector3(0.0, 0.85, 0.0) - (spec[0] as Vector3)
		lamp.transform = Transform3D(Basis.looking_at(way), spec[0])


# --- Shapes. The crankshaft lies along Z.


func _pin(holder: Node3D, at: Vector3, radius: float, long: float, skin: Material) -> void:
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = long
	mesh.radial_segments = ROUND
	var node := _put(holder, mesh, at, skin)
	node.rotation.x = PI * 0.5


func _pin_up(holder: Node3D, at: Vector3, radius: float, long: float, skin: Material) -> void:
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = long
	mesh.radial_segments = 6
	_put(holder, mesh, at, skin)


func _ring(holder: Node3D, radius: float, tall: float, high: float, skin: Material) -> void:
	var mesh := CylinderMesh.new()
	mesh.top_radius = radius
	mesh.bottom_radius = radius
	mesh.height = tall
	mesh.radial_segments = ROUND
	_put(holder, mesh, Vector3(0, high, 0), skin)


func _box(holder: Node3D, at: Vector3, size: Vector3, skin: Material) -> void:
	var mesh := BoxMesh.new()
	mesh.size = size
	_put(holder, mesh, at, skin)


func _put(holder: Node3D, mesh: Mesh, at: Vector3, skin: Material) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.material_override = skin
	node.position = at
	holder.add_child(node)
	return node


func _lathe(holder: Node3D, outline: Array, skin: Material) -> void:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for i in outline.size() - 1:
		var a: Vector2 = outline[i]
		var b: Vector2 = outline[i + 1]
		var edge := (b - a).normalized()
		var out := Vector2(-edge.y, edge.x)
		if out.x < 0.0 and absf(out.x) > absf(out.y):
			pass
		for s in ROUND:
			var u := s * TAU / ROUND
			var v := (s + 1) * TAU / ROUND
			var spots := [[a, u], [b, u], [b, v], [a, u], [b, v], [a, v]]
			for spot: Array in spots:
				var p: Vector2 = spot[0]
				var turn: float = spot[1]
				tool.set_normal(Vector3(cos(turn) * out.x, out.y, sin(turn) * out.x))
				tool.add_vertex(Vector3(cos(turn) * p.x, p.y, sin(turn) * p.x))
	_put(holder, tool.commit(), Vector3.ZERO, skin)


# Half a tube, open towards the camera, which stands on the side of -X.
func _shell(inner: float, outer: float, high: float) -> ArrayMesh:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	for s in 24:
		var u := -PI * 0.5 + s * PI / 24.0
		var v := u + PI / 24.0
		for wall: Array in [[inner, -1.0], [outer, 1.0]]:
			var r: float = wall[0]
			for spot: Array in [[u, 0.0], [u, high], [v, high], [u, 0.0], [v, high], [v, 0.0]]:
				tool.set_normal(Vector3(cos(spot[0]), 0.0, sin(spot[0])) * float(wall[1]))
				tool.add_vertex(Vector3(cos(spot[0]) * r, spot[1], sin(spot[0]) * r))
		for spot: Array in [[inner, u], [outer, u], [outer, v], [inner, u], [outer, v], [inner, v]]:
			tool.set_normal(Vector3.UP)
			tool.add_vertex(
				Vector3(cos(spot[1]) * float(spot[0]), high, sin(spot[1]) * float(spot[0]))
			)
	return tool.commit()


func _slice(
	holder: Node3D, at: Vector3, radius: float, thick: float, way: float, skin: Material
) -> void:
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var half := deg_to_rad(66.0)
	for s in 20:
		var u := -half + s * half / 10.0
		var v := u + half / 10.0
		var a := Vector3(sin(u) * radius, cos(u) * radius * way, 0.0)
		var b := Vector3(sin(v) * radius, cos(v) * radius * way, 0.0)
		for side: float in [-1.0, 1.0]:
			var off := Vector3(0, 0, side * thick * 0.5)
			tool.set_normal(Vector3(0, 0, side))
			for p: Vector3 in [Vector3.ZERO, a, b]:
				tool.add_vertex(p + off)
		var deep := Vector3(0, 0, thick * 0.5)
		for p: Array in [[a, -1], [b, -1], [b, 1], [a, -1], [b, 1], [a, 1]]:
			tool.set_normal((p[0] as Vector3).normalized())
			tool.add_vertex((p[0] as Vector3) + deep * float(p[1]))
	_put(holder, tool.commit(), at, skin)


func _spring(holder: Node3D, radius: float, from: float, to: float, skin: Material) -> void:
	for i in 5:
		var mesh := TorusMesh.new()
		mesh.inner_radius = radius - 0.008
		mesh.outer_radius = radius + 0.008
		mesh.rings = 24
		mesh.ring_segments = 8
		var node := _put(holder, mesh, Vector3(0, lerpf(from, to, i / 4.0), 0), skin)
		node.rotation.x = 0.12


func _gear(holder: Node3D, at: Vector3, radius: float) -> void:
	_pin(holder, at, radius, 0.06, _forged)
	_pin(holder, at + Vector3(0, 0, -0.035), radius * 0.35, 0.04, _bronze)
	for i in 28:
		var node := Node3D.new()
		node.position = at
		node.rotation.z = i * TAU / 28.0
		holder.add_child(node)
		_box(node, Vector3(0, radius, 0), Vector3(0.02, 0.035, 0.06), _steel)


static func _metal(color: Color, rough: float) -> StandardMaterial3D:
	var skin := StandardMaterial3D.new()
	skin.albedo_color = color
	skin.roughness = rough
	skin.metallic = 0.55
	skin.cull_mode = BaseMaterial3D.CULL_DISABLED
	return skin
