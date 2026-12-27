# What only Avenida Paulista has, in the order of dc_world::PropKind: the black
# railing of the cycle track, the masts on it, the columns with the lights and the
# names of the streets, and the steel lamp posts of the sidewalks. Measured on
# photographs of 2015 to 2025; docs/mapa.md says which.
extends RefCounted

const MeshTools := preload("res://world/mesh_tools.gd")
const RAIL_LONG := 2.0
const RAIL_HIGH := 1.08
const MAST_HIGH := 15.6
## Where the light of the crown comes from: MAST_M in dc-world, lamps.rs.
const CROWN := 15.0
const COLUMN := Vector3(0.5, 7.6, 0.2)
## The name on it, from here up, m.
const NAME_FROM := 3.42
const NAME_LONG := 2.75
const NAME_HIGH := 0.46
## AVENUE_LIGHT_M and AVENUE_ARM_M in lamps.rs.
const LIGHT_HIGH := 7.4
const LIGHT_ARM := 1.0

var _glass: Material
var _lens: Material
var _column: Material
var _black := StandardMaterial3D.new()
var _steel := StandardMaterial3D.new()
var _concrete := StandardMaterial3D.new()


func _init(glass: Material, lens: Material, column: Material) -> void:
	_glass = glass
	_lens = lens
	_column = column
	_black.albedo_color = Color(0.022, 0.023, 0.025)
	_black.metallic = 0.3
	_black.roughness = 0.45
	_steel.albedo_color = Color(0.50, 0.52, 0.54)
	_steel.metallic = 0.75
	_steel.roughness = 0.38
	_concrete.albedo_color = Color(0.33, 0.325, 0.31)
	_concrete.roughness = 0.9


func all() -> Array[Mesh]:
	return [_railing(), _mast(), _name_column(), _light()]


# One post and the rails to the middle of the way to the next ones.
func _railing() -> Mesh:
	var tool := MeshTools.begin()
	MeshTools.box(
		tool, Vector3(0, RAIL_HIGH * 0.5 - 0.05, 0), Vector3(0.06, RAIL_HIGH + 0.06, 0.06)
	)
	for y: float in [0.16, 0.6]:
		MeshTools.box(tool, Vector3(0, y, 0), Vector3(RAIL_LONG, 0.035, 0.03))
	MeshTools.box(tool, Vector3(0, RAIL_HIGH, 0), Vector3(RAIL_LONG, 0.05, 0.06))
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, tool, _black)
	return mesh


# Two slender tubes joined by plates, four arms with a pair of lamps each on top
# and, half way, one low lamp for each way of the cycle track.
func _mast() -> Mesh:
	var steel := MeshTools.begin()
	var foot := MeshTools.begin()
	var lit := MeshTools.begin()
	MeshTools.box(foot, Vector3(0, 0.14, 0), Vector3(0.46, 0.4, 0.7))
	for side: float in [-1.0, 1.0]:
		var z := side * 0.16
		MeshTools.tube(steel, Vector3(0, 0.3, z), Vector3(0, MAST_HIGH, z), 0.075, 0.05, 8)
	for i in 9:
		MeshTools.box(steel, Vector3(0, 1.6 + i * 1.6, 0), Vector3(0.03, 0.22, 0.3))
	for i in 4:
		var way := Vector3.FORWARD.rotated(Vector3.UP, PI * 0.25 + i * PI * 0.5)
		var across := way.cross(Vector3.UP)
		var low := CROWN + 0.12
		MeshTools.tube(
			steel, Vector3(0, low + 0.2, 0), way * 1.15 + Vector3(0, low, 0), 0.035, 0.03, 6
		)
		for side: float in [-1.0, 1.0]:
			var head := way * 1.05 + across * side * 0.34 + Vector3(0, low, 0)
			MeshTools.box(steel, head, Vector3(0.44, 0.07, 0.44))
			MeshTools.box(lit, head - Vector3(0, 0.045, 0), Vector3(0.34, 0.02, 0.34))
	for side: float in [-1.0, 1.0]:
		var tip := Vector3(side * 0.75, 4.75, 0)
		MeshTools.tube(steel, Vector3(0, 4.6, 0), tip, 0.03, 0.025, 6)
		MeshTools.box(steel, tip, Vector3(0.42, 0.06, 0.18))
		MeshTools.box(lit, tip - Vector3(0, 0.04, 0), Vector3(0.34, 0.02, 0.12))
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, steel, _steel)
	MeshTools.add(mesh, foot, _concrete)
	MeshTools.add(mesh, lit, _glass)
	return mesh


