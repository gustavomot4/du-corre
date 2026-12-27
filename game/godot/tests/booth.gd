# Headless test of the photo booth of the garage: every slot either has a picture or says
# it has none, the same car in the same clothes is the same picture, the page on the
# screen comes first, what was dropped is not taken, reading leaves threads for the others,
# and a game that quits while the cars are still being read ends. Nothing is drawn without
# a window, so the pictures stay empty.
# Run: godot --headless --path godot --script res://tests/booth.gd
extends SceneTree

const PhotoBooth := preload("res://garage/photo_booth.gd")
const Shots := preload("res://garage/photo_booth_shots.gd")
const Poser := preload("res://garage/photo_booth_car.gd")
const PlayerGarage := preload("res://shared/garage/player_garage.gd")
const Models := preload("res://cars/models.gd")
## The longest wait for the pictures of a page, cars still to be read included, ms.
const PATIENCE_MS := 40000

var _garage: RefCounted
var _booth: PhotoBooth
## In the order they were taken.
var _taken: Array[Texture2D] = []
var _failures: Array[String] = []


func _initialize() -> void:
	PlayerGarage.file = ""
	_garage = PlayerGarage.shared().get("garage")
	if _garage == null:
		_failures.append("class DcGarage is not registered; was the extension built and imported?")
		_finish()
		return
	_run.call_deferred()


func _run() -> void:
	_booth = PhotoBooth.new()
	root.add_child(_booth)
	_booth.setup(_garage)
	_booth.developed.connect(func(picture: Texture2D) -> void: _taken.append(picture))
	await _check_slots()
	await _check_album()
	await _check_order()
	await _check_groups_and_cars()
	_leave_in_a_hurry()
	# Long enough to get to work, and far from enough to end it.
	var most := maxi(int(OS.get_processor_count() * Poser.MOST_THREADS), 1)
	for i in 3:
		await process_frame
		var busy := Poser._jobs.values().filter(func(job) -> bool: return not job.is_done())
		_expect(busy.size() <= most, "%d files are being read at once" % busy.size())
	_finish()


func _check_slots() -> void:
	var asked: Array[Texture2D] = []
	for slot: String in _garage.call("slots"):
		var has: bool = _booth.has_picture(slot)
		_expect(has != (slot in Shots.UNSEEN), "nobody decided about the picture of %s" % slot)
		var stock := _booth.of_part(slot, "")
		_expect((stock != null) == has, "%s says %s and gives %s" % [slot, has, stock])
		if not has:
			continue
		var size := PhotoBooth.WHEEL if _booth.is_cut_out(slot, "") else PhotoBooth.CARD
		_expect(Vector2i(stock.get_size()) == size, "%s is %s" % [slot, stock.get_size()])
		asked.append(stock)
		for part: Dictionary in _garage.call("shelf", slot):
			var picture := _booth.of_part(slot, part["id"])
			_expect(picture not in asked, "%s looks like another part" % part["id"])
			asked.append(picture)
	_expect(_taken.is_empty(), "a picture was ready before the frame ended")
	await _wait()
	_expect(_taken.size() == asked.size(), "%d of %d pictures" % [_taken.size(), asked.size()])
	_expect(asked.all(func(one: Texture2D) -> bool: return one in _taken), "a picture is missing")


# What cannot be seen in a picture does not make another one.
func _check_album() -> void:
	_taken.clear()
	var front := _booth.of_part("front", "")
	var wheel := _booth.of_part("wheels", "")
	_garage.call("install", "engine", (_garage.call("shelf", "engine")[0] as Dictionary)["id"])
	_expect(_booth.of_part("front", "") == front, "an engine changed the picture of the bumper")
	_garage.call("install", "hood", (_garage.call("shelf", "hood")[0] as Dictionary)["id"])
	_expect(_booth.of_part("front", "") != front, "a bonnet did not change the picture around it")
	_expect(_booth.of_part("wheels", "") == wheel, "a bonnet changed the picture of the wheel")
	_garage.call("install", "hood", "")
	_expect(_booth.of_part("front", "") == front, "the same car makes two pictures")
	await _wait()
	_expect(_taken.size() == 1, "%d pictures where one was new" % _taken.size())


func _check_order() -> void:
	_taken.clear()
	var paint: Array = _garage.call("chart", "body")
	_garage.call("set_tint", "body", (paint[1] as Dictionary)["id"])
	var dropped := _booth.of_part("rear", "")
	_booth.forget()
	_expect(_booth.waiting() == 0, "%d pictures wait after forget" % _booth.waiting())
	var old: Array[Texture2D] = []
	for slot: String in ["skirts", "flares", "hood"]:
		old.append(_booth.of_part(slot, ""))
	await process_frame
	var fresh := _booth.of_part("roof", "")
	await _wait()
	_expect(_taken.size() == old.size() + 1, "took %d pictures" % _taken.size())
	_expect(_taken.find(fresh) < _taken.find(old[1]), "the page that is gone came first")
	_expect(dropped not in _taken, "took a picture that was dropped")
	_expect(_booth.of_part("rear", "") == dropped, "forgot which picture was dropped")
	await _wait()
	_expect(dropped in _taken, "a picture that was dropped never comes back")


func _check_groups_and_cars() -> void:
	_taken.clear()
	var asked := {}
	for group: String in Shots.GROUPS:
		asked[_booth.of_group(group)] = group
	for car: Dictionary in _garage.call("cars"):
		asked[_booth.of_car(car["id"])] = car["id"]
	await _wait()
	for picture: Texture2D in asked:
		_expect(picture in _taken, "no picture of %s" % asked[picture])


func _leave_in_a_hurry() -> void:
	Models._kept.clear()
	_garage.call("set_tint", "body", "")
	for car: Dictionary in _garage.call("cars"):
		_booth.of_car(car["id"])


func _wait() -> void:
	var began := Time.get_ticks_msec()
	while _booth.waiting() > 0 and Time.get_ticks_msec() - began < PATIENCE_MS:
		await process_frame
	_expect(_booth.waiting() == 0, "%d pictures were never taken" % _booth.waiting())


func _expect(condition: bool, message: String) -> void:
	if not condition:
		_failures.append(message)


func _finish() -> void:
	if _failures.is_empty():
		print("OK: the photo booth has a picture of all that can be seen")
		quit(0)
		return
	for failure in _failures:
		printerr("FAIL: ", failure)
	quit(1)
