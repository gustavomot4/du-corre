# Builds the light cars that fill the streets. Most are cars of the game, whose light
# meshes street_cars.gd brings. The van and the bus are drawn here, and so is whoever has
# no mesh, before the generators run. A body here is a skin stretched over cross-sections along
# the car; windows, lamps, seams and plates are drawn by traffic_car.gdshader,
# so each one costs little more than a thousand triangles. Whoever is next to the
# camera gets the body of traffic_car_near.gd, from the same measures. The sizes
# come from DcTraffic.kinds().
extends RefCounted

const Signs := preload("res://world/traffic_signs.gd")
const Stencil := preload("res://police/stencil.gd")
const Near := preload("res://world/traffic_car_near.gd")
const StreetCars := preload("res://world/street_cars.gd")
## What a triangle belongs to, in COLOR.a for the shader.
const BODY := 1.0
const CAP := 0.85
const WHEEL := 0.6
const INSIDE := 0.4
const SIGN := 0.2
const BAR := 0.1
const WHEEL_SIDES := 14

## The shape of the kinds that do not have one of their own name, and the `style` of the
## shader for those that are painted in their own way.
const SHAPED_AS := {
	"taxi": "minivan",
	"patrol": "minivan",
	"saideira": "pickup",
	"charrete": "sedan",
	"topazio": "sedan"
}
const STYLES := {"taxi": -1, "patrol": 5}

