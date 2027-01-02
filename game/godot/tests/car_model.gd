# Headless test of the body of every car in the game: the generated mesh replaces the
# placeholder boxes, its pivots match the sheet in game/data/cars, the wheels stay out of
# the arches over a speed bump, the calipers follow without spinning, and one car can
# become another. Without the mesh (outside git) the placeholder must stay.
# Generate them first, in the repository root: node art/cars/coachwork/build.cjs.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/car_model.gd
extends SceneTree

const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Models := preload("res://cars/models.gd")
const CIRCUIT := "res://tracks/circuit.tscn"
const HATCH := "res://cars/test_hatch.tscn"
const TICK := 1.0 / 120.0
const WHEELS := ["WheelFL", "WheelFR", "WheelRL", "WheelRR"]
const CALIPERS := ["CaliperFL", "CaliperFR", "CaliperRL", "CaliperRR"]
const BUMP_KMH := 35.0

var _failures: Array[String] = []


func _initialize() -> void:
	PlayerGarage.file = ""
	if not ClassDB.class_exists("DcCar"):
		_failures.append("class DcCar is not registered; was the extension built and imported?")
		_finish()
		return
	_run()


func _run() -> void:
	await _check_placeholder()
	var cars := PackedStringArray()
	for model: Dictionary in _garage("").call("cars"):
		cars.append(model["id"])
	# The one of the police is not for sale.
	for id in cars + PackedStringArray(["giro"]):
		var has_mesh := await _check_model(id)
		await _check_speed_bump(id, has_mesh)
	await _check_change(cars)
	_finish()


# A garage about one of the cars, as it leaves the factory.
func _garage(id: String) -> RefCounted:
	var garage: RefCounted = PlayerGarage.new("").get("garage")
	if not id.is_empty():
		garage.call("drive", id)
	return garage


func _check_placeholder() -> void:
	var car := (load(HATCH) as PackedScene).instantiate() as Node3D
	car.set("player_controlled", false)
	var body := car.get_node("Body")
	body.set("model_paths", PackedStringArray(["res://no_such_model.glb"]))
	root.add_child(car)
	await physics_frame
	_expect(not bool(body.call("has_model")), "reported a model that does not exist")
	_expect(body.has_node("Placeholder/Lower"), "placeholder body is gone without a model")
	_expect(car.has_node("WheelFL/Tyre"), "placeholder wheels are gone without a model")
	car.queue_free()
	await process_frame


func _check_model(id: String) -> bool:
	var car := (load(HATCH) as PackedScene).instantiate() as Node3D
	car.set("player_controlled", false)
	car.get_node("Body").set("car_id", id)
	var started := Time.get_ticks_msec()
	root.add_child(car)
	var body := car.get_node("Body")
	var worn := bool(body.call("has_model"))
	if not worn:
		print("  %s sem malha gerada: o carro de caixas ficou no lugar" % id)
		car.queue_free()
		await process_frame
		return false
	print("  %s montado em %d ms" % [id, Time.get_ticks_msec() - started])
	car.call("wear", _garage(id))
	var drawn := Models.bring(Models.paths(id, "road"))
	_expect(not body.has_node("Placeholder"), "placeholder still on top of the model")
	for wheel: String in WHEELS:
		var node := car.get_node(wheel) as Node3D
		var meshes := node.find_children("*", "MeshInstance3D", true, false)
		_expect(not meshes.is_empty(), "%s has no mesh" % wheel)
		_expect(not node.has_node("Tyre"), "%s kept the placeholder tyre" % wheel)
		var gap := node.position - (drawn.get_node(wheel) as Node3D).position
		gap.y = 0.0
		_expect(gap.length() < 0.0005, "%s: %s pivot at %s" % [id, wheel, node.position])
		# The generator centres each wheel on its pivot; off-centre would wobble.
		var middle := _bounds(meshes).get_center()
		_expect(absf(middle.y) < 0.005 and absf(middle.z) < 0.005, "%s is off centre" % wheel)
	for caliper: String in CALIPERS:
		_expect(body.has_node(caliper), "%s: %s missing" % [id, caliper])
	_check_hull(id, car, drawn)
	drawn.free()
	await physics_frame
	await physics_frame
	var shadow := body.get_node_or_null("ContactShadow") as Node3D
	_expect(shadow != null and not shadow.visible, "contact shadow drawn with the car in the air")
	var sheet := (shadow as MeshInstance3D).mesh if shadow != null else null
	_expect(
		sheet != null and sheet.surface_get_material(0) != null, "contact shadow with no material"
	)
	# Simpler glass lets the plate behind it through.
	var glass := body.get_node_or_null("vidroEscuro") as MeshInstance3D
	_expect(glass != null and not glass.mesh.has_meta(&"coarse"), "the glass is drawn simpler")
	var paint := _material(body, "pintura")
	var brake := _material(body, "brake")
	_expect(paint != null and brake != null, "paint or brake lamp material missing")
	if paint != null and brake != null:
		await _check_lamps(car, brake)
	car.queue_free()
	await process_frame
	return true


