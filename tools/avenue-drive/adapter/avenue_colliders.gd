# Builds Jolt StaticBody3D colliders matching Codex's procedural avenue (V02-V07)
# without altering any node inside art/lab/. Road grip follows the active rain
# state so wet, damp and dry asphalt feel distinct under the tyres (D-016).
extends RefCounted

const ROAD_GRIP := {"wet": 0.68, "damp": 0.82, "dry": 1.0}
const SIDEWALK_GRIP := {"wet": 0.64, "damp": 0.76, "dry": 0.88}
const SIDEWALK_ROUGHNESS := 0.22
const CROSS_GRADE := 0.015
const SLAB_THICKNESS := 1.0
const WALL_HEIGHT := 6.5

var road_body: StaticBody3D
var sidewalk_body: StaticBody3D
var patrol_shape: CollisionShape3D


func build(root: Node3D, lab: Node) -> void:
	road_body = _make_body(root, "RoadBody", float(ROAD_GRIP["wet"]), 0.0)
	_add_road_slabs(road_body, lab)

	sidewalk_body = _make_body(
		root, "SidewalkBody", float(SIDEWALK_GRIP["wet"]), SIDEWALK_ROUGHNESS
	)
	_add_sidewalks(sidewalk_body, lab)

	var wall_body := _make_body(root, "WallBody", 0.5, 0.0)
	_add_buildings_and_bounds(wall_body, lab)

	var prop_body := _make_body(root, "PropBody", 0.6, 0.0)
	_add_street_props(prop_body, lab)
	_add_parked_traffic(root, lab)


func apply_surface(condition: String) -> void:
	if road_body != null:
		road_body.set_meta("dc_grip", float(ROAD_GRIP.get(condition, 0.68)))
	if sidewalk_body != null:
		sidewalk_body.set_meta("dc_grip", float(SIDEWALK_GRIP.get(condition, 0.64)))


func set_patrol_enabled(enabled: bool) -> void:
	if patrol_shape != null:
		patrol_shape.disabled = not enabled


func _make_body(parent: Node3D, body_name: String, grip: float, roughness: float) -> StaticBody3D:
	var body := StaticBody3D.new()
	body.name = body_name
	body.set_meta("dc_grip", grip)
	if roughness > 0.0:
		body.set_meta("dc_roughness", roughness)
	parent.add_child(body)
	return body


func _add_road_slabs(body: StaticBody3D, lab: Node) -> void:
	# Main 14 m avenue roadway (x in -7..7, z in -220..20, top face at y = 0).
	_add_box(
		body, Vector3(14.0, SLAB_THICKNESS, 240.0), Vector3(0.0, -0.5 * SLAB_THICKNESS, -100.0)
	)

	var has_sidewalks := lab.get_node_or_null("Sidewalks") != null
	if not has_sidewalks:
		# V02 flat cross-street strip.
		for side in [-1.0, 1.0]:
			_add_box(
				body,
				Vector3(40.0, SLAB_THICKNESS, 12.0),
				Vector3(side * 27.0, -0.5 * SLAB_THICKNESS, -30.0)
			)
		return

	# V03-V07 cross-street throat (flat out to |x| = 14 m, 1.5 % downgrade to |x| = 47 m).
	var span := 33.0
	var slope_len := span * sqrt(1.0 + CROSS_GRADE * CROSS_GRADE)
	for side in [-1.0, 1.0]:
		_add_box(
			body,
			Vector3(2.0, SLAB_THICKNESS, 16.0),
			Vector3(side * 8.0, -0.5 * SLAB_THICKNESS, -30.0)
		)
		_add_box(
			body,
			Vector3(5.0, SLAB_THICKNESS, 12.0),
			Vector3(side * 11.5, -0.5 * SLAB_THICKNESS, -30.0)
		)
		var basis := Basis(Vector3.BACK, -side * atan(CROSS_GRADE))
		var top_center := Vector3(side * 30.5, -0.5 * CROSS_GRADE * span, -30.0)
		var center := top_center - basis.y * (0.5 * SLAB_THICKNESS)
		_add_box_xf(body, Vector3(slope_len, SLAB_THICKNESS, 12.0), Transform3D(basis, center))


func _add_sidewalks(body: StaticBody3D, lab: Node) -> void:
	var sidewalks := lab.get_node_or_null("Sidewalks") as MeshInstance3D
	if sidewalks != null and sidewalks.mesh != null:
		var shape := CollisionShape3D.new()
		shape.shape = sidewalks.mesh.create_trimesh_shape()
		body.add_child(shape)
		# Solid backing blocks under the 14 cm walk slab prevent high-speed wheel
		# rays from slipping beneath the thin trimesh behind the curb chamfer.
		for side in [-1.0, 1.0]:
			_add_box(body, Vector3(4.3, 0.62, 32.0), Vector3(side * 9.35, -0.175, -4.0))
			_add_box(body, Vector3(4.3, 0.62, 170.0), Vector3(side * 9.35, -0.175, -125.0))
		return

	# V02 fallback curb slabs.
	for side in [-1.0, 1.0]:
		_add_box(body, Vector3(4.0, 0.64, 36.0), Vector3(side * 9.0, -0.18, -6.0))
		_add_box(body, Vector3(4.0, 0.64, 174.0), Vector3(side * 9.0, -0.18, -123.0))