## Per kind: `skin` has [z, underside, belt, roof, width share] from the front
## to the rear bumper, where roof == belt means bonnet, boot or bed. `cabin` is
## where the windscreen starts, the roof starts and ends and the rear glass
## ends. `glass` is the height of the windscreen and of the rear glass.
const SHAPES := {
	"hatch":
	{
		"skin":
		[
			[-1.93, 0.36, 0.60, 0.60, 0.72],
			[-1.89, 0.26, 0.67, 0.67, 0.84],
			[-1.76, 0.20, 0.735, 0.735, 0.93],
			[-1.50, 0.18, 0.80, 0.80, 0.98],
			[-1.21, 0.18, 0.85, 0.85, 1.0],
			[-0.92, 0.18, 0.89, 0.89, 1.0],
			[-0.76, 0.18, 0.905, 0.905, 1.0],
			[-0.58, 0.18, 0.91, 1.035, 1.0],
			[-0.32, 0.18, 0.915, 1.205, 1.0],
			[-0.08, 0.18, 0.92, 1.335, 1.0],
			[0.06, 0.18, 0.92, 1.38, 1.0],
			[0.45, 0.18, 0.925, 1.42, 1.0],
			[0.90, 0.18, 0.93, 1.415, 1.0],
			[1.28, 0.18, 0.935, 1.375, 1.0],
			[1.42, 0.18, 0.94, 1.33, 0.995],
			[1.60, 0.19, 0.945, 1.17, 0.98],
			[1.74, 0.22, 0.945, 1.01, 0.95],
			[1.81, 0.28, 0.90, 0.92, 0.89],
			[1.85, 0.38, 0.84, 0.84, 0.78],
		],
		"cabin": Vector4(-0.76, 0.0, 1.40, 1.80),
		"posts": Vector4(0.32, 1.12, -0.66, 1.62),
		"glass": Vector4(0.95, 1.36, 1.01, 1.31),
		"tumble": 0.76,
		"head": Vector4(0.53, 0.585, 0.135, 0.062),
		"tail": Vector4(0.62, 0.79, 0.085, 0.11),
	},
	"sedan":
	{
		"skin":
		[
			[-2.08, 0.36, 0.60, 0.60, 0.72],
			[-2.04, 0.26, 0.67, 0.67, 0.84],
			[-1.90, 0.20, 0.73, 0.73, 0.93],
			[-1.60, 0.18, 0.79, 0.79, 0.98],
			[-1.28, 0.18, 0.83, 0.83, 1.0],
			[-0.95, 0.18, 0.865, 0.865, 1.0],
			[-0.78, 0.18, 0.88, 0.88, 1.0],
			[-0.60, 0.18, 0.89, 1.01, 1.0],
			[-0.34, 0.18, 0.895, 1.18, 1.0],
			[-0.08, 0.18, 0.90, 1.32, 1.0],
			[0.06, 0.18, 0.90, 1.36, 1.0],
			[0.42, 0.18, 0.905, 1.40, 1.0],
			[0.86, 0.18, 0.91, 1.385, 1.0],
			[1.06, 0.18, 0.915, 1.35, 1.0],
			[1.30, 0.18, 0.92, 1.18, 1.0],
			[1.52, 0.18, 0.925, 1.00, 0.995],
			[1.62, 0.18, 0.925, 0.93, 0.99],
			[1.86, 0.20, 0.92, 0.92, 0.97],
			[2.06, 0.25, 0.90, 0.90, 0.92],
			[2.15, 0.31, 0.86, 0.86, 0.85],
			[2.18, 0.40, 0.80, 0.80, 0.75],
		],
		"cabin": Vector4(-0.78, 0.0, 1.08, 1.60),
		"posts": Vector4(0.34, 1.12, -0.68, 1.30),
		"glass": Vector4(0.935, 1.335, 0.965, 1.33),
		"tumble": 0.76,
		"head": Vector4(0.56, 0.575, 0.145, 0.058),
		"tail": Vector4(0.59, 0.735, 0.145, 0.075),
	},
	"van":
	{
		"skin":
		[
			[-2.15, 0.40, 0.92, 0.92, 0.80],
			[-2.11, 0.30, 1.02, 1.02, 0.88],
			[-2.02, 0.23, 1.11, 1.11, 0.945],
			[-1.92, 0.20, 1.14, 1.24, 0.975],
			[-1.78, 0.20, 1.15, 1.50, 0.99],
			[-1.64, 0.20, 1.15, 1.72, 1.0],
			[-1.48, 0.20, 1.15, 1.83, 1.0],
			[-1.20, 0.20, 1.15, 1.89, 1.0],
			[-0.60, 0.20, 1.15, 1.92, 1.0],
			[0.40, 0.20, 1.15, 1.93, 1.0],
			[1.40, 0.20, 1.15, 1.92, 1.0],
			[1.90, 0.20, 1.15, 1.88, 0.995],
			[2.08, 0.24, 1.15, 1.82, 0.97],
			[2.17, 0.32, 1.15, 1.72, 0.93],
			[2.20, 0.40, 1.14, 1.62, 0.87],
		],
		"cabin": Vector4(-2.0, -1.56, 2.08, 2.2),
		"posts": Vector4(-0.62, 0.78, -1.62, 2.0),
		"glass": Vector4(1.17, 1.76, 1.18, 1.62),
		"tumble": 0.86,
		"head": Vector4(0.56, 0.74, 0.10, 0.10),
		"tail": Vector4(0.68, 0.86, 0.055, 0.14),
	},
	"pickup":
	{
		"skin":
		[
			[-2.14, 0.38, 0.62, 0.62, 0.73],
			[-2.10, 0.28, 0.70, 0.70, 0.85],
			[-1.96, 0.22, 0.765, 0.765, 0.93],
			[-1.68, 0.20, 0.83, 0.83, 0.98],
			[-1.36, 0.20, 0.875, 0.875, 1.0],
			[-1.05, 0.20, 0.91, 0.91, 1.0],
			[-0.88, 0.20, 0.93, 0.93, 1.0],
			[-0.70, 0.20, 0.935, 1.05, 1.0],
			[-0.44, 0.20, 0.94, 1.23, 1.0],
			[-0.20, 0.20, 0.945, 1.38, 1.0],
			[-0.06, 0.20, 0.95, 1.43, 1.0],
			[0.24, 0.20, 0.95, 1.475, 1.0],
			[0.56, 0.20, 0.95, 1.46, 1.0],
			[0.66, 0.20, 0.95, 1.40, 1.0],
			[0.76, 0.20, 0.95, 1.10, 1.0],
			[0.80, 0.20, 0.95, 0.95, 1.0],
			[1.36, 0.20, 0.95, 0.95, 1.0],
			[2.05, 0.22, 0.95, 0.95, 0.985],
			[2.20, 0.28, 0.94, 0.94, 0.94],
			[2.26, 0.40, 0.92, 0.92, 0.88],
		],
		"cabin": Vector4(-0.88, -0.12, 0.64, 0.82),
		"posts": Vector4(0.46, 9.0, -0.78, 0.60),
		"glass": Vector4(0.985, 1.41, 1.0, 1.38),
		"tumble": 0.77,
		"head": Vector4(0.56, 0.605, 0.14, 0.062),
		"tail": Vector4(0.71, 0.76, 0.05, 0.12),
	},
	"bus":
	{
		"skin":
		[
			[-5.525, 0.46, 1.22, 2.90, 0.90],
			[-5.49, 0.38, 1.22, 2.98, 0.945],
			[-5.40, 0.33, 1.22, 3.05, 0.98],
			[-5.20, 0.30, 1.22, 3.10, 1.0],
			[-2.98, 0.30, 1.22, 3.14, 1.0],
			[0.0, 0.30, 1.22, 3.15, 1.0],
			[2.98, 0.30, 1.22, 3.14, 1.0],
			[5.90, 0.30, 1.22, 3.10, 1.0],
			[6.08, 0.35, 1.22, 3.04, 0.98],
			[6.15, 0.42, 1.22, 2.97, 0.945],
			[6.175, 0.50, 1.22, 2.90, 0.90],
		],
		"cabin": Vector4(-5.6, -5.5, 6.1, 6.2),
		"posts": Vector4(0.0, 9.0, -5.3, 5.7),
		"glass": Vector4(1.05, 2.46, 1.55, 2.35),
		"tumble": 0.965,
		"head": Vector4(0.86, 0.66, 0.15, 0.085),
		"tail": Vector4(0.98, 0.95, 0.07, 0.24),
	},
	# Measured on the car of the police (art/cars/coachwork/giro.cjs).
	"minivan":
	{
		"skin":
		[
			[-2.185, 0.36, 0.66, 0.66, 0.80],
			[-2.16, 0.27, 0.76, 0.76, 0.88],
			[-2.10, 0.21, 0.865, 0.865, 0.93],
			[-1.98, 0.19, 0.94, 0.94, 0.965],
			[-1.80, 0.18, 0.985, 0.985, 0.985],
			[-1.50, 0.18, 1.045, 1.045, 1.0],
			[-1.26, 0.18, 1.085, 1.085, 1.0],
			[-1.15, 0.18, 1.09, 1.11, 1.0],
			[-0.95, 0.18, 1.085, 1.265, 1.0],
			[-0.70, 0.18, 1.085, 1.40, 1.0],
			[-0.45, 0.18, 1.09, 1.52, 1.0],
			[-0.28, 0.18, 1.095, 1.575, 1.0],
			[0.10, 0.18, 1.105, 1.63, 1.0],
			[0.60, 0.18, 1.12, 1.645, 1.0],
			[1.20, 0.18, 1.145, 1.64, 1.0],
			[1.65, 0.18, 1.165, 1.625, 0.995],
			[1.84, 0.19, 1.17, 1.59, 0.985],
			[1.94, 0.20, 1.17, 1.46, 0.975],
			[2.00, 0.21, 1.165, 1.32, 0.965],
			[2.06, 0.23, 1.14, 1.17, 0.95],
			[2.12, 0.28, 1.00, 1.00, 0.92],
			[2.17, 0.38, 0.72, 0.72, 0.86],
		],
		"cabin": Vector4(-1.16, -0.30, 1.86, 2.06),
		"posts": Vector4(0.24, 1.14, -0.94, 1.74),
		"glass": Vector4(1.18, 1.53, 1.20, 1.54),
		"tumble": 0.76,
		"head": Vector4(0.67, 0.87, 0.135, 0.075),
		"tail": Vector4(0.74, 0.93, 0.075, 0.14),
	},
}

