# The cars of the game as the traffic draws them: one mesh of a few thousand triangles for
# each distance, made with the car itself by art/cars/coachwork/street.cjs. Paint, lamps,
# glass, dents and the turn of the wheels are up to street_car.gdshader. A car without its
# file gives nothing, and traffic_cars.gd draws a plain one.
extends RefCounted

const Models := preload("res://cars/models.gd")
const Stencil := preload("res://police/stencil.gd")
const SHADER := preload("res://world/street_car.gdshader")
## The meshes in a file, from the closest to the furthest.
const NEAR := "Near"
const MID := "Mid"
const FAR := "Far"
## What a kind is to the shader: a taxi, a car with a bed or a patrol.
const STYLES := {"taxi": -1, "saideira": 3, "patrol": 5}
## Continues KINDS, in street.cjs.
const DARK := 13.0
const SIGN := 14.0
const BAR := 15.0
## What stands on the roof of some: [middle, size, what it is].
const ON_ROOF := {
	"taxi": [[Vector3(0, 1.715, 0.25), Vector3(0.62, 0.15, 0.16), SIGN]],
	"patrol":
	[
		[Vector3(0, 1.690, 0.10), Vector3(1.16, 0.05, 0.26), DARK],
		[Vector3(0, 1.758, 0.10), Vector3(1.16, 0.085, 0.23), BAR]
	],
}

var _materials: Dictionary[String, ShaderMaterial] = {}
# By model: its scene, or null without a file.
var _files := {}


## The mesh of a kind of `DcTraffic.kinds()` for one of the distances, or null.
func mesh(kind: Dictionary, step: String) -> Mesh:
	var file := _file(kind["model"])
	if file == null:
		return null
	var arrays := (file.get_node(step) as MeshInstance3D).mesh.surface_get_arrays(0)
	var tints: PackedColorArray = arrays[Mesh.ARRAY_COLOR]
	var stuff := PackedByteArray()
	stuff.resize(tints.size() * 4)
	for i in tints.size():
		stuff.encode_u32(i * 4, tints[i].to_abgr32())
	for box: Array in ON_ROOF.get(kind["name"], []):
		_add_box(arrays, stuff, box[0], box[1], box[2])
	# The instance colour would come out multiplied by this one.
	arrays[Mesh.ARRAY_COLOR] = null
	arrays[Mesh.ARRAY_TANGENT] = null
	arrays[Mesh.ARRAY_CUSTOM0] = stuff
	var out := ArrayMesh.new()
	var format := Mesh.ARRAY_CUSTOM_RGBA8_UNORM << Mesh.ARRAY_FORMAT_CUSTOM0_SHIFT
	out.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays, [], {}, format)
	out.surface_set_material(0, material(kind))
	return out


## Every distance of a kind wears the same.
func material(kind: Dictionary) -> ShaderMaterial:
	var label: String = kind["name"]
	if _materials.has(label):
		return _materials[label]
	var told := Models.measures(_file(kind["model"]))
	var seats: Vector4 = Models.vector(told["seats"])
	var window: Vector4 = Models.vector(told["window"])
	var axle: float = kind["axles"] * 0.5
	var out := ShaderMaterial.new()
	out.shader = SHADER
	out.set_shader_parameter("style", STYLES.get(label, 0))
	out.set_shader_parameter("half_width", kind["half_width"])
	out.set_shader_parameter(
		"ends", Vector4(-axle - kind["nose"], kind["tail"] - axle, -axle, axle)
	)
	out.set_shader_parameter("plates", Models.vector(told["plates"]))
	# The cabin as the shader looks into it: where the front seats are, how high the heads
	# and from where to where the glass goes.
	out.set_shader_parameter("posts", Vector4(seats.x - 0.1, 0, 0, 0))
	out.set_shader_parameter("glass", Vector4(seats.w - 0.2, window.y, 0, 0))
	out.set_shader_parameter("cabin", Vector4(window.z - 0.3, 0, 0, window.w + 0.3))
	if label == "patrol":
		out.set_shader_parameter("stencil", Stencil.texture())
		out.set_shader_parameter("livery_fit", Stencil.MINIVAN_FIT)
	_materials[label] = out
	return out


func _file(model: String) -> Node3D:
	if model.is_empty():
		return null
	if not _files.has(model):
		var scene := Models.bring(Models.paths(model, "street"), false)
		_files[model] = scene
	return (_files[model] as Node).get_node("Street") if _files[model] != null else null


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE:
		for scene: Variant in _files.values():
			if scene != null:
				(scene as Node).free()


func _add_box(
	arrays: Array, stuff: PackedByteArray, middle: Vector3, size: Vector3, what: float
) -> void:
	var places: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
	var normals: PackedVector3Array = arrays[Mesh.ARRAY_NORMAL]
	var uv: PackedVector2Array = arrays[Mesh.ARRAY_TEX_UV]
	var uv2: PackedVector2Array = arrays[Mesh.ARRAY_TEX_UV2]
	var indices: PackedInt32Array = arrays[Mesh.ARRAY_INDEX]
	for axis in 3:
		for way: float in [-1.0, 1.0]:
			var n := Vector3.ZERO
			n[axis] = way
			var u := Vector3.ZERO
			u[(axis + 1) % 3] = 1.0
			var v := n.cross(u)
			var first := places.size()
			for corner: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(1, 1), Vector2(-1, 1)]:
				var at := (n + u * corner.x + v * corner.y) * size * 0.5
				places.append(middle + at)
				normals.append(n)
				uv.append(Vector2(what, 0))
				uv2.append(Vector2.ZERO)
				# Where it is on the face, read from left to right by who looks at it.
				var face := Vector2(at.x * way, at.y) / Vector2(size.x, size.y) + Vector2(0.5, 0.5)
				var tone := Color(sqrt(face.x), sqrt(face.y), 0.0, 0.9)
				stuff.append_array(PackedByteArray([tone.r8, tone.g8, tone.b8, tone.a8]))
			for step: int in [0, 2, 1, 0, 3, 2]:
				indices.append(first + step)
	arrays[Mesh.ARRAY_VERTEX] = places
	arrays[Mesh.ARRAY_NORMAL] = normals
	arrays[Mesh.ARRAY_TEX_UV] = uv
	arrays[Mesh.ARRAY_TEX_UV2] = uv2
	arrays[Mesh.ARRAY_INDEX] = indices
