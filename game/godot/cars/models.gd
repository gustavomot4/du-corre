# Where the mesh of each car is and the measures that come with it. The generators
# (art/cars) write three files per car, outside git: `road` is the outside, `cabin` what
# the driver sees and `kit` the parts of the workshop. A file is read once, and whoever
# wears it gets a copy that shares the meshes.
extends RefCounted

const SideWork := preload("res://shared/side_work.gd")
## The car of a scene that does not say which one it has.
const STOCK := "hatch"
## Files under another name than the sheet of the car: `hatch` is what saved games call
## the Corça, and hatch-road.glb is the Hatch 03 of the laboratory.
const FILES := {"hatch": "corca"}
## Looked up in order: from game/godot, then from a project assembled in
## generated/<name>/project (tools/avenue-drive).
const FOLDERS: PackedStringArray = ["res://../../generated/lab/", "res://../../lab/"]
## On a mesh, its versions for far away: DcBodywork writes them back with dents.
const COARSE := &"coarse"
## And its corners, normals and triangles: to read them from the mesh, everything would
## have to wait for the graphics card.
const ARRAYS := &"arrays"
const KEPT: Array[int] = [Mesh.ARRAY_VERTEX, Mesh.ARRAY_NORMAL, Mesh.ARRAY_INDEX]
## Never drawn simpler: the glass lies so close over a dark plate that the plate
## would come through in patches.
const ALWAYS_WHOLE: PackedStringArray = ["vidroEscuro"]
## The numbers of a car whose file brings none, as the Hatch 03 of the laboratory.
## `wheel` is the tyre's radius, the one of its hole and the width of the rim; `exit`, where an
## exhaust leaves by the side; `hood`, where the camera on the bonnet stands. The ones
## for the shaders are the defaults of auto_surface, auto_optics and contact.
const MEASURES := {
	"wheel": [0.29, 0.192, 0.185],
	"exit": [-0.835, 0.15, 0.72],
	"hood": [-0.29, 1.26, -0.78],
	"covered": [],
	"surface": {},
	"optics": {},
	"shadow": {},
}

## By file: the scene to copy, and what was read of it on the way there.
static var _kept := {}
static var _parsed := {}
static var _hulls := {}
# `_reading` lets one file in at a time; `_shelf` guards the lists above and is never held
# for long, so whoever draws can always ask.
static var _reading := Mutex.new()
static var _shelf := Mutex.new()
# Files being turned into a scene on another thread.
static var _finishing := {}


static func paths(car: String, part: String) -> PackedStringArray:
	var found := PackedStringArray()
	for folder in FOLDERS:
		found.append("%s%s-%s.glb" % [folder, FILES.get(car, car), part])
	return found


## A copy of the first of these files that is there, or null without one. On another
## thread than the main one, only while the main one never waits for it.
static func bring(from: PackedStringArray, simpler := true) -> Node3D:
	for path in from:
		var kept := _scene(ProjectSettings.globalize_path(path), simpler)
		if kept != null:
			return kept.instantiate() as Node3D
	return null


## Reads a file of a car, its outside, in the background, for who will need it soon. Ahead
## of the unhurried work, which the opening curtain waits for (ShaderQueue).
static func warm(car: String, part := "road") -> void:
	for path in paths(car, part):
		var full := ProjectSettings.globalize_path(path)
		if FileAccess.file_exists(full):
			if not has(full):
				SideWork.begin(_scene.bind(full, true))
			return


## Whether nobody has to wait any more for a file of a car, or there is none to wait for.
static func is_read(car: String, part := "road") -> bool:
	for path in paths(car, part):
		var full := ProjectSettings.globalize_path(path)
		if has(full):
			return true
		if FileAccess.file_exists(full):
			return false
	return true


## Whether the scene of a file is at hand, by its whole path.
static func has(full: String) -> bool:
	return _find(_kept, full) != null


## Keeps the scene of a file that somebody else read, unless there is one.
static func keep(full: String, scene: PackedScene) -> void:
	if not has(full):
		_put(_kept, full, scene)


## The numbers that came in a node of the file, over the ones of MEASURES.
static func measures(node: Node) -> Dictionary:
	var out := MEASURES.duplicate()
	if node != null:
		out.merge(node.get_meta(&"extras", {}), true)
	return out


## A list of the file as the vector a shader or a transform wants.
static func vector(list: Variant) -> Variant:
	if not list is Array:
		return list
	match (list as Array).size():
		2:
			return Vector2(list[0], list[1])
		3:
			return Vector3(list[0], list[1], list[2])
		4:
			return Vector4(list[0], list[1], list[2], list[3])
	return list