# The traffic comes from -Z: the lenses look there, and the name is on both sides.
func _name_column() -> Mesh:
	var body := MeshTools.begin()
	var lenses := MeshTools.begin()
	MeshTools.box(body, Vector3(0, COLUMN.y * 0.5 - 0.1, 0), COLUMN + Vector3(0, 0.2, 0))
	for y: float in [2.72, 6.85]:
		var head := Vector3(0, y, -COLUMN.z * 0.5 - 0.11)
		MeshTools.box(body, head, Vector3(0.36, 1.06, 0.22))
		_upright(lenses, head + Vector3(0, 0, -0.112), Vector2(0.32, 0.98), false)
	var name_at := Vector3(0, NAME_FROM + NAME_LONG * 0.5, 0)
	for side: float in [-1.0, 1.0]:
		_name(body, name_at + Vector3(0, 0, side * (COLUMN.z * 0.5 + 0.003)), side > 0.0)
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, body, _column)
	MeshTools.add(mesh, lenses, _lens)
	return mesh


# A quad whose UV, 1 to 2, runs along x from the foot up and along y from the
# left to the right of who reads it with the head to the left.
func _name(tool: SurfaceTool, center: Vector3, back: bool) -> void:
	var way := Vector3.BACK if back else Vector3.FORWARD
	var across := Vector3.UP.cross(way)
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		# `corner` goes to the right and down, as seen from the front.
		tool.set_normal(way)
		tool.set_uv(Vector2(2.0 - corner.y, 1.0 + corner.x))
		var up := Vector3.UP * (0.5 - corner.y) * NAME_LONG
		tool.add_vertex(center + across * (corner.x - 0.5) * NAME_HIGH + up)


# An upright quad, UV from the top left as seen from the front.
func _upright(tool: SurfaceTool, center: Vector3, size: Vector2, back: bool) -> void:
	var way := Vector3.BACK if back else Vector3.FORWARD
	var across := Vector3.UP.cross(way)
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		tool.set_normal(way)
		tool.set_uv(corner)
		var up := Vector3.UP * (0.5 - corner.y) * size.y
		tool.add_vertex(center + across * (corner.x - 0.5) * size.x + up)


# A straight post with one flat lamp over the road and a smaller one behind.
func _light() -> Mesh:
	var post := MeshTools.begin()
	var lit := MeshTools.begin()
	MeshTools.tube(post, Vector3(0, -0.1, 0), Vector3(0, 0.12, 0), 0.15, 0.15, 10)
	MeshTools.tube(post, Vector3(0, 0.12, 0), Vector3(0, LIGHT_HIGH + 0.12, 0), 0.075, 0.055, 10)
	for head: Vector2 in [Vector2(-LIGHT_ARM, 0.7), Vector2(0.6, 0.5)]:
		var y := LIGHT_HIGH + 0.05
		MeshTools.box(post, Vector3(0, y + 0.03, head.x * 0.5), Vector3(0.05, 0.04, absf(head.x)))
		MeshTools.box(post, Vector3(0, y, head.x), Vector3(0.28, 0.06, head.y))
		MeshTools.box(lit, Vector3(0, y - 0.04, head.x), Vector3(0.22, 0.02, head.y - 0.12))
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, post, _steel)
	MeshTools.add(mesh, lit, _glass)
	return mesh