var _materials: Dictionary[String, ShaderMaterial] = {}
var _models := StreetCars.new()
var _ground := ShaderMaterial.new()


## One mesh for each kind, in the order of `DcTraffic.kinds()`; `near` are the
## ones seen from a few metres away and `far` the ones down the street.
func all(kinds: Array, near := false, far := false) -> Array[Mesh]:
	var step := StreetCars.NEAR if near else (StreetCars.FAR if far else StreetCars.MID)
	var out: Array[Mesh] = []
	for kind: Dictionary in kinds:
		var mesh := _models.mesh(kind, step)
		if mesh != null:
			_materials[kind["name"]] = _models.material(kind)
		out.append(mesh if mesh != null else _car(kind, near))
	return out


func set_look(dark: float, wet: float) -> void:
	for material: ShaderMaterial in _materials.values():
		material.set_shader_parameter("night", dark)
		material.set_shader_parameter("wet", wet)
	_ground.set_shader_parameter("night", dark)
	_ground.set_shader_parameter("wet", wet)


## Where the player's car keeps the headlights behind it off the road.
func pass_player(car: Transform3D) -> void:
	_ground.set_shader_parameter("player", Vector2(car.origin.x, car.origin.z))
	var way := Vector2(-car.basis.z.x, -car.basis.z.z).normalized()
	_ground.set_shader_parameter("player_way", way)


