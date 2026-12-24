# Headless test of the garage: the screen lists every slot, trying a part on
# changes the car without buying it, installing keeps it, the parts reach the
# physics (faster, lower, louder) and the file brings them back.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/garage.gd
extends SceneTree

const GARAGE := "res://garage/garage.tscn"
const CIRCUIT := "res://tracks/circuit.tscn"
const FILE := "user://garage_test.toml"
const SaveFile := preload("res://shared/save_file.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const PartMeshes := preload("res://cars/part_meshes.gd")
const LAUNCH_S := 9.0
const LAUNCH_KMH := 80.0

var _store: RefCounted
var _garage: RefCounted
var _failures: Array[String] = []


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
	await _check_screen()
	_check_file()
	await _check_driving()
	_forget()
	_finish()


func _check_looks() -> void:
	for slot: String in _garage.call("slots"):
		for part: Dictionary in _garage.call("shelf", slot):
			var look: Dictionary = _garage.call("look_if", slot, part["id"])
			var wheels: String = look["wheels"]
			var exhaust: String = look["exhaust"]
			_expect(
				wheels.is_empty() or PartMeshes.wheel(wheels) != null, "no mesh for %s" % wheels
			)
			_expect(
				exhaust.is_empty() or PartMeshes.exhaust(exhaust) != null,
				"no mesh for %s" % exhaust
			)
	for style: String in PartMeshes.WHEELS:
		var box := PartMeshes.wheel(style).get_aabb()
		var reach := maxf(box.end.y, box.end.z)
		_expect(reach < 0.205 and reach > 0.19, "wheel %s reaches %.3f m" % [style, reach])
		_expect(box.end.x < 0.115, "wheel %s sticks out %.3f m" % [style, box.end.x])


func _check_screen() -> void:
	var screen := (load(GARAGE) as PackedScene).instantiate()
	root.add_child(screen)
	await _frames(30)
	var car := screen.get_node("Car") as RigidBody3D
	var list: Node = screen.get("_list")
	_expect(list.get_child_count() == 10, "%d rows on the first page" % list.get_child_count())
	_expect(car.call("gear") == 0, "the car should be in neutral")
	car.call("set_controls", 1.0, 0.0, 0.0, 1.0)
	await _frames(60)
	_expect(car.linear_velocity.length() < 0.05, "the car drove off in the garage")

	var stock: Dictionary = _garage.call("figures")
	screen.call("open_page", "tires")
	list = screen.get("_list")
	(list.get_child(4) as Button).grab_focus()
	await _frames(2)
	_expect(_garage.call("installed", "tires") == "", "looking at a part should not buy it")
	var tried: Dictionary = screen.get("_then")
	_expect(tried["corner_dry_g"] > stock["corner_dry_g"], "the card should show the new tyre")
	(list.get_child(4) as Button).pressed.emit()
	await _frames(2)
	_expect(_garage.call("installed", "tires") == "tires/semi-slick", "the tyre was not installed")

	screen.call("open_page", "suspension")
	list = screen.get("_list")
	await _frames(120)
	var high := car.global_position.y
	(list.get_child(3) as Button).grab_focus()
	await _frames(240)
	var drop := high - car.global_position.y
	_expect(absf(drop - 0.036) < 0.006, "coilovers lowered the car %.3f m" % drop)
	screen.call("open_page", "")
	await _frames(240)
	_expect(absf(high - car.global_position.y) < 0.004, "leaving should undo what was only tried")
	print("  suspensao de rosca baixa %.0f mm na tela" % (drop * 1000.0))
	screen.queue_free()
	await process_frame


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
	PlayerGarage.use(PlayerGarage.new(""))
	var stock := await _launch()
	var wild := PlayerGarage.new("")
	var garage: RefCounted = wild.get("garage")
	for pair: Array in [
		["engine", "engine/backyard-turbo"],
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
