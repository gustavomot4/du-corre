# Um módulo da grade por seta. Cada saída tem sua própria caixa de colisão contínua
# para o carro deslizar ao longo da barreira sem enganchar nas emendas.
extends Node3D

const MeshTools := preload("res://world/mesh_tools.gd")
const FENCE := preload("res://party/race_barrier.gdshader")
const PITCH := 1.68
const HEIGHT := 2.0


## center no asfalto, normal para a pista, width em metros, turn -1 / 0 / 1.
func build(gates: Array) -> void:
	var panel := _panel()
	for gate: Dictionary in gates:
		var width: float = gate["width"]
		var normal: Vector3 = gate["normal"]
		normal.y = 0.0
		normal = normal.normalized()
		var body := StaticBody3D.new()
		body.collision_layer = 1
		body.collision_mask = 2
		body.transform = Transform3D(
			Basis(Vector3.UP.cross(normal), Vector3.UP, normal), gate["center"]
		)
		var box := BoxShape3D.new()
		box.size = Vector3(width, HEIGHT + 0.3, 0.24)
		var wall := CollisionShape3D.new()
		wall.shape = box
		wall.position.y = (HEIGHT - 0.3) * 0.5
		body.add_child(wall)

		# Uma chamada de desenho por saída. Cada tela descarta as saídas fora da vista.
		var count := maxi(1, roundi(width / PITCH))
		var step := width / count
		var grid := MultiMesh.new()
		grid.transform_format = MultiMesh.TRANSFORM_3D
		grid.use_custom_data = true
		grid.mesh = panel
		grid.instance_count = count
		for i in count:
			var origin := Vector3((i + 0.5) * step - width * 0.5, 0.0, 0.0)
			var size := Vector3(step / PITCH, 1.0, 1.0)
			grid.set_instance_transform(i, Transform3D(Basis.from_scale(size), origin))
			grid.set_instance_custom_data(i, Color(gate["turn"], i, 0.0))
		var fence := MultiMeshInstance3D.new()
		fence.multimesh = grid
		fence.visibility_range_end = 320.0
		body.add_child(fence)
		add_child(body)


func _panel() -> ArrayMesh:
	var tool := MeshTools.begin()
	MeshTools.panel(tool, Vector3(0, 1.02, 0), Vector2(PITCH, 1.78), true)
	for y: float in [0.13, 1.91]:
		MeshTools.box(tool, Vector3(0, y, 0), Vector3(PITCH, 0.065, 0.075))
	# Dois meios montantes por módulo, com sapatas e abraçadeiras.
	for side: float in [-1.0, 1.0]:
		var edge := side * PITCH * 0.5
		var x := edge - side * 0.024
		MeshTools.box(tool, Vector3(x, 0.98, 0), Vector3(0.046, 2.04, 0.10))
		MeshTools.box(tool, Vector3(edge - side * 0.06, 0.04, 0), Vector3(0.12, 0.24, 0.30))
		for y: float in [0.27, 1.78, 1.96]:
			MeshTools.box(tool, Vector3(x, y, 0), Vector3(0.048, 0.05, 0.14))
	var material := ShaderMaterial.new()
	material.shader = FENCE
	var mesh := ArrayMesh.new()
	MeshTools.add(mesh, tool, material)
	return mesh
