# The loading screen: the shots of its film fit together and the cars take the parts they
# show, every loading opens at another take, leaves on the beat without a longer wait, and
# whoever skips it still finds the curtain. The film itself is not in the repository.
# Nor may a shader of the city hold what once kept the game from ever opening.
extends SceneTree

const Curtain := preload("res://world/opening_curtain.gd")
const Film := preload("res://loading/loading_film.gd")
const Frames := preload("res://loading/film_frames.gd")
const Reel := preload("res://loading/reel.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")
## What the plain curtain takes to go away, s.
const PLAIN_S := Curtain.FADE_S
const WAIT_S := 8.0
const PICTURES := "user://loading_test.jpgs"
const STREETS := "res://world/"

var _failures := 0


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	_check_shots()
	_check_cars()
	_check_takes()
	_check_shaders()
	await _check_pictures()
	await _check_beat()
	await _check_curtain()
	await _check_skip()
	if _failures == 0:
		print("OK: the loading film opens, keeps the beat and leaves on time")
	quit(_failures)


func _check_shots() -> void:
	var beat := 0.0
	for shot: Dictionary in Reel.SHOTS:
		_expect(is_equal_approx(shot["from"], beat), "there is a hole at beat %.2f" % beat)
		beat += float(shot["beats"])
	_expect(is_equal_approx(beat, Reel.LENGTH), "the film ends at beat %.2f" % beat)
	for take in int(Reel.LENGTH / Reel.TAKE):
		var at := take * Reel.TAKE
		_expect(Reel.shot_at(at)["from"] == at, "take %d opens in the middle of a shot" % take)


func _check_cars() -> void:
	for who: String in Reel.LOOKS:
		var spec: Dictionary = Reel.LOOKS[who]
		var garage := ClassDB.instantiate("DcGarage") as RefCounted
		garage.call("drive", spec["car"])
		for part: String in spec["parts"]:
			var fits := bool(garage.call("install", part.get_slice("/", 0), part))
			_expect(fits, "%s does not take %s" % [spec["car"], part])


func _check_takes() -> void:
	var seen := {}
	for i in int(Reel.LENGTH / Reel.TAKE):
		seen[Film.next_take()] = true
	_expect(seen.size() == int(Reel.LENGTH / Reel.TAKE), "a take came back too early")


# A table in a shader is copied wherever it is read. With a few dozen of them, the driver of
# the graphics card took more memory than the computer has to build the walls of the city.
func _check_shaders() -> void:
	var table := RegEx.create_from_string("const\\s+\\w+\\s+(\\w+)\\s*\\[")
	var read := 0
	for file in DirAccess.get_files_at(STREETS):
		if file.get_extension() not in ["gdshader", "gdshaderinc"]:
			continue
		read += 1
		var found := table.search(FileAccess.get_file_as_string(STREETS + file))
		var which := found.get_string(1) if found != null else ""
		_expect(found == null, "%s has the table %s: choose with `i == 1 ? a : b`" % [file, which])
	_expect(read > 0, "no shader of the streets was read")


# A film of a few plain pictures, each of its own grey, in the shape of the real one.
func _check_pictures() -> void:
	var count := 40
	var ends := PackedInt64Array()
	var all := PackedByteArray()
	for i in count:
		var grey := Image.create_empty(16, 16, false, Image.FORMAT_RGB8)
		grey.fill(Color.from_hsv(0.0, 0.0, i / float(count)))
		all.append_array(grey.save_jpg_to_buffer(0.95))
		ends.append(all.size())
	var file := FileAccess.open(PICTURES, FileAccess.WRITE)
	file.store_buffer(Frames.MARK.to_ascii_buffer())
	file.store_32(count)
	file.store_buffer(ends.to_byte_array())
	file.store_buffer(all)
	file.close()
	var pictures := Frames.new()
	root.add_child(pictures)
	_expect(pictures.open(PICTURES) and pictures.count() == count, "the film does not open")
	for wanted: int in [0, 1, 2, 25, 39, 0]:
		var late := Time.get_ticks_msec() + 4000
		while pictures.shown() != wanted and Time.get_ticks_msec() < late:
			pictures.show_at(wanted / Frames.FPS)
			await process_frame
		_expect(pictures.shown() == wanted, "picture %d did not come" % wanted)
	pictures.queue_free()
	await process_frame
	DirAccess.remove_absolute(PICTURES)


func _check_beat() -> void:
	var film := Film.new()
	root.add_child(film)
	await _frames(3)
	var from := film.beat
	await _frames(60)
	var went := (film.beat - from) * Reel.BEAT_S
	_expect(absf(went - 0.5) < 0.02, "half a second of film took %.2f s" % went)
	var longest := film.leave()
	_expect(longest <= PLAIN_S, "the film holds the street for %.2f s" % longest)
	var half := film.leave() - Film.GONE_S + film.beat * Reel.BEAT_S
	half = fposmod(half / Reel.BEAT_S / Film.CUT + 0.001, 1.0)
	_expect(half < 0.01, "the film does not leave on the beat")
	await _gone(film)
	print("  leaves in %.2f s, the plain curtain in %.2f s" % [longest, PLAIN_S])


func _check_curtain() -> void:
	var curtain := _hang()
	var film: Film = curtain.film
	await _frames(20)
	_expect(film.marks.title == "Rua Augusta", "the film does not say where to")
	_expect(film.marks.credits == curtain.credits, "the film hides the credits of the map")
	_expect(Soundtrack.of(self).get("_hushed"), "two songs play at once")
	await _gone(curtain)
	_expect(not Soundtrack.of(self).get("_hushed"), "the soundtrack never came back")


func _check_skip() -> void:
	var curtain := _hang()
	var film: Film = curtain.film
	await _frames(20)
	var press := InputEventAction.new()
	press.action = "ui_accept"
	press.pressed = true
	root.push_input(press)
	_expect(root.is_input_handled(), "the key that skips also reaches the menu")
	await _gone(film)
	_expect(is_instance_valid(curtain), "skipping the film opened an unfinished street")
	_expect(not Soundtrack.of(self).get("_hushed"), "the soundtrack waits for a skipped film")
	await _gone(curtain)


func _hang() -> Curtain:
	var curtain := Curtain.new()
	curtain.title = "Rua Augusta"
	curtain.credits = PackedStringArray(["mapa"])
	curtain.film = Film.new()
	root.add_child(curtain)
	return curtain


func _frames(count: int) -> void:
	for i in count:
		await process_frame


func _gone(node: Node) -> void:
	for i in int(WAIT_S * 120.0):
		if not is_instance_valid(node):
			return
		await process_frame
	_expect(false, "it never ended")


func _expect(condition: bool, message: String) -> void:
	if not condition:
		_failures += 1
		push_error(message)
