# Headless test of crashes: driving leaves no mark, a wall bends the nose and
# breaks what is there, the garage remembers it, the settings hold it back and
# the workshop puts it right for money.
# Run: godot --headless --path godot --fixed-fps 120 --script res://tests/damage.gd
extends SceneTree

const SaveFile := preload("res://shared/save_file.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const TRACK := "res://tracks/circuit.tscn"
const GARAGE := "res://garage/garage.tscn"
const CONFIG := "user://damage_test.cfg"
const CAREER := "user://damage_test.toml"
const FILE := "user://damage_test_garage.toml"
const CRASH_KMH := 60.0
const NOSE := Vector3(0, 0.5, -2.0)

var _track: Node
var _car: RigidBody3D
var _garage: RefCounted
## Where the car stands when the track opens, on the straight.
var _start: Transform3D
var _failures: Array[String] = []


func _initialize() -> void:
	if not ClassDB.class_exists("DcBodywork"):
		_failures.append("class DcBodywork is missing; was the extension built and imported?")
		_finish()
		return
	_forget()
	GameSettings.use(GameSettings.new(CONFIG))
	_run()


func _run() -> void:
	var store := PlayerGarage.new(FILE)
	PlayerGarage.use(store)
	_garage = store.get("garage")
	await _open_track()
	await _check_driving()
	await _check_crash()
	await _check_settings()
	await _check_memory()
	await _check_workshop()
	_forget()
	_finish()


# Pulling away, braking hard, coming down from a jump: none of it is a crash.
func _check_driving() -> void:
	_car.call("set_controls", 1.0, 0.0, 0.0, 0.0)
	await _frames(300)
	_car.call("set_controls", 0.0, 1.0, 0.0, 0.0)
	await _frames(240)
	_car.global_position.y += 0.7
	await _frames(240)
	var report := _report()
	_expect(report["mechanical"] == 0.0, "driving hurt the engine: %s" % report)
	_expect(report["bodywork"] == 0.0, "driving bent the body: %s" % report)


func _check_crash() -> void:
	var paint := _car.get_node_or_null("Body/pintura") as MeshInstance3D
	var before := _nose(paint)
	var still: Dictionary = _track.get_node("Feedback/Debris").call("thrown")
	_expect(still["sparks"] == 0 and still["chips"] == 0, "sparks from a parked car")
	await _crash()
	var report := _report()
	_expect(report["mechanical"] > 0.1, "a wall did not hurt the engine: %s" % report)
	_expect(report["bodywork"] > 0.1, "a wall did not bend the body: %s" % report)
	_expect(report["lamps_out"][0] == 1 and report["lamps_out"][1] == 1, "the headlights survived")
	_expect(report["lamps_out"][2] == 0 and report["lamps_out"][3] == 0, "the tail lights broke")
	_expect(report["cracks"][0].w == 1.0, "the windscreen survived")
	_expect((_car.call("damage_shift", NOSE) as Vector3).z > 0.1, "the nose did not give way")
	_expect(_track.get_node("Feedback/EngineSmoke").call("level") > 0.0, "no steam")
	var flown: Dictionary = _track.get_node("Feedback/Debris").call("thrown")
	_expect(flown["sparks"] > 5 and flown["chips"] > 5, "nothing flew off: %s" % flown)
	if paint == null:
		# Without the generated body there is nothing to look at.
		return
	await _body_drawn()
	var after := _nose(paint)
	_expect(after > before + 0.08, "the nose is drawn at %.2f m, was %.2f m" % [after, before])
	_expect(not (_car.get_node("Body").get("_plates") as Array)[0].visible, "the plate held on")


func _check_settings() -> void:
	var settings := GameSettings.shared()
	settings.call("choose", GameSettings.DAMAGE, "off")
	_car.call("repair")
	await _crash()
	_expect(_report()["bodywork"] == 0.0, "the car broke with damage turned off")
	settings.call("choose", GameSettings.DAMAGE, "looks")
	await _crash()
	var report := _report()
	_expect(report["bodywork"] > 0.1 and report["mechanical"] == 0.0, "looks only: %s" % report)
	settings.call("choose", GameSettings.DAMAGE, "full")
	_car.call("repair")


# What the crash did waits in the garage, and in its file.
func _check_memory() -> void:
	await _crash()
	await _frames(240)
	var harm: Dictionary = _garage.call("harm")
	_expect(harm["mechanical"] > 0.1, "the garage did not hear about the crash: %s" % harm)
	var again := PlayerGarage.new(FILE)
	var kept: Dictionary = again.get("garage").call("harm")
	_expect(absf(kept["bodywork"] - harm["bodywork"]) < 0.01, "the file forgot the crash")
	_track.queue_free()
	await _frames(5)
	await _open_track()
	_expect(_report()["bodywork"] > 0.1, "the car came back as new")


func _check_workshop() -> void:
	_track.queue_free()
	PlayerCareer.file = CAREER
	PlayerCareer.follow_settings()
	var career := PlayerCareer.active()
	# The career has its own car, so it gets the same damage by hand.
	_garage = PlayerGarage.shared().get("garage")
	var life: RefCounted = career.get("life")
	await _open_track()
	_car.call("take_hit", NOSE, Vector3.BACK, 5.0)
	_garage.call("note_damage", _car)
	_track.queue_free()
	await _frames(5)

	var screen := (load(GARAGE) as PackedScene).instantiate()
	root.add_child(screen)
	await _frames(10)
	var strip: Control = screen.get("_menu").get("strip")
	var offered := func() -> bool: return strip.has_node("Conserto")
	screen.call("open_page", "")
	_expect(offered.call(), "the garage hides the workshop")
	screen.call("open_page", "repair")
	await _frames(5)
	for row in 2:
		var what: String = ["mechanical", "bodywork"][row]
		var price: int = life.call("repair_cents", _garage, what)
		var had: int = life.call("status")["balance_cents"]
		_expect(price > 0, "%s costs %d" % [what, price])
		(strip.get_child(row) as Button).pressed.emit()
		await _frames(2)
		var paid := had - int(life.call("status")["balance_cents"])
		var fixed: bool = _garage.call("harm")[what] == 0.0
		if had >= price:
			_expect(paid == price and fixed, "%s: paid %d of %d" % [what, paid, price])
		else:
			_expect(paid == 0 and not fixed, "%s was fixed on credit" % what)
			_garage.call("repair", what)
	screen.call("open_page", "")
	_expect(not offered.call(), "the workshop still wants the car")
	screen.queue_free()


func _open_track() -> void:
	_track = (load(TRACK) as PackedScene).instantiate()
	root.add_child(_track)
	_car = _track.get_node("Car")
	_car.set("player_controlled", false)
	await _frames(60)
	_start = _car.global_transform


# Drives the car into a wall across the road.
func _crash() -> void:
	_car.global_transform = _start
	_car.call("reset_car")
	_car.call("set_controls", 0.0, 0.0, 0.0, 0.0)
	await _frames(60)
	var wall := StaticBody3D.new()
	var shape := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(12, 4, 1)
	shape.shape = box
	wall.add_child(shape)
	_track.add_child(wall)
	wall.global_transform = _start * Transform3D(Basis.IDENTITY, Vector3(0, 1, -9))
	_car.linear_velocity = -_start.basis.z * CRASH_KMH / 3.6
	await _frames(150)
	wall.queue_free()
	await _frames(10)


# A thread bends the body. It takes real time, and a busy machine runs through
# the frames of a test before it is done.
func _body_drawn() -> void:
	var body := _car.get_node("Body")
	var late := Time.get_ticks_msec() + 20000
	while (body.get("_hurt") or body.get("_drawing")) and Time.get_ticks_msec() < late:
		await process_frame


# How far back the front end of the drawn body starts, m.
func _nose(paint: MeshInstance3D) -> float:
	if paint == null:
		return 0.0
	var bodywork: RefCounted = _car.get_node("Body").get("_bodywork")
	return (bodywork.call("drawn_box", paint) as AABB).position.z


func _report() -> Dictionary:
	return _car.call("damage_report")


func _frames(count: int) -> void:
	for _i in count:
		await physics_frame


func _forget() -> void:
	SaveFile.flush()
	for path: String in [CONFIG, CAREER, FILE]:
		DirAccess.remove_absolute(ProjectSettings.globalize_path(path))


func _expect(condition: bool, message: String) -> void:
	if not condition:
		_failures.append(message)


func _finish() -> void:
	if _failures.is_empty():
		print("OK: the car bends, breaks, is remembered and gets repaired")
		quit(0)
		return
	for failure in _failures:
		printerr("FAIL: ", failure)
	quit(1)
