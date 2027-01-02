extends Node3D

const Courses := preload("res://party/courses.gd")
const Barriers := preload("res://party/race_barriers.gd")
const ROOT := "res://../../generated/world"
var curve := Curve3D.new()
var gates: Array[Dictionary] = []
var _route := PackedVector3Array()


static func catalog() -> Array[Dictionary]:
	var root := ProjectSettings.globalize_path(ROOT)
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("map="):
			root = arg.trim_prefix("map=").simplify_path()
			if FileAccess.file_exists(root.path_join("world.toml")):
				root = root.get_base_dir()
	var result: Array[Dictionary] = []
	var graphs := {}
	for spec: Dictionary in Courses.COURSES:
		var folder := root.path_join(spec.area)
		var file := folder.path_join("streets.bin")
		if (
			not FileAccess.file_exists(file)
			or not FileAccess.file_exists(folder.path_join("world.toml"))
		):
			continue
		if not graphs.has(folder):
			var streets := ClassDB.instantiate(&"DcUrbanCourse") as RefCounted
			if streets == null or not streets.call("open", FileAccess.get_file_as_bytes(file)):
				continue
			graphs[folder] = streets
		var corners := PackedVector2Array()
		for i in range(0, spec.corners.size(), 2):
			corners.append(Vector2(spec.corners[i], spec.corners[i + 1]))
		var course: Dictionary = graphs[folder].call("trace", corners)
		if course.is_empty():
			continue
		var points: PackedVector3Array = course.points
		var line := 0
		var meters := 0.0
		for i in points.size() - 1:
			meters += points[i].distance_to(points[i + 1])
			if Vector2(points[i].x, points[i].z).distance_to(spec.start) < 0.1:
				line = i
		course.points = points.slice(line, -1) + points.slice(0, line + 1)
		for exit: Dictionary in course.exits:
			exit.index = posmod(exit.index - line, points.size() - 1)
		course.merge(spec)
		course.folder = folder
		course.length = meters
		result.append(course)
	return result


func build(course: Dictionary) -> void:
	name = "Track"
	curve.bake_interval = 2.0
	for p: Vector3 in course.points:
		curve.add_point(p)
	var start := Marker3D.new()
	start.name = "StartLine"
	start.position = point_at(0)
	add_child(start)
	_finish_line(start)
	# Even spacing keeps the rival's steering independent of OSM node density.
	for i in ceili(length() / 2.5):
		var along := i * 2.5
		var target := point_at(along)
		# Enter Santa Ifigênia a little earlier to clear the far kerb.
		if course.id == "luz":
			target += Vector3(-2, 0, -1.2) * maxf(0.0, 1.0 - absf(along - 2876.6) / 24.0)
		_route.append(target)
	for exit: Dictionary in course.exits:
		_close_exit(course.points[exit.index], exit)
	var barriers := Barriers.new()
	barriers.name = "Barriers"
	add_child(barriers)
	barriers.build(gates)


func _close_exit(junction: Vector3, exit: Dictionary) -> void:
	var at := offset_of(junction)
	var approach := junction - point_at(at - 10)
	var onward := point_at(at + 10) - junction
	approach.y = 0
	onward.y = 0
	var bend := approach.signed_angle_to(onward, Vector3.UP)
	var turn := -int(signf(bend)) if absf(bend) > 0.44 else 0
	var branch := Curve3D.new()
	for p: Vector3 in exit.branch:
		branch.add_point(p)
	var width := float(exit.width) + 1.4
	# Keep both feet outside the racing line, including at shallow forks and
	# closely spaced junctions. Bridge decks do not share their junctions.
	var reach := minf(branch.get_baked_length() - 0.25, 155)
	# A tight turn needs room for the tail to swing and for a late braking point.
	var corner_room := 11.0 if absf(bend) > 1.8 else 4.0
	# The exit onto Aurora shares the far edge of the preceding hairpin.
	var before := point_at(at - 18) - point_at(at - 28)
	if before.angle_to(onward) > 1.8:
		corner_room = 12.0
	var first := minf(reach, maxf(corner_room, exit.road * 0.5 + 1.0))
	# At a fork the two carriageways can still share their inner shoulder.
	# Set the fence into the outer kerb rather than obstruct the race.
	for shift: float in [0.0, 1.0, -1.0, 2.0, -2.0, 2.6, -2.6]:
		var distance := first
		while distance > 0 and distance <= reach:
			var center := branch.sample_baked(distance)
			var normal := branch.sample_baked(distance - 1.5) - center
			normal.y = 0
			normal = normal.normalized()
			var side := normal.cross(Vector3.UP)
			center += side * shift
			if not normal.is_zero_approx() and _clear(center, side * width):
				gates.append({"center": center, "normal": normal, "width": width, "turn": turn})
				return
			distance += 1.0


func _clear(center: Vector3, across: Vector3) -> bool:
	for j in range(-8, 9):
		var test := center + across * j / 16.0
		if curve.get_closest_point(test).distance_to(test) < 3.1:
			return false
	return true


func _finish_line(start: Marker3D) -> void:
	start.basis = Basis.looking_at(point_at(2) - point_at(-2), Vector3.UP)
	var tile := BoxMesh.new()
	tile.size = Vector3(0.36, 0.015, 0.36)
	var colors := [Color.WHITE, Color("151821")]
	for i in 32:
		var mark := MeshInstance3D.new()
		mark.mesh = tile
		var mat := StandardMaterial3D.new()
		mat.albedo_color = colors[(i + floori(i / 16.0)) % 2]
		mark.material_override = mat
		mark.position = Vector3((i % 16 - 7.5) * 0.36, 0.035, (floori(i / 16.0) - 0.5) * 0.36)
		start.add_child(mark)


func length() -> float:
	return curve.get_baked_length()


func point_at(at: float) -> Vector3:
	return curve.sample_baked(fposmod(at, length()))


func offset_of(at: Vector3) -> float:
	return curve.get_closest_offset(at)


func route_points() -> PackedVector3Array:
	return _route
