# The place to stop at, standing in the street.
extends Node3D

const SHADER := preload("res://career/job_marker.gdshader")
const RADIUS := 4.2
const RING_HIGH := 1.5
const BEAM_HIGH := 46.0
const BEAM_RADIUS := 0.55
## Under the road by this much, since streets are not flat.
const SUNK := 0.35

var _materials: Array[ShaderMaterial] = []


func _ready() -> void:
	_add(RADIUS, RING_HIGH, 0.0)
	_add(BEAM_RADIUS, BEAM_HIGH, 1.0)
	visible = false


## `night` dims it, or it would drown everything around.
func show_at(place: Transform3D, color: Color, night: bool) -> void:
	global_transform = place
	reset_physics_interpolation()
	for material in _materials:
		material.set_shader_parameter("color", color)
		material.set_shader_parameter("power", 0.75 if night else 1.5)
	set_done(0.0)
	visible = true


func set_done(share: float) -> void:
	_materials[0].set_shader_parameter("done", share)


func _add(radius: float, high: float, beam: float) -> void:
	var tube := CylinderMesh.new()
	tube.top_radius = radius
	tube.bottom_radius = radius
	tube.height = high + SUNK
	tube.radial_segments = 48
	tube.cap_top = false
	tube.cap_bottom = false
	var material := ShaderMaterial.new()
	material.shader = SHADER
	material.set_shader_parameter("beam", beam)
	tube.material = material
	_materials.append(material)
	var piece := MeshInstance3D.new()
	piece.mesh = tube
	piece.position.y = high * 0.5 - SUNK * 0.5
	piece.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(piece)
