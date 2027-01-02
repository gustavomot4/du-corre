# Headless test of the garage: every part has its look, the screen has a way to every slot,
# trying a part or a colour on changes the car without buying it, installing keeps it,
# the regulations turn, the parts reach the physics (faster, lower, louder) and the file
# brings them back.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/garage.gd
# With `-- cars=dobro,comboio` at the end, the views from inside are checked on those only.
extends SceneTree

const GARAGE := "res://garage/garage.tscn"
const CIRCUIT := "res://tracks/circuit.tscn"
const FILE := "user://garage_test.toml"
const SaveFile := preload("res://shared/save_file.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const ExhaustMeshes := preload("res://cars/exhaust_meshes.gd")
const WheelMeshes := preload("res://cars/wheel_meshes.gd")
const TyreMeshes := preload("res://cars/tyre_meshes.gd")
const BrakeMeshes := preload("res://cars/brake_meshes.gd")
const Pictures := preload("res://garage/garage_pictures.gd")
const Poser := preload("res://garage/photo_booth_car.gd")
const CarModel := preload("res://cars/car_model.gd")
const Models := preload("res://cars/models.gd")
const KitMeshes := preload("res://cars/kit_meshes.gd")
const Finish := preload("res://cars/finish/car_finish.gd")
const Wraps := preload("res://cars/finish/wraps.gd")
const Neon := preload("res://cars/neon.gd")
const Trims := preload("res://cars/cabin/trims.gd")
const Fittings := preload("res://cars/cabin/fittings.gd")
const Guide := preload("res://garage/garage_guide.gd")
const FloorMirror := preload("res://shared/graphics/floor_mirror.gd")
const Buses := preload("res://shared/sound/buses.gd")
const OrbitCamera := preload("res://garage/orbit_camera.gd")
const CAR := preload("res://cars/test_hatch.tscn")
const LAUNCH_S := 9.0
const LAUNCH_KMH := 80.0
## What each page of the inside is there to show: how its nodes start, from how high above
## their foot, and the share of it that nothing may cover, on any car.
const IN_SIGHT := {
	"shifter": ["GearLever", 0.13, 0.95],
	"seats": ["Seat", 0.0, 0.7],
	"nitro": ["Bottle", 0.0, 0.7],
	"gauges": ["", 0.0, 0.65],
	"brakes:hydraulic-handbrake": ["Handbrake", 0.03, 0.6],
}
## Starts like the seats the page shows, but is behind them.
const NOT_SHOWN := "SeatRear"
## Points looked at on each mesh or dial.
const SAMPLES := 24


## Stands in for a career that already paid for one part.
class Owner:
	extends RefCounted
	var _part: String

	func _init(part: String) -> void:
		_part = part

	func owns_part(id: String) -> bool:
		return id == _part

	func status() -> Dictionary:
		return {"balance_cents": 0}

	func money(cents: int) -> String:
		return str(cents)


var _store: RefCounted
var _garage: RefCounted
var _failures: Array[String] = []
var _solids := {}


func _initialize() -> void:
	if not ClassDB.class_exists("DcGarage"):
		_failures.append("class DcGarage is not registered; was the extension built and imported?")
		_finish()
		return
	_forget()
	_store = PlayerGarage.new(FILE)
	PlayerGarage.use(_store)
	_garage = _store.get("garage")
	_run()


func _run() -> void:
	_check_looks()
	_check_exhausts()
	_check_neon()
	_check_figures()
	await _check_wheels()
	await _check_screen()
	await _check_views()
	_check_file()
	await _check_driving()
	await _check_loudspeakers()
	await _check_factory_wings()
	_forget()
	_finish()


func _check_looks() -> void:
	for slot: String in _garage.call("slots"):
		for part: Dictionary in _garage.call("shelf", slot):
			var look: Dictionary = _garage.call("look_if", slot, part["id"])
			var style: String = (look["styles"] as Dictionary).get(slot, "")
			_expect(_is_drawn(slot, style), "%s has no look: '%s'" % [part["id"], style])
	_check_own_parts()
	for style: String in WheelMeshes.WHEELS:
		var box := WheelMeshes.wheel(style).get_aabb()
		var reach := maxf(box.end.y, box.end.z)
		var rim := WheelMeshes.BIG_RIM if style in WheelMeshes.BIG else WheelMeshes.RIM
		_expect(absf(reach - rim) < 0.013, "wheel %s reaches %.3f m" % [style, reach])
		_expect(box.end.x < 0.115, "wheel %s sticks out %.3f m" % [style, box.end.x])


# The wing of the factory leaves when another one comes, and stays away while the meshes
# of the car are being written again with their dents.
func _check_factory_wings() -> void:
	var of_factory := func(body: Node) -> Array:
		return body.get_children().filter(
			func(part: Node) -> bool: return part.name.contains(CarModel.FACTORY_WING)
		)
	for sold: Dictionary in _garage.call("cars"):
		var car := CAR.instantiate() as RigidBody3D
		var body := car.get_node("Body")
		car.set("player_controlled", false)
		body.set("car_id", sold["id"])
		root.add_child(car)
		var wings: Array = of_factory.call(body)
		for style: String in [] if wings.is_empty() else ["wing/street", ""]:
			var garage: RefCounted = PlayerGarage.new("").get("garage")
			garage.call("drive", sold["id"])
			garage.call("install", "wing", style)
			body.call("dress", garage.call("look"))
			for _i in 30:
				await process_frame
			for wing: Node3D in wings:
				var what := "%s, '%s': %s" % [sold["id"], style, wing.name]
				_expect(wing.visible == style.is_empty(), "wing of the factory: " + what)
		car.queue_free()
		await process_frame


# What is made for one car has its mesh there, and a place in no other shop.
func _check_own_parts() -> void:
	var other: RefCounted = PlayerGarage.new("").get("garage")
	for car: Dictionary in _garage.call("cars"):
		other.call("drive", car["id"])
		for slot: String in KitMeshes.SLOTS:
			for part: Dictionary in other.call("shelf", slot):
				var style: String = other.call("look_if", slot, part["id"])["styles"][slot]
				var there := not KitMeshes.pieces(car["id"], slot, style).is_empty()
				_expect(
					there or not part["suits"] or not KitMeshes.is_there(car["id"]),
					"%s has no mesh on %s" % [part["id"], car["id"]]
				)


# Whether the car has something to show for the style of a part.
func _is_drawn(slot: String, style: String) -> bool:
	if slot in KitMeshes.SLOTS:
		return true
	if slot == "wheels":
		return WheelMeshes.wheel(style) != null
	if slot == "fitment":
		return true
	if slot == "exhaust":
		return (
			ExhaustMeshes.exhaust(style, Vector3(-0.45, 0.25, 1.8), Vector3(-0.83, 0.15, 0.7))
			!= null
		)
	if slot == "wrap":
		return Wraps.sheet(style) != null
	var known := {
		"tires": TyreMeshes.NAMES,
		"brakes": BrakeMeshes.DISCS.keys() + ["hydraulic-handbrake"],
		"finish": Finish.COATS,
		"film": Finish.FILMS,
		"headlights": Finish.HEADLIGHTS,
		"taillights": Finish.TAILLIGHTS,
		"neon": Neon.STYLES,
		"trim": Trims.TRIMS,
		"seats": Trims.SEATS,
	}
	return not known.has(slot) or not style.is_empty() and style in known[slot]


# No two cards of these pages say the same: their parts change no picture.
func _check_figures() -> void:
	var shop: RefCounted = PlayerGarage.new("").get("garage")
	for car: Dictionary in shop.call("cars"):
		shop.call("drive", car["id"])
		var stock: Dictionary = shop.call("figures")
		for slot: String in ["differential", "suspension"]:
			var told := {}
			for part: Dictionary in [{"id": ""}] + Array(shop.call("shelf", slot)):
				var now: Dictionary = shop.call("figures_if", slot, part["id"])
				var sunk: Vector2 = (now["lowering_m"] * 1000.0).round()
				var firm := roundi(Pictures.stiffer(now, stock))
				var says := str([sunk, firm] if slot == "suspension" else now["diff_lock"])
				var other: String = told.get(says, "")
				_expect(not told.has(says), "%s: %s says what '%s' does" % [car["id"], part, other])
				told[says] = part["id"]
		for part: Dictionary in shop.call("shelf", "nitro"):
			var words := Pictures.change(stock, shop.call("figures_if", "nitro", part["id"]))
			var is_told := words.contains("COM NITRO") and not words.contains("A MAIS")
			_expect(is_told, "%s: %s only says '%s'" % [car["id"], part["id"], words])


# Every tyre and every brake looks like itself on every car, and fits the wheel.
func _check_wheels() -> void:
	await process_frame
	var shop: RefCounted = PlayerGarage.new("").get("garage")
	for car: Dictionary in shop.call("cars"):
		var id: String = car["id"]
		if not KitMeshes.is_there(id):
			continue
		shop.call("drive", id)
		var file := Models.bring(Models.paths(id, "road"))
		var size: Vector3 = Models.vector(Models.measures(file.get_node("Body"))["wheel"])
		file.free()
		var poser := Poser.new(id)
		root.add_child(poser)
		for slot: String in ["tires", "brakes"]:
			var seen := {}
			for part: Dictionary in [{"id": ""}] + Array(shop.call("shelf", slot)):
				poser.wear(shop.call("look_if", slot, part["id"]), false, 0.0)
				var found := _behind(poser) if slot == "brakes" else _rubber(poser)
				var what := "%s with '%s'" % [id, part["id"]]
				_expect(not seen.has(str(found)), "%s looks like another one" % what)
				seen[str(found)] = true
				_check_fit(what, slot, found, size)
		poser.queue_free()
		await process_frame


# By where they are, the visible tyres.
func _rubber(poser: Node) -> Dictionary:
	var found := {}
	for wheel: String in CarModel.WHEELS:
		for part: Node in poser.get_node(wheel).get_children():
			var is_tyre := part.name.begins_with("pneu_") or part.name == "PlayerTyre"
			if is_tyre and (part as MeshInstance3D).mesh != null and (part as Node3D).visible:
				found[part.get_path()] = (part as MeshInstance3D).mesh
	return found


# The discs and the calipers.
func _behind(poser: Node) -> Dictionary:
	var found := {}
	for wheel: String in CarModel.WHEELS:
		for part: Node in poser.get_node(wheel).get_children():
			var is_disc := part.name.begins_with("freio_") or part.name == "PlayerDisc"
			if is_disc and (part as MeshInstance3D).mesh != null and (part as Node3D).visible:
				found[part.get_path()] = (part as MeshInstance3D).mesh
		var caliper := poser.get_node("Body/" + wheel.replace("Wheel", "Caliper"))
		found[caliper.get_path()] = (caliper as MeshInstance3D).mesh
	return found


func _check_fit(what: String, slot: String, found: Dictionary, size: Vector3) -> void:
	_expect(found.size() == (8 if slot == "brakes" else 4), "%s: %s" % [what, found.keys()])
	for path: NodePath in found:
		var reach := 0.0
		for i in (found[path] as Mesh).get_surface_count():
			for point: Vector3 in found[path].surface_get_arrays(i)[Mesh.ARRAY_VERTEX]:
				reach = maxf(reach, Vector2(point.y, point.z).length())
		if slot == "tires":
			_expect(absf(reach - size.x) < 0.004, "%s: tyre of %.3f m" % [what, reach])
		else:
			_expect(reach < size.y - 0.008, "%s: a brake of %.3f m" % [what, reach])


# The light of the tubes has to die before the edge of the quad it is drawn on, on every
# car, and the quad must not catch the fog: either would show it as a rectangle.
func _check_neon() -> void:
	var code: String = Neon.SHADER.code
	_expect(code.contains("fog_disabled"), "the fog would show the quad of the neon")
	var reach := code.get_slice("const float REACH = ", 1).to_float()
	_expect(reach > 1.0, "neon.gdshader no longer says how far its light goes")
	for car: Dictionary in _garage.call("cars"):
		var model := Models.bring(Models.paths(car["id"], "road"))
		if model == null:
			continue
		var shadow: Dictionary = Models.measures(model.get_node("Body"))["shadow"]
		model.free()
		var body := Models.vector(shadow["body"]) as Vector2
		var ends := body + Vector2(0.01, 0.07 + absf(float(shadow["middle"]) + 0.045))
		ends += Vector2.ONE * reach
		var fits := ends.x <= Neon.SIZE.x * 0.5 and ends.y <= Neon.SIZE.y * 0.5
		_expect(fits, "the neon of %s is cut at the edge: %s" % [car["id"], ends])


# Every exhaust under every rear bumper, and the side one with every skirt, on every car:
# clear of what is above it, close enough to hang from it, off the ground and with the
# mouth outside. It measures the meshes, not the numbers they were placed by.
func _check_exhausts() -> void:
	for car: Dictionary in _garage.call("cars"):
		var id: String = car["id"]
		if not KitMeshes.is_there(id):
			continue
		var model := Models.bring(Models.paths(id, "road"))
		var data := Models.measures(model.get_node("Body"))
		var exit: Vector3 = Models.vector(data["exit"])
		var pipe := (model.get_node("Pipe") as Node3D).position
		model.free()
		for bumper: String in _offered(id, "rear", ["apron", "sport", "diffuser"]):
			var points := _points(KitMeshes.pieces(id, "rear", bumper))
			for style: String in ExhaustMeshes.EXHAUSTS:
				if style != "side":
					var room := CarModel.room_of(id)
					room["rear"] = bumper
					_check_tips("%s %s %s" % [id, bumper, style], style, pipe, exit, room, points)
		for skirt: String in _offered(id, "skirts", ["street", "sport", "blade"]):
			var room := CarModel.room_of(id)
			room["skirts"] = skirt
			var points := _points(KitMeshes.pieces(id, "skirts", skirt))
			_check_tips("%s %s side" % [id, skirt], "side", pipe, exit, room, points)


# The ones of `styles` that the shop has for a car.
func _offered(id: String, slot: String, styles: Array[String]) -> Array[String]:
	var shop: RefCounted = ClassDB.instantiate(&"DcGarage")
	shop.call("drive", id)
	var suits := {}
	for part: Dictionary in shop.call("shelf", slot):
		suits[(part["id"] as String).get_file()] = part["suits"]
	return styles.filter(func(style: String) -> bool: return suits.get(style, false))


func _check_tips(
	what: String,
	style: String,
	pipe: Vector3,
	exit: Vector3,
	room: Dictionary,
	points: PackedVector3Array
) -> void:
	var tip: Array = ExhaustMeshes.TIPS[style]
	for outlet in ExhaustMeshes.outlets(style, pipe, exit, room):
		var at: Transform3D = outlet["at"]
		at.origin += pipe
		var half := float(tip[1]) * float(outlet["size"])
		_expect(at.origin.y - half > 0.05, "%s: %.3f m off the ground" % [what, at.origin.y - half])
		var over := INF
		var out := -INF
		for point in points:
			var near := at.affine_inverse() * point
			if absf(near.x) < tip[0] * outlet["size"] and near.z > -0.25 and near.y < 0.25:
				over = minf(over, near.y)
				if near.y < half + 0.05:
					out = maxf(out, near.z)
		if over == INF:
			continue
		if not outlet["through"]:
			_expect(over > half - 0.004, "%s: %.3f m into the part" % [what, half - over])
		_expect(over - half < 0.045, "%s: hangs %.3f m below the part" % [what, over - half])
		_expect(out < 0.004, "%s: the mouth is %.3f m inside" % [what, out])


# Points all over the triangles of some meshes, no more than 15 mm apart along an edge.
func _points(meshes: Array) -> PackedVector3Array:
	var found := PackedVector3Array()
	for mesh: Mesh in meshes:
		var faces := mesh.get_faces()
		for i in range(0, faces.size(), 3):
			var a := faces[i]
			var b := faces[i + 1] - a
			var c := faces[i + 2] - a
			var steps := clampi(ceili(maxf(b.length(), c.length()) / 0.015), 1, 12)
			for u in steps + 1:
				for v in steps + 1 - u:
					found.append(a + (b * u + c * v) / steps)
	return found


func _check_screen() -> void:
	var screen := (load(GARAGE) as PackedScene).instantiate()
	root.add_child(screen)
	await _frames(30)
	var car := screen.get_node("Car") as RigidBody3D
	var strip: Control = screen.get("_menu").get("strip")
	# All but the workshop, which waits for a battered car.
	var groups := strip.get_child_count()
	_expect(groups == Guide.GROUPS.size() - 1, "%d cards on the first page" % groups)
	_check_floor(screen)
	await _check_pages(screen, strip)
	await _frames(2)
	_expect(car.call("gear") == 0, "the car should be in neutral")
	car.call("set_controls", 1.0, 0.0, 0.0, 1.0)
	await _frames(60)
	_expect(car.linear_velocity.length() < 0.05, "the car drove off in the garage")

	var stock: Dictionary = _garage.call("figures")
	screen.call("open_page", "tires")
	_card(screen, 4).grab_focus()
	await _frames(2)
	_expect(_garage.call("installed", "tires") == "", "looking at a part should not buy it")
	var tried: Dictionary = screen.get("_then")
	_expect(tried["corner_dry_g"] > stock["corner_dry_g"], "it should tell what the tyre does")
	_expect(not str(strip.get("remark")).is_empty(), "nothing is said about the new tyre")
	_card(screen, 4).pressed.emit()
	await _frames(2)
	_expect(_garage.call("installed", "tires") == "tires/semi-slick", "the tyre was not installed")

	screen.call("open_page", "suspension")
	await _frames(120)
	var high := car.global_position.y
	_card(screen, 3).grab_focus()
	await _frames(240)
	var drop := high - car.global_position.y
	_expect(absf(drop - 0.036) < 0.006, "coilovers lowered the car %.3f m" % drop)
	screen.call("open_page", "")
	await _frames(240)
	_expect(absf(high - car.global_position.y) < 0.004, "leaving should undo what was only tried")
	print("  suspensao de rosca baixa %.0f mm na tela" % (drop * 1000.0))
	await _check_colors(screen, car)
	await _check_knobs(screen)
	await _check_cabin(screen, car)
	await _check_cars(screen, car)
	screen.queue_free()
	await process_frame


func _card(screen: Node, index: int) -> Button:
	return (screen.get("_menu").get("strip") as Node).get_child(index)


# Every slot, colour and regulation has its page, behind one of the cards and beside the
# others of its group.
func _check_pages(screen: Node, strip: Control) -> void:
	var pages := {}
	for group: String in Guide.GROUPS:
		_expect(Guide.GROUP_SHOTS.has(group), "%s has no place for the camera" % group)
		for page: String in Guide.GROUPS[group][1]:
			pages[page] = true
			screen.call("open_page", page)
			await process_frame
			_expect(strip.get_child_count() > 0, "nothing on the page %s" % page)
			_expect(int(strip.call("at_row")) >= 0, "no card is in turn on the page %s" % page)
	for slot: String in _garage.call("slots"):
		_expect(pages.has(slot), "no way to the parts of %s" % slot)
	for tint: String in Guide.TINTS:
		_expect(pages.has(Guide.TINT + tint), "no way to the colours of %s" % tint)
	var known: Variant = Array(Guide.KNOBS_OF.values()).reduce(
		func(all: Array, some: Array) -> Array: return all + some, []
	)
	for knob: Dictionary in _garage.call("knobs"):
		_expect(knob["key"] in known, "no way to regulate %s" % knob["key"])
	screen.call("open_page", "tires")
	screen.get("_menu").call("turn_page", _key(KEY_E))
	_expect(screen.call("page") == "brakes", "E should open the page beside")
	screen.get("_menu").call("turn_page", _key(KEY_Q))
	_expect(screen.call("page") == "tires", "Q should open the one before")
	screen.call("open_page", "")
	_expect(int(strip.call("at_row")) == 2, "the first page forgot where the player was")
	_card(screen, 2).pressed.emit()
	_expect(screen.call("page") == "tires", "the wheels forgot the page they were on")


func _key(code: Key) -> InputEventKey:
	var event := InputEventKey.new()
	event.physical_keycode = code
	event.pressed = true
	return event


func _check_colors(screen: Node, car: Node) -> void:
	screen.call("open_page", "tint:wheels")
	var count: int = screen.get("_menu").get("strip").get_child_count()
	_expect(count == 38, "%d colours for the wheels" % count)
	_card(screen, 5).grab_focus()
	await _frames(2)
	_expect(_garage.call("tint", "wheels") == "", "looking at a colour should not paint")
	var shown: Dictionary = (car.get_node("Body").get("look") as Dictionary)["tints"]
	_expect(shown.has("wheels"), "the colour being looked at is not on the car")
	_card(screen, 5).pressed.emit()
	_expect(_garage.call("tint", "wheels") != "", "the wheels were not painted")


# A regulation only turns with the right part on, and shows what it does.
func _check_knobs(screen: Node) -> void:
	_garage.call("install", "suspension", "")
	screen.call("open_page", "knobs:wheels")
	var height := func() -> Dictionary: return _garage.call("knobs")[0]
	screen.call("_turn", 1, "height")
	_expect(int(height.call()["step"]) == 0, "the stock suspension was regulated")
	(_card(screen, 0).get_parent().get_node("Altura") as Button).pressed.emit()
	_expect(screen.call("page") == "suspension", "a locked regulation should open its shelf")
	_garage.call("install", "suspension", "suspension/coilovers")
	screen.call("open_page", "knobs:wheels")
	var before := float(height.call()["reading"])
	(_card(screen, 0).get("turn") as Callable).call(1)
	await _frames(2)
	_expect(float(height.call()["reading"]) < before - 4.0, "turning it did not lower the car")
	_card(screen, 0).pressed.emit()
	_expect(is_equal_approx(height.call()["reading"], before), "confirming did not undo it")
	screen.call("_turn", 1, "height")
	screen.call("_untune")
	_expect(is_equal_approx(height.call()["reading"], before), "it did not go back")


# The camera sits inside for what is inside, and the car wears it there.
func _check_cabin(screen: Node, car: Node) -> void:
	var cabin := car.get_node("Cabin")
	screen.call("open_page", "steering")
	await _frames(12)
	if cabin.get("eye") == null:
		print("  sem malha gerada: a garagem ficou sem o interior")
		return
	_expect(bool(screen.get_node("Camera").call("is_inside")), "the camera stayed outside")
	for slot: String in ["steering", "shifter"]:
		var node: String = {"steering": "SteeringWheel", "shifter": "GearLever"}[slot]
		for part: Dictionary in _garage.call("shelf", slot):
			var look: Dictionary = _garage.call("look_if", slot, part["id"])
			var style: String = look["styles"][slot]
			_check_fitting("%s_%s" % [node, style], part["id"])
	for part: Dictionary in _garage.call("shelf", "seats"):
		var style: String = (part["id"] as String).get_slice("/", 1)
		if not Trims.SHAPES.has(style):
			_check_fitting("%s_%s" % [Fittings.SEAT, style], part["id"])
	await _check_bottles(screen, cabin.get("_model"))
	await _check_diet(screen, cabin.get("_model"))
	screen.call("open_page", "steering")
	_card(screen, 2).grab_focus()
	await _frames(2)
	var wheels := 0
	for node: Node3D in (cabin.get("_model") as Node).get_children():
		wheels += int(node.name.begins_with("SteeringWheel") and node.visible)
	_expect(wheels == 1, "%d steering wheels at once" % wheels)
	screen.call("open_page", "")
	await _frames(12)
	_expect(not bool(screen.get_node("Camera").call("is_inside")), "the camera stayed inside")
	_expect((car.get_node("Body") as Node3D).visible, "the body did not come back")


func _check_fitting(piece: String, id: String) -> void:
	var found := Fittings.take(piece)
	_expect(found != null, "%s has no mesh" % id)
	if found != null:
		found.free()


# The diet takes things out of the car for real, and puts them back.
func _check_diet(screen: Node, model: Node) -> void:
	screen.call("open_page", "diet")
	var shelf: Array = [{"id": ""}] + Array(_garage.call("shelf", "diet"))
	for i in shelf.size():
		_card(screen, i).grab_focus()
		await _frames(2)
		var diet: String = (shelf[i]["id"] as String).get_slice("/", 1)
		for part: String in Fittings.TAKEN["bones"]:
			var shown: bool = (model.get_node(part) as Node3D).visible
			_expect(shown != (part in Fittings.TAKEN.get(diet, [])), "%s on '%s'" % [part, diet])
		for part: String in Fittings.LAID_BARE["bones"]:
			var shown: bool = (model.get_node(part) as Node3D).visible
			_expect(
				shown == (part in Fittings.LAID_BARE.get(diet, [])), "%s on '%s'" % [part, diet]
			)


# Each nitro is a bottle of its own on the floor, and the stock car has none.
func _check_bottles(screen: Node, model: Node) -> void:
	screen.call("open_page", "nitro")
	var shelf: Array = [{"id": ""}] + Array(_garage.call("shelf", "nitro"))
	for i in shelf.size():
		_card(screen, i).grab_focus()
		await _frames(2)
		var seen: Array[String] = []
		for node: Node3D in model.find_children("Bottle*", "Node3D", false, false):
			if node.visible:
				seen.append(node.name)
		var id: String = shelf[i]["id"]
		var wanted := [] if id.is_empty() else ["Bottle_" + id.get_slice("/", 1)]
		_expect(seen == wanted, "'%s' shows %s" % [id, seen])


# From where the camera of the garage stands, nothing is in front of what is being
# picked: every car has its seats, its lever and its dashboard in other places.
# A point and its reflection on the floor fall on the same place of the screen, turned
# over sideways, and the mirror does not see the floor.
func _check_floor(screen: Node) -> void:
	var from := Transform3D(Basis.from_euler(Vector3(-0.3, 0.7, 0.1)), Vector3(3.0, 1.6, 4.0))
	var below := FloorMirror.reflect(from, Plane(Vector3.UP, 0.0))
	var straight := from.affine_inverse() * Vector3(-0.4, -0.8, 0.6)
	var mirrored := below.affine_inverse() * Vector3(-0.4, 0.8, 0.6)
	_expect(
		straight.is_equal_approx(mirrored * Vector3(-1.0, 1.0, 1.0)),
		"the mirror of the floor sees %s at %s" % [straight, mirrored]
	)
	var mirror := screen.get_node("FloorMirror")
	_expect(float(mirror.get("share")) > 0.0, "the floor of the garage has no reflection")
	var eye := mirror.get_child(0) as Camera3D
	_expect(eye.cull_mask & FloorMirror.LAYER == 0, "the mirror of the floor sees the floor")


func _check_views() -> void:
	var other: RefCounted = PlayerGarage.new("").get("garage")
	var camera := OrbitCamera.new()
	camera.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	# The headless window has another shape.
	var screen := SubViewport.new()
	screen.size = Vector2i(1280, 720)
	root.add_child(screen)
	screen.add_child(camera)
	camera.set_covered(Vector2(0.0, 0.3))
	var only := " ".join(OS.get_cmdline_user_args()).get_slice("cars=", 1).split(",", false)
	for one: Dictionary in _garage.call("cars"):
		if not OS.get_cmdline_user_args().is_empty() and one["id"] not in only:
			continue
		other.call("drive", one["id"])
		var car := CAR.instantiate()
		car.get_node("Body").set("car_id", one["id"])
		car.set("player_controlled", false)
		(car as RigidBody3D).freeze = true
		root.add_child(car)
		if bool(car.get_node("Cabin").call("prepare")):
			for seats: String in ["", "seats/bucket", "seats/shell", "seats/gamer", "seats/lounge"]:
				other.call("install", "seats", seats)
				for page: String in IN_SIGHT:
					await _check_view(other, car, page, camera)
		car.queue_free()
		await process_frame
	screen.queue_free()


func _check_view(garage: RefCounted, car: Node, page: String, camera: Camera3D) -> void:
	var cabin := car.get_node("Cabin")
	var seats: String = garage.call("installed", "seats")
	var parts: Array = [seats]
	var slot := page.get_slice(":", 0)
	if slot != page:
		parts = [page.replace(":", "/")]
		var own := "%s_%s" % [IN_SIGHT[page][0], page.get_slice(":", 1)]
		if not (cabin.get("_model") as Node).has_node(own):
			var car_id: String = garage.call("driving")
			_expect(false, "old meshes of %s, without %s: run build.cjs again" % [car_id, own])
			return
	elif page != "seats":
		parts = Array(garage.call("shelf", page)).map(
			func(part: Dictionary) -> String: return part["id"]
		)
	for part: String in parts:
		var place: Array = Guide.INSIDE.get(part.replace("/", ":"), Guide.INSIDE[page])
		car.get_node("Body").call("dress", garage.call("look_if", slot, part))
		var from: Vector3 = cabin.call("view_origin", page)
		var side: Vector3 = cabin.call("view_side", page)
		camera.call("look_inside", from + place[0] * side, from + place[1] * side)
		await process_frame
		camera.call("jump")
		var eye := camera.get_camera_transform().origin
		var shown := _dials(cabin) if page == "gauges" else PackedVector3Array()
		var covers := []
		for node: Node3D in (cabin.get("_model") as Node).get_children():
			var is_it: bool = page != "gauges" and node.name.begins_with(IN_SIGHT[page][0])
			is_it = is_it and node.name != NOT_SHOWN
			if not node.visible:
				continue
			for mesh: MeshInstance3D in node.find_children("*", "MeshInstance3D", false, false):
				if is_it:
					shown.append_array(_middles(mesh, node.position.y + float(IN_SIGHT[page][1])))
				elif not mesh.name.contains("glass"):
					covers.append([_solid(mesh.mesh), mesh.global_transform.affine_inverse()])
		var framed := Array(shown).filter(camera.is_position_in_frustum)
		var clear := framed.filter(
			func(at: Vector3) -> bool: return not _is_covered(at, eye, covers)
		)
		var share := float(clear.size()) / maxi(framed.size(), 1)
		var what := "%s, %s '%s' with seats '%s'" % [garage.call("driving"), page, part, seats]
		_expect(share >= IN_SIGHT[page][2], "%d%% in sight: %s" % [share * 100.0, what])


# Some points of a mesh, only the ones above a height of the car.
func _middles(mesh: MeshInstance3D, lowest: float) -> PackedVector3Array:
	var found := PackedVector3Array()
	var faces := mesh.mesh.get_faces()
	for i in range(0, faces.size(), 3 * maxi(faces.size() / 3 / SAMPLES, 1)):
		var middle := mesh.global_transform * ((faces[i] + faces[i + 1] + faces[i + 2]) / 3.0)
		if middle.y > lowest:
			found.append(middle)
	return found


# Points on the faces of the gauges that did not come with the car.
func _dials(cabin: Node) -> PackedVector3Array:
	var found := PackedVector3Array()
	for holder: Node in cabin.get_node("Gauges").get_children():
		var face := holder.get_child(0) as MeshInstance3D if holder is Node3D else null
		if face == null or holder.is_queued_for_deletion():
			continue
		var radius := (face.mesh as QuadMesh).size.x * 0.5
		for i in SAMPLES:
			var away := Vector2.from_angle(i * 2.4) * radius * sqrt((i + 1.0) / SAMPLES)
			found.append(face.global_transform * Vector3(away.x, away.y, 0.004))
	return found


func _solid(mesh: Mesh) -> TriangleMesh:
	if not _solids.has(mesh):
		_solids[mesh] = mesh.generate_triangle_mesh()
	return _solids[mesh]


func _is_covered(at: Vector3, eye: Vector3, covers: Array) -> bool:
	var near := at.move_toward(eye, 0.004)
	for cover: Array in covers:
		var solid: TriangleMesh = cover[0]
		var to_mesh: Transform3D = cover[1]
		if not solid.intersect_segment(to_mesh * eye, to_mesh * near).is_empty():
			return true
	return false


# Looking at another car shows it without taking it, and each one keeps its parts.
func _check_cars(screen: Node, car: Node) -> void:
	var body := car.get_node("Body")
	screen.call("open_page", Guide.CARS)
	var cars: Array = _garage.call("cars")
	var count: int = screen.get("_menu").get("strip").get_child_count()
	_expect(count == cars.size(), "%d cars" % count)
	var place := func(id: String) -> int:
		return cars.find_custom(func(one: Dictionary) -> bool: return one["id"] == id)
	var weight := (car as RigidBody3D).mass
	_card(screen, place.call("gole")).grab_focus()
	await _frames(12)
	_expect(_garage.call("driving") == "hatch", "looking at a car should not take it")
	_expect((body.get("look") as Dictionary)["car"] == "gole", "the other car did not show up")
	_expect((car as RigidBody3D).mass > weight, "the other car weighs the same")
	screen.call("open_page", "hood")
	await _frames(12)
	_expect(
		(body.get("look") as Dictionary)["car"] == "hatch", "the player's car did not come back"
	)
	_expect(is_equal_approx((car as RigidBody3D).mass, weight), "it came back with another weight")
	screen.call("open_page", Guide.CARS)
	_card(screen, place.call("gole")).grab_focus()
	_card(screen, place.call("gole")).pressed.emit()
	await _frames(12)
	_expect(_garage.call("driving") == "gole", "the other car was not taken")
	_expect(_garage.call("installed", "tires") == "", "it came with the tyres of the first one")
	_check_offers(screen)
	# A car without a hood has no page for it.
	_expect((screen.call("_tabs_of", "body") as Dictionary).has("hood"), "the hoods are gone")
	_garage.call("drive", "comboio")
	_expect(not (screen.call("_tabs_of", "body") as Dictionary).has("hood"), "the van has a hood")
	_garage.call("drive", "gole")
	screen.call("open_page", "steering")
	await _frames(12)
	screen.call("open_page", Guide.CARS)
	_card(screen, place.call("hatch")).pressed.emit()
	await _frames(12)
	_expect(
		_garage.call("installed", "tires") == "tires/semi-slick", "the first car lost its tyres"
	)


# What does not go with a car is not for sale there, but whoever has it finds it.
func _check_offers(screen: Node) -> void:
	var odd := "exhaust/quad"
	var strip: Node = screen.get("_menu").get("strip")
	var all: Array = _garage.call("shelf", "exhaust")
	var suits := func(part: Dictionary) -> bool: return part["suits"]
	_expect(all.filter(suits).size() == all.size() - 1, "one exhaust does not go with the gole")
	screen.call("open_page", "exhaust")
	_expect(strip.get_child_count() == all.size(), "the shop offers what does not go with it")
	screen.set("_life", Owner.new(odd))
	screen.call("open_page", "exhaust")
	_expect(strip.get_child_count() == all.size() + 1, "a part already paid for is gone")
	screen.set("_life", null)
	_garage.call("install", "exhaust", odd)
	screen.call("open_page", "exhaust")
	_expect(strip.get_child_count() == all.size() + 1, "the part on the car has no card")
	_expect(_garage.call("installed", "exhaust") == odd, "the part on the car came off")
	_garage.call("install", "exhaust", "")


# The wall of loudspeakers: the cones jump with the low notes of the music and rest
# without them, and only the car in the player's hands gives the music more bass.
func _check_loudspeakers() -> void:
	var store := PlayerGarage.new("")
	store.get("garage").call("drive", "saideira")
	PlayerGarage.use(store)
	var scene := (load(CIRCUIT) as PackedScene).instantiate()
	var car := scene.get_node("Car") as RigidBody3D
	root.add_child(scene)
	await _frames(10)
	if not KitMeshes.is_there("saideira"):
		scene.queue_free()
		return
	var garage: RefCounted = store.get("garage")
	garage.call("install", "trunk", "trunk/wall")
	car.call("wear", garage)
	car.get_node("Body").call("dress", garage.call("look"))
	await _frames(4)
	var body := car.get_node("Body")
	var cone: Material = body.call("finish_material", "cone")
	var cones := (body.call("pieces_of", "trunk") as Array).filter(
		func(piece: MeshInstance3D) -> bool: return piece.get_surface_override_material(0) == cone
	)
	_expect(cone != null and cones.size() == 1, "%d sets of cones" % cones.size())
	if cones.is_empty():
		scene.queue_free()
		return
	var index := AudioServer.get_bus_index(Buses.MUSIC)
	_expect(AudioServer.is_bus_effect_enabled(index, 0), "the wall gives no bass")
	var player := AudioStreamPlayer.new()
	player.bus = Buses.MUSIC
	player.stream = _hum(60.0)
	root.add_child(player)
	player.play()
	var least: float = cones[0].position.z
	var most := least
	var start := Time.get_ticks_msec()
	while Time.get_ticks_msec() - start < 3000 and most < 0.008:
		await process_frame
		most = maxf(most, cones[0].position.z)
	_expect(least < 0.001, "the cones move in silence")
	_expect(most >= 0.008, "the cones moved %.4f m with the music" % most)
	player.queue_free()
	car.set("player_controlled", false)
	await _frames(4)
	_expect(not AudioServer.is_bus_effect_enabled(index, 0), "the bass stayed behind")
	scene.queue_free()
	await process_frame


# One second of a pure note, over and over.
func _hum(hz: float) -> AudioStreamWAV:
	var wave := AudioStreamWAV.new()
	wave.format = AudioStreamWAV.FORMAT_16_BITS
	wave.mix_rate = 44100
	wave.loop_mode = AudioStreamWAV.LOOP_FORWARD
	wave.loop_end = 44100
	var data := PackedByteArray()
	data.resize(88200)
	for i in 44100:
		data.encode_s16(i * 2, int(16000.0 * sin(TAU * hz * i / 44100.0)))
	wave.data = data
	return wave


func _check_file() -> void:
	_garage.call("set_paint", "ipe")
	var again: RefCounted = PlayerGarage.new(FILE).get("garage")
	_expect(again.call("installed", "tires") == "tires/semi-slick", "the tyre was not saved")
	_expect(again.call("paint") == "ipe", "the paint was not saved")
	var file := FileAccess.open(FILE, FileAccess.WRITE)
	file.store_string("not a garage")
	file.close()
	var fresh: RefCounted = PlayerGarage.new(FILE).get("garage")
	_expect(fresh.call("installed", "tires") == "", "a damaged file should mean a stock car")
	_expect(FileAccess.file_exists(FILE + ".old"), "a damaged file should be kept aside")


# The same launch with the stock car and with the wildest parts.
func _check_driving() -> void:
	PlayerGarage.file = ""
	var stock := await _launch()
	var wild := PlayerGarage.new("")
	var garage: RefCounted = wild.get("garage")
	for pair: Array in [
		["turbo", "turbo/backyard"],
		["exhaust", "exhaust/straight-pipe"],
		["gearbox", "gearbox/short"],
		["tires", "tires/semi-slick"],
	]:
		_expect(bool(garage.call("install", pair[0], pair[1])), "%s did not go in" % pair[1])
	PlayerGarage.use(wild)
	var fast := await _launch()
	print("  0 a %.0f km/h: %.2f s de fabrica, %.2f s preparado" % [LAUNCH_KMH, stock, fast])
	_expect(fast < stock * 0.85, "the parts barely made it faster: %.2f and %.2f s" % [stock, fast])


func _launch() -> float:
	var scene := (load(CIRCUIT) as PackedScene).instantiate()
	var car := scene.get_node("Car") as RigidBody3D
	car.set("player_controlled", false)
	root.add_child(scene)
	await _frames(120)
	car.call("set_controls", 1.0, 0.0, 0.0, 0.0)
	var time := 0.0
	while time < LAUNCH_S and float(car.call("speed_kmh")) < LAUNCH_KMH:
		await physics_frame
		time += 1.0 / 120.0
	scene.queue_free()
	await process_frame
	return time


func _frames(count: int) -> void:
	for _i in count:
		await physics_frame


func _forget() -> void:
	SaveFile.flush()
	for path: String in [FILE, FILE + ".old"]:
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(ProjectSettings.globalize_path(path))


func _expect(ok: bool, what: String) -> void:
	if not ok:
		_failures.append(what)


func _finish() -> void:
	if _failures.is_empty():
		print("OK: the garage changes the car, and the car remembers")
		quit(0)
		return
	for failure in _failures:
		printerr("FAIL: ", failure)
	quit(1)