# The box it bumps into things with is as long and as wide as what is drawn.
func _check_hull(id: String, car: Node, drawn: Node) -> void:
	var paint := AABB()
	for part: MeshInstance3D in drawn.get_node("Body").find_children("pintura*", "", true, false):
		paint = part.get_aabb() if paint.size == Vector3.ZERO else paint.merge(part.get_aabb())
	var shape := (car.get_node("Collision") as CollisionShape3D).shape as ConvexPolygonShape3D
	var box := AABB(shape.points[0], Vector3.ZERO)
	for point in shape.points:
		box = box.expand(point)
	var short := paint.size.z - box.size.z
	_expect(absf(short) < 0.16, "%s is drawn %.2f m longer than it is" % [id, short])
	_expect(box.position.y > 0.25, "%s scrapes the ground" % id)
	# Wider than the axles, and the mirrors stay out of it.
	var axles := absf((car.get_node("WheelFL") as Node3D).position.x) * 2.0
	_expect(
		box.size.x > axles + 0.1 and box.size.x < paint.size.x + 0.02,
		"%s is %.2f m wide" % [id, box.size.x]
	)


# One car becomes another in place, as in the garage, and nothing of the first stays.
func _check_change(cars: PackedStringArray) -> void:
	var car := (load(HATCH) as PackedScene).instantiate() as Node3D
	car.set("player_controlled", false)
	root.add_child(car)
	var body := car.get_node("Body")
	if not bool(body.call("has_model")):
		car.queue_free()
		await process_frame
		return
	for part: GeometryInstance3D in car.find_children("*", "GeometryInstance3D", true, false):
		part.layers = 2
	var counts := {}
	var garage := _garage("")
	for id: String in Array(cars) + Array(cars):
		if not FileAccess.file_exists(ProjectSettings.globalize_path(Models.paths(id, "road")[0])):
			continue
		var started := Time.get_ticks_msec()
		garage.call("drive", id)
		garage.call("install", "wing", "wing/clothesline")
		car.call("wear", garage)
		body.call("dress", garage.call("look"))
		var took := Time.get_ticks_msec() - started
		_expect(str(body.get("car_id")) == id, "it did not become %s" % id)
		_expect(not (body.call("pieces_of", "wing") as Array).is_empty(), "%s lost its wing" % id)
		var parts := car.find_children("*", "GeometryInstance3D", true, false)
		if counts.has(id):
			print("  virou %s em %d ms" % [id, took])
			_expect(counts[id] == parts.size(), "%s changed on the second time" % id)
		counts[id] = parts.size()
		for part: GeometryInstance3D in parts:
			_expect(part.layers == 2, "%s of %s left the layer of the car" % [part.name, id])
		await process_frame
		await physics_frame
	car.queue_free()
	await process_frame


func _check_lamps(car: Node, brake: ShaderMaterial) -> void:
	await process_frame
	await process_frame
	var off: Vector4 = brake.get_shader_parameter("levels")
	_expect(is_zero_approx(off.z), "brake lamp on with the pedal up")
	car.call("set_controls", 0.0, 1.0, 0.0, 0.0)
	for i in 12:
		await physics_frame
	await process_frame
	var on: Vector4 = brake.get_shader_parameter("levels")
	_expect(on.z > 0.8, "brake lamp stayed at %.2f with full pedal" % on.z)


