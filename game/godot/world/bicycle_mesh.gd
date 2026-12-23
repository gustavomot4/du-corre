# Builds the bicycle of whoever rides along the avenue: one mesh facing -Z, with
# its paint and what turns in COLOR, as bicycle.gdshader reads it. The saddle and
# the crank are where people.gdshader puts the hips and the feet.
extends RefCounted

const MeshTools := preload("res://world/mesh_tools.gd")
const FRONT := Vector3(0, 0.335, -0.55)
const REAR := Vector3(0, 0.335, 0.48)
const CRANK := Vector3(0, 0.29, 0.03)
const PAINT := Color(1, 0, 0, 0)
const RUBBER := Color(0.02, 0.02, 0.022, 0)
const STEEL := Color(0.35, 0.36, 0.37, 0)
const HEADLAMP := Color(1, 1, 1, 0)
const TAIL_LAMP := Color(1, 0, 1, 0)

var material := ShaderMaterial.new()


func _init() -> void:
	material.shader = preload("res://world/bicycle.gdshader")


func set_look(dark: float) -> void:
	material.set_shader_parameter("night", dark)


func build() -> Mesh:
	var tool := MeshTools.begin()
	_wheel(tool, FRONT, 1.0 / 3.0)
	_wheel(tool, REAR, 2.0 / 3.0)
	var seat := Vector3(0, 0.80, 0.165)
	var head := Vector3(0, 0.84, -0.37)
	var throat := Vector3(0, 0.68, -0.405)
	tool.set_color(PAINT)
	for bar: Array in [
		[CRANK, seat, 0.017],
		[seat, head, 0.017],
		[CRANK, throat, 0.021],
		[throat, head + Vector3(0, 0.06, 0), 0.02],
	]:
		MeshTools.tube(tool, bar[0], bar[1], bar[2], bar[2], 6)
	for side: float in [-0.05, 0.05]:
		var aside := Vector3(side, 0, 0)
		MeshTools.tube(tool, CRANK, REAR + aside, 0.011, 0.009, 5)
		MeshTools.tube(tool, seat - Vector3(0, 0.03, 0), REAR + aside, 0.009, 0.009, 5)
		MeshTools.tube(tool, throat, FRONT + aside, 0.014, 0.009, 5)
	tool.set_color(STEEL)
	MeshTools.tube(tool, seat, Vector3(0, 0.90, 0.195), 0.013, 0.013, 5)
	MeshTools.tube(tool, head, Vector3(0, 1.0, -0.40), 0.014, 0.014, 5)
	MeshTools.tube(tool, Vector3(-0.28, 1.0, -0.43), Vector3(0.28, 1.0, -0.43), 0.012, 0.012, 5)
	tool.set_color(RUBBER)
	for side: float in [-1.0, 1.0]:
		var grip := Vector3(side * 0.28, 1.0, -0.43)
		MeshTools.tube(tool, grip, grip - Vector3(side * 0.11, 0, 0), 0.018, 0.018, 6)
	MeshTools.box(tool, Vector3(0, 0.915, 0.215), Vector3(0.15, 0.05, 0.16))
	MeshTools.box(tool, Vector3(0, 0.918, 0.10), Vector3(0.06, 0.04, 0.14))
	tool.set_color(HEADLAMP)
	MeshTools.box(tool, Vector3(0, 0.965, -0.47), Vector3(0.05, 0.05, 0.03))
	tool.set_color(TAIL_LAMP)
	MeshTools.box(tool, Vector3(0, 0.83, 0.225), Vector3(0.05, 0.05, 0.03))
	_pedals(tool)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, tool, material)
	return mesh


func _wheel(tool: SurfaceTool, hub: Vector3, part: float) -> void:
	const SIDES := 20
	const RADIUS := 0.318
	tool.set_color(Color(RUBBER, part))
	for i in SIDES:
		var a := TAU * i / SIDES
		var b := TAU * (i + 1) / SIDES
		MeshTools.tube(
			tool,
			hub + Vector3(0, cos(a), sin(a)) * RADIUS,
			hub + Vector3(0, cos(b), sin(b)) * RADIUS,
			0.018,
			0.018,
			5
		)
	tool.set_color(Color(STEEL, part))
	for i in 7:
		var a := TAU * i / 7.0
		var out := Vector3(0, cos(a), sin(a)) * 0.305
		MeshTools.tube(tool, hub, hub + out, 0.004, 0.003, 3)


# The left one is down when the crank has not turned yet, as in pedal_pose.
func _pedals(tool: SurfaceTool) -> void:
	tool.set_color(Color(STEEL, 1.0))
	for side: float in [-1.0, 1.0]:
		var root := CRANK + Vector3(side * 0.07, 0, 0)
		var end := root + Vector3(side * 0.01, -side * 0.17, 0)
		MeshTools.tube(tool, root, end, 0.011, 0.009, 5)
		MeshTools.box(tool, end + Vector3(side * 0.05, 0, 0), Vector3(0.09, 0.02, 0.07))
	MeshTools.tube(tool, CRANK - Vector3(0.03, 0, 0), CRANK + Vector3(0.05, 0, 0), 0.085, 0.085, 10)