## Hands every number of a group to the shader.
static func tell(material: ShaderMaterial, numbers: Dictionary) -> void:
	for key: String in numbers:
		material.set_shader_parameter(key, vector(numbers[key]))


## The box a car bumps into things with: `lower` or `cabin` of its measures, or null.
static func hull(car: String, which: String, measured: Dictionary) -> ConvexPolygonShape3D:
	var flat: Array = (measured.get("hull", {}) as Dictionary).get(which, [])
	if flat.is_empty():
		return null
	var key := "%s %s" % [car, which]
	if not _hulls.has(key):
		var points := PackedVector3Array()
		for i in range(0, flat.size(), 3):
			points.append(Vector3(flat[i], flat[i + 1], flat[i + 2]))
		_hulls[key] = ConvexPolygonShape3D.new()
		(_hulls[key] as ConvexPolygonShape3D).points = points
	return _hulls[key]


static func _find(where: Dictionary, full: String) -> Variant:
	_shelf.lock()
	var found: Variant = where.get(full)
	_shelf.unlock()
	return found


static func _put(where: Dictionary, full: String, what: Variant) -> void:
	_shelf.lock()
	where[full] = what
	_shelf.unlock()


# The scene of a file, or null without the file. Whoever comes first makes it.
static func _scene(full: String, simpler: bool) -> PackedScene:
	var kept: PackedScene = _find(_kept, full)
	if kept != null:
		return kept
	var read := _read(full, simpler)
	if read.is_empty():
		# Not there, or somebody has just made it.
		return _find(_kept, full)
	_shelf.lock()
	var mine := not _kept.has(full) and not _finishing.has(full)
	if mine:
		_finishing[full] = true
	_shelf.unlock()
	if mine:
		kept = _finish(read)
		_shelf.lock()
		_kept[full] = kept
		_finishing.erase(full)
		# The scene has it all by now.
		_parsed.erase(full)
		_shelf.unlock()
		return kept
	while not has(full):
		# The one who makes it may be waiting for the graphics card, which only the main
		# thread talks to.
		if OS.get_thread_caller_id() == OS.get_main_thread_id():
			RenderingServer.force_sync()
		OS.delay_usec(200)
	return _find(_kept, full)


# The slow half of reading a file: [document, state], or nothing if it is not there. It
# never talks to the graphics card: that needs the main thread, which may be in here
# waiting for its turn.
static func _read(full: String, simpler: bool) -> Array:
	_reading.lock()
	var found: Variant = _find(_parsed, full)
	if found == null and not has(full) and FileAccess.file_exists(full):
		var document := GLTFDocument.new()
		var state := GLTFState.new()
		if document.append_from_file(full, state) == OK:
			_keep_arrays(state)
			if simpler:
				_simplify(state)
			found = [document, state]
			_put(_parsed, full, found)
		else:
			push_warning("Models: could not read %s" % full)
	_reading.unlock()
	return found if found != null else []


static func _finish(read: Array) -> PackedScene:
	var fresh := (read[0] as GLTFDocument).generate_scene(read[1])
	var kept := PackedScene.new()
	kept.pack(fresh)
	fresh.free()
	return kept


static func _keep_arrays(state: GLTFState) -> void:
	for made: GLTFMesh in state.get_meshes():
		if made.mesh.get_surface_count() != 1:
			continue
		var all := made.mesh.get_surface_arrays(0)
		var kept := []
		kept.resize(Mesh.ARRAY_MAX)
		for which in KEPT:
			kept[which] = all[which]
		made.mesh.set_meta(ARRAYS, kept)


# Gives each mesh versions with fewer triangles, which the engine picks by how big
# it is on the screen. A car has 150,000 and in a chase there are ten.
static func _simplify(state: GLTFState) -> void:
	for node: GLTFNode in state.get_nodes():
		if node.mesh < 0 or node.original_name in ALWAYS_WHOLE:
			continue
		var maker: ImporterMesh = (state.get_meshes()[node.mesh] as GLTFMesh).mesh
		maker.generate_lods(60.0, 25.0, [])
		var coarse := {}
		for step in maker.get_surface_lod_count(0):
			coarse[maker.get_surface_lod_size(0, step)] = maker.get_surface_lod_indices(0, step)
		maker.set_meta(COARSE, coarse)