# Over the circuit's speed bump, with some steering, at the speed that used to
# push the wheel through the arch.
func _check_speed_bump(id: String, has_mesh: bool) -> void:
	var scene := (load(CIRCUIT) as PackedScene).instantiate() as Node3D
	var car := scene.get_node("Car") as RigidBody3D
	car.set("player_controlled", false)
	car.get_node("Body").set("car_id", id)
	root.add_child(scene)
	var garage := PlayerGarage.new("")
	(garage.get("garage") as RefCounted).call("drive", id)
	garage.call("dress", car)
	# In the air, with the springs at full droop, less than the travel of the wheel.
	var rest := _of_sheet(id, "radius_m")
	await physics_frame
	var bump := scene.get_node("Surfaces/SpeedBump1") as Node3D
	car.global_transform = Transform3D(Basis.IDENTITY, Vector3(0.0, 0.06, bump.position.z + 12.0))
	car.linear_velocity = Vector3(0.0, 0.0, -BUMP_KMH / 3.6)
	var highest := 0.0
	var worst_caliper := 0.0
	var lowest_shadow := 0.0
	var highest_shadow := 0.0
	for i in int(2.4 / TICK):
		var error := BUMP_KMH - float(car.call("speed_kmh"))
		car.call("set_controls", clampf(error * 0.1, 0.0, 1.0), 0.0, 0.05, 0.0)
		await physics_frame
		for w in WHEELS.size():
			var wheel := car.get_node(WHEELS[w]) as Node3D
			highest = maxf(highest, wheel.position.y - rest)
			if has_mesh:
				var shadow := car.get_node("Body/ContactShadow") as Node3D
				var grounded := int(car.call("wheels_in_contact")) == 4
				_expect(shadow.visible == grounded, "contact shadow ignores the wheels")
				lowest_shadow = minf(lowest_shadow, shadow.position.y)
				highest_shadow = maxf(highest_shadow, shadow.position.y)
				var caliper := car.get_node("Body/" + CALIPERS[w]) as Node3D
				var gap := caliper.position.distance_to(wheel.position)
				gap += caliper.basis.x.distance_to(wheel.basis.x)
				worst_caliper = maxf(worst_caliper, gap + absf(1.0 - caliper.basis.y.y))
	var rise := highest * 1000.0
	print("  %s na lombada a %.0f km/h: a roda sobe %.0f mm na tela" % [id, BUMP_KMH, rise])
	_expect(car.global_position.z < bump.position.z - 2.0, "never crossed the speed bump")
	_expect(highest > 0.03, "the wheel barely moved: %.3f m" % highest)
	var clear := _of_sheet(id, "arch_clearance_m")
	_expect(highest < clear + 0.0005, "wheel rose %.3f m into the arch" % highest)
	_expect(highest_shadow < 0.06 and lowest_shadow > -0.08, "contact shadow left the road")
	_expect(worst_caliper < 0.001, "a caliper left its wheel by %.4f" % worst_caliper)
	scene.queue_free()
	await process_frame


# A number of the sheet of a car, such as the height of the hub with it at rest.
func _of_sheet(id: String, key: String) -> float:
	var text := FileAccess.get_file_as_string("res://../data/cars/%s.toml" % id)
	var line := text.get_slice(key + " = ", 1)
	return line.get_slice("\n", 0).to_float()


func _bounds(meshes: Array) -> AABB:
	var box := AABB()
	for i in meshes.size():
		var part := meshes[i] as MeshInstance3D
		var aabb := part.transform * part.get_aabb()
		box = aabb if i == 0 else box.merge(aabb)
	return box


func _material(under: Node, key: String) -> ShaderMaterial:
	for node: MeshInstance3D in under.find_children("*", "MeshInstance3D", true, false):
		for index in node.mesh.get_surface_count():
			var material := node.get_surface_override_material(index)
			if material != null and material.resource_name == key:
				return material as ShaderMaterial
	return null


func _expect(passed: bool, message: String) -> void:
	if not passed:
		_failures.append(message)


func _finish() -> void:
	if _failures.is_empty():
		print("OK: the car wears its model, or the placeholder, and the wheels clear the arches")
		quit(0)
	else:
		printerr("FAIL: %s" % "; ".join(PackedStringArray(_failures)))
		quit(1)