func _add_buildings_and_bounds(body: StaticBody3D, lab: Node) -> void:
	var lots: Variant = lab.get("lots")
	if lots is Array and not (lots as Array).is_empty():
		for entry in lots as Array:
			var lot: Array = entry
			_add_box(
				body,
				Vector3(float(lot[2]), WALL_HEIGHT, float(lot[3])),
				Vector3(float(lot[0]), 0.5 * WALL_HEIGHT, float(lot[1]))
			)
	else:
		for side in [-1.0, 1.0]:
			_add_box(body, Vector3(12.0, WALL_HEIGHT, 32.0), Vector3(side * 16.5, 3.25, -4.0))
			_add_box(body, Vector3(12.0, WALL_HEIGHT, 170.0), Vector3(side * 16.5, 3.25, -125.0))

	# Cross-street return walls (z = -20 and z = -40 along |x| in 10.5..47) and end barriers.
	for side in [-1.0, 1.0]:
		for z_wall in [-19.4, -40.6]:
			_add_box(body, Vector3(36.5, WALL_HEIGHT, 1.2), Vector3(side * 28.75, 2.5, z_wall))
		_add_box(body, Vector3(1.2, WALL_HEIGHT, 22.0), Vector3(side * 46.2, 2.0, -30.0))

	_add_box(body, Vector3(26.0, WALL_HEIGHT, 1.2), Vector3(0.0, 2.5, 16.5))
	_add_box(body, Vector3(26.0, WALL_HEIGHT, 1.2), Vector3(0.0, 2.5, -212.0))


func _add_street_props(body: StaticBody3D, lab: Node) -> void:
	if lab.has_method("pole_z"):
		for side in [-1, 1]:
			for idx in 10:
				var pz := float(lab.call("pole_z", side, idx))
				_add_cylinder(body, 0.16, 4.0, Vector3(side * 7.48, 2.0, pz))
	if lab.has_method("signal_offset"):
		var sig_x := float(lab.call("signal_offset"))
		for side in [-1.0, 1.0]:
			_add_cylinder(body, 0.14, 4.0, Vector3(side * sig_x, 2.0, -23.8))

	var switches: PackedStringArray = lab.get("switches")
	if not switches.has("no-trees") and lab.has_method("tree_origins"):
		for origin in lab.call("tree_origins") as Array:
			var pos := origin as Vector3
			_add_cylinder(body, 0.28, 3.2, Vector3(pos.x, 1.6, pos.z))

	# V06/V07 bus stop shelter back panel and bench on the left sidewalk.
	if lab.get("furniture") != null:
		_add_box(body, Vector3(0.95, 2.7, 4.64), Vector3(-8.28, 1.45, 8.55))


func _add_parked_traffic(root: Node3D, lab: Node) -> void:
	var centers: Variant = lab.get("traffic_centers")
	if not (centers is PackedVector2Array):
		return
	var traffic := centers as PackedVector2Array
	if traffic.is_empty():
		return
	var traffic_body := _make_body(root, "TrafficBody", 0.5, 0.0)
	for i in traffic.size():
		var c := traffic[i]
		# Index 3 (x > 5) is the patrol car parked across the right cross-street mouth.
		if c.x > 5.0:
			var patrol_body := _make_body(root, "PatrolBody", 0.5, 0.0)
			patrol_shape = _add_box(
				patrol_body, Vector3(3.74, 1.56, 1.66), Vector3(c.x + 0.095, 0.78, c.y)
			)
		else:
			_add_box(traffic_body, Vector3(1.66, 1.46, 3.74), Vector3(c.x, 0.73, c.y + 0.095))


func _add_box(body: StaticBody3D, size: Vector3, origin: Vector3) -> CollisionShape3D:
	return _add_box_xf(body, size, Transform3D(Basis.IDENTITY, origin))


func _add_box_xf(body: StaticBody3D, size: Vector3, xf: Transform3D) -> CollisionShape3D:
	var box := BoxShape3D.new()
	box.size = size
	var node := CollisionShape3D.new()
	node.shape = box
	node.transform = xf
	body.add_child(node)
	return node


func _add_cylinder(body: StaticBody3D, radius: float, height: float, origin: Vector3) -> void:
	var cyl := CylinderShape3D.new()
	cyl.radius = radius
	cyl.height = height
	var node := CollisionShape3D.new()
	node.shape = cyl
	node.position = origin
	body.add_child(node)