func set_signs(texture: Texture2D) -> void:
	for material: ShaderMaterial in _materials.values():
		material.set_shader_parameter("signs", texture)


## The shadow under a car of 1 × 1 m, the pool of its headlights and what a wet
## road gives back of its lamps; traffic_ground.gdshader puts them in place.
func ground() -> Mesh:
	_ground.shader = preload("res://world/traffic_ground.gdshader")
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	# COLOR.r says which: 0 shadow, 0.25 pool, 0.5 headlights and 0.75 tail
	# lamps; COLOR.g is the side of the car. A lamp has a streak on the road and,
	# with COLOR.b, the glare around it.
	_sheet(tool, Color(0.0, 0.5, 0))
	_sheet(tool, Color(0.25, 0.5, 0))
	for side: float in [0.0, 1.0]:
		for lamp: float in [0.5, 0.75]:
			_sheet(tool, Color(lamp, side, 0))
			_sheet(tool, Color(lamp, side, 1))
	tool.set_material(_ground)
	return tool.commit()


func _sheet(tool: SurfaceTool, tint: Color) -> void:
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		tool.set_color(tint)
		tool.set_uv(corner)
		tool.set_normal(Vector3.UP)
		tool.add_vertex(Vector3(corner.x - 0.5, 0.0, corner.y - 0.5))


static func _shape_of(label: String) -> String:
	return label if SHAPES.has(label) else SHAPED_AS.get(label, "hatch")


func _car(kind: Dictionary, near: bool) -> Mesh:
	var label: String = kind["name"]
	var shape: Dictionary = SHAPES[_shape_of(label)]
	var half: float = kind["half_width"]
	var axle: float = kind["axles"] * 0.5
	var big := label == "bus"
	var radius := 0.48 if big else (0.31 if _shape_of(label) in ["van", "minivan"] else 0.29)
	var tool := SurfaceTool.new()
	tool.begin(Mesh.PRIMITIVE_TRIANGLES)
	var front: float = shape["skin"][0][0]
	var rear: float = shape["skin"][-1][0]
	var cut := radius + (0.07 if big else 0.045)
	var fine := Near.new(tool, shape, half, big) if near else null
	if near:
		fine.skin()
	else:
		_plain_skin(tool, shape, half, big)
	_inside(tool, half * 0.66, front + 0.2, rear - 0.2, shape["skin"][4][2] - 0.14)
	for z: float in [-axle, axle]:
		for side: float in [-1.0, 1.0]:
			if near:
				fine.wheel(side, z, radius, z < 0.0)
			else:
				_wheel(tool, side, half, z, radius, z < 0.0)
		if near:
			fine.arch(z, radius, cut)
	if big:
		# Air conditioning on the roof.
		_block(tool, Vector3(0, 3.2, 1.2), Vector3(1.7, 0.2, 2.6), BODY)
	else:
		for side: float in [-1.0, 1.0]:
			var stalk: float = shape["cabin"].x + 0.26
			var high: float = shape["glass"].x + 0.06
			var place := Vector3(side * (half + 0.06), high, stalk)
			if near:
				fine.mirror(place, Vector3(0.18, 0.125, 0.10))
			else:
				_block(tool, place, Vector3(0.17, 0.12, 0.08), Near.MIRROR)
	if label == "taxi":
		_block(tool, Vector3(0, 1.72, 0.30), Vector3(0.62, 0.15, 0.16), SIGN)
	if label == "patrol":
		_block(tool, Vector3(0, 1.695, 0.10), Vector3(1.16, 0.035, 0.26), INSIDE)
		_block(tool, Vector3(0, 1.755, 0.10), Vector3(1.16, 0.085, 0.23), BAR)
	tool.index()
	tool.set_material(
		_paint(label, shape, half, Vector4(front, rear, -axle, axle), Vector2(radius, cut))
	)
	return tool.commit()


# Both bodies of a kind wear the same.
func _paint(
	label: String, shape: Dictionary, half: float, ends: Vector4, arch: Vector2
) -> ShaderMaterial:
	if _materials.has(label):
		return _materials[label]
	var material := ShaderMaterial.new()
	material.shader = preload("res://world/traffic_car.gdshader")
	material.set_shader_parameter("ends", ends)
	material.set_shader_parameter("arch", arch)
	material.set_shader_parameter("half_width", half)
	material.set_shader_parameter("style", STYLES.get(label, SHAPES.keys().find(_shape_of(label))))
	if label == "patrol":
		material.set_shader_parameter("stencil", Stencil.texture())
		material.set_shader_parameter("livery_fit", Stencil.MINIVAN_FIT)
	for key: String in ["cabin", "posts", "glass", "head", "tail"]:
		material.set_shader_parameter(key, shape[key])
	_materials[label] = material
	return material


func _plain_skin(tool: SurfaceTool, shape: Dictionary, half: float, big: bool) -> void:
	var sections: Array[PackedVector3Array] = []
	var marks: Array[PackedVector3Array] = []
	for station: Array in shape["skin"]:
		var ring := PackedVector3Array()
		var mark := PackedVector3Array()
		# The lower edge runs straight across the ends, as in the near one.
		var level := station.duplicate()
		level[1] = minf(level[1], (0.30 if big else 0.18) + 0.09)
		_section(level, half, shape["tumble"], big, ring, mark)
		sections.append(ring)
		marks.append(mark)
	_skin(tool, sections, marks)
	_cap(tool, sections[0], marks[0], -1.0)
	_cap(tool, sections[-1], marks[-1], 1.0)


# One cross-section, from the right sill over the roof to the left one. `mark`
# gets (place around the section, height above the belt, height of the cabin).
func _section(
	station: Array,
	half: float,
	tumble: float,
	square: bool,
	ring: PackedVector3Array,
	mark: PackedVector3Array
) -> void:
	var low: float = station[1]
	var belt: float = station[2]
	var tall: float = station[3] - belt
	var wide: float = half * station[4]
	var z: float = station[0]
	var foot := 0.97 if square else 0.90
	var waist := 0.995 if square else 0.945
	var side: Array[Vector3] = [
		Vector3(foot * wide, low, -1.0),
		Vector3(lerpf(foot, 1.0, 0.6) * wide, low + 0.06, -0.9),
		Vector3(0.995 * wide, lerpf(low, belt, 0.32), -0.7),
		Vector3(wide, lerpf(low, belt, 0.55), -0.45),
		Vector3(lerpf(waist, 1.0, 0.75) * wide, lerpf(low, belt, 0.82), -0.2),
		Vector3(lerpf(waist, 1.0, 0.3) * wide, lerpf(low, belt, 0.95), -0.05),
		Vector3(waist * wide, belt, 0.0),
		Vector3((waist - 0.012) * wide, belt + 0.008, 0.02),
		Vector3(lerpf(waist, tumble, 0.42) * wide, belt + tall * 0.5, 0.5),
		Vector3(tumble * wide, belt + tall * 0.90, 1.0),
		Vector3((tumble - 0.06) * wide, belt + tall * 0.975, 1.12),
		Vector3(0.40 * wide, belt + tall + 0.012, 1.5),
	]
	for point in side:
		ring.append(Vector3(point.x, point.y, z))
		mark.append(Vector3(point.z, point.y - belt, tall))
	ring.append(Vector3(0, belt + tall + 0.022, z))
	mark.append(Vector3(2.0, tall, tall))
	for i in range(side.size() - 1, -1, -1):
		ring.append(Vector3(-side[i].x, side[i].y, z))
		mark.append(Vector3(side[i].z, side[i].y - belt, tall))


func _skin(
	tool: SurfaceTool, sections: Array[PackedVector3Array], marks: Array[PackedVector3Array]
) -> void:
	var count := sections[0].size()
	var normals: Array[PackedVector3Array] = []
	for i in sections.size():
		var row := PackedVector3Array()
		var before := sections[maxi(i - 1, 0)]
		var after := sections[mini(i + 1, sections.size() - 1)]
		for j in count:
			var along := after[j] - before[j]
			var around := sections[i][mini(j + 1, count - 1)] - sections[i][maxi(j - 1, 0)]
			row.append(around.cross(along).normalized())
		normals.append(row)
	for i in sections.size() - 1:
		for j in count - 1:
			for step: Vector2i in [
				Vector2i(0, 0),
				Vector2i(1, 0),
				Vector2i(1, 1),
				Vector2i(0, 0),
				Vector2i(1, 1),
				Vector2i(0, 1)
			]:
				var a := i + step.x
				var b := j + step.y
				_put(tool, sections[a][b], normals[a][b], marks[a][b], BODY)


# The flat of a bumper, between the two halves of the last section.
func _cap(
	tool: SurfaceTool, ring: PackedVector3Array, mark: PackedVector3Array, way: float
) -> void:
	var last := ring.size() - 1
	var normal := Vector3(0, 0, way)
	for j in last / 2:
		var corners := [j, last - j, last - j - 1, j, last - j - 1, j + 1]
		if way < 0.0:
			corners.reverse()
		for c: int in corners:
			_put(tool, ring[c], normal, mark[c], CAP)


# What is seen through the wheel arches: nothing but dark.
func _inside(tool: SurfaceTool, half: float, front: float, rear: float, top: float) -> void:
	var center := Vector3(0, (0.2 + top) * 0.5, (front + rear) * 0.5)
	_block(tool, center, Vector3(half * 2.0, top - 0.2, rear - front), INSIDE)


func _wheel(
	tool: SurfaceTool, side: float, half: float, z: float, radius: float, steers: bool
) -> void:
	var out := side * (half - 0.03)
	var deep := side * (half - 0.03 - (0.3 if half > 1.0 else 0.19))
	var hub := Vector3(deep, radius, z)
	var mark := Vector3(radius, z, 1.0 if steers else 0.0)
	for i in WHEEL_SIDES:
		var a := TAU * i / WHEEL_SIDES
		var b := TAU * (i + 1) / WHEEL_SIDES
		var p := Vector3(0, sin(a), cos(a))
		var q := Vector3(0, sin(b), cos(b))
		var outer := [
			Vector3(out, radius, z),
			Vector3(out, radius, z) + p * radius,
			Vector3(out, radius, z) + q * radius
		]
		var tread := [
			hub + p * radius, outer[1], outer[2], hub + p * radius, outer[2], hub + q * radius
		]
		if side < 0.0:
			tread.reverse()
			outer.reverse()
		for v: Vector3 in outer:
			_put(tool, v, Vector3(side, 0, 0), mark, WHEEL)
		for v: Vector3 in tread:
			var normal := Vector3(0, v.y - radius, v.z - z).normalized()
			_put(tool, v, normal, mark, WHEEL)


func _block(tool: SurfaceTool, center: Vector3, size: Vector3, part: float) -> void:
	for axis in 3:
		for way: float in [-1.0, 1.0]:
			var n := Vector3.ZERO
			n[axis] = way
			var u := Vector3.ZERO
			u[(axis + 1) % 3] = 1.0
			var v := n.cross(u)
			for corner: Vector2 in [
				Vector2(-1, -1),
				Vector2(1, 1),
				Vector2(1, -1),
				Vector2(-1, -1),
				Vector2(-1, 1),
				Vector2(1, 1)
			]:
				var at := center + (n + u * corner.x + v * corner.y) * size * 0.5
				_put(tool, at, n, Vector3(-1, corner.x, corner.y), part)


func _put(tool: SurfaceTool, at: Vector3, normal: Vector3, mark: Vector3, part: float) -> void:
	tool.set_color(Color(1, 1, 1, part))
	tool.set_uv(Vector2(mark.x, 0.0))
	tool.set_uv2(Vector2(mark.y, mark.z))
	tool.set_normal(normal)
	tool.add_vertex(at)
