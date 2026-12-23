# The soundtrack: every moment has its song, the strongest moment wins, a song left
# halfway comes back, the overture and the farewell play only once, and the choices
# of the player reach the right channel. The recordings are not in the repository:
# the list is invented here, and the real one is checked when it is there.
extends SceneTree

const Soundtrack := preload("res://shared/sound/soundtrack.gd")
const Buses := preload("res://shared/sound/buses.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const MOODS := ["intro", "menu", "garage", "night", "day", "race", "chase", "story", "defeat"]
const ONCE := ["intro", "defeat"]
const RADIO := ["menu", "day", "night"]
const RADIO_SONGS := 3

var _failures := 0
var _track: Node


func _initialize() -> void:
	GameSettings.use(GameSettings.new("user://test_music.cfg"))
	_run.call_deferred()


func _run() -> void:
	_track = Soundtrack.of(self)
	await process_frame
	_expect(Soundtrack.of(self) == _track, "there are two soundtracks")
	_check_recordings()
	_track.set("silent", true)
	_stock()
	await _check_opening()
	await _check_moments()
	await _check_farewell()
	await _check_round()
	_check_volume()
	DirAccess.remove_absolute("user://test_music.cfg")
	if _failures == 0:
		print("OK: the soundtrack follows the game")
	quit(_failures)


func _check_recordings() -> void:
	var songs: Array = _track.call("songs")
	if songs.is_empty():
		print("  no recordings here: see tools/music")
		return
	for mood: String in MOODS:
		var fit := songs.filter(func(song: Dictionary) -> bool: return mood in song["moods"])
		_expect(not fit.is_empty(), "%s has no song" % mood)
	for song: Dictionary in songs:
		var stream := Soundtrack.read_song(song)
		if stream == null:
			_expect(false, "%s cannot be read" % song["id"])
			continue
		_expect(absf(stream.get_length() - song["length"]) < 0.1, "%s was cut" % song["id"])
		_expect(song["drop"] < song["length"] * 0.5, "%s takes off too late" % song["id"])
		_expect(stream.loop == song["loop"], "%s does not know how to end" % song["id"])
		if song["loop"]:
			var turn: float = song["length"] - stream.loop_offset
			_expect(turn > 60.0, "%s goes round every %.0f s" % [song["id"], turn])
	print("  %d recordings" % songs.size())


# One theme for each moment, and a few songs of the radio.
func _stock() -> void:
	var songs: Array[Dictionary] = []
	for mood: String in MOODS:
		if mood != "day":
			songs.append(_song(mood, [mood], false, mood not in ONCE))
	for i in RADIO_SONGS:
		songs.append(_song("radio-%d" % i, RADIO, true, false))
	_track.set("_songs", songs)
	_track.set("_queues", {})


func _song(id: String, moods: Array, radio: bool, loop: bool) -> Dictionary:
	return {
		"id": id,
		"title": id,
		"moods": moods,
		"radio": radio,
		"loop": loop,
		"loop_start": 0.0,
		"drop": 10.0,
		"length": 100.0,
	}


func _check_opening() -> void:
	_track.call("open")
	await _frames(2)
	_expect(_id() == "intro", "the game opens with %s" % _id())
	_track.call("greet")
	await _frames(2)
	_expect(_id() == "menu", "after the overture comes %s" % _id())
	_track.call("greet")
	_track.call("open")
	await _frames(2)
	_expect(_id() == "menu", "the overture plays twice")
	_expect(not _track.get("_card").call("is_showing"), "the theme is announced as radio")


func _check_moments() -> void:
	_track.call("arrive", "garage")
	await _frames(2)
	_expect(_id() == "garage", "the garage plays %s" % _id())
	_track.call("arrive", "street")
	await _frames(2)
	_expect(_track.call("mood") == "day" and _song_now()["radio"], "the day plays %s" % _id())
	_expect(_track.get("_card").call("is_showing"), "nobody says what the radio plays")
	var before := _id()
	_track.set("late", true)
	await _frames(2)
	_expect(_track.call("mood") == "night" and _id() == before, "the night cut a song short")
	_press("dc_next_song")
	await _frames(2)
	_expect(_id() == "night", "the night has %s for a theme" % _id())
	_track.call("want", "race", "race", 3.0)
	await _frames(2)
	_expect(_id() == "race", "the race plays %s" % _id())
	_track.call("want", "chase", "chase", 0.0)
	await _frames(2)
	_expect(_id() == "chase", "the chase plays %s" % _id())
	_track.call("want", "race", "")
	await _frames(2)
	_expect(_track.call("mood") == "chase", "the end of the race stopped the chase")
	_track.call("want", "chase", "")
	await _frames(2)
	_expect(_track.call("mood") == "night", "the street did not come back")
	_track.call("want", "race", "story", 3.0)
	await _frames(2)
	_expect(_id() == "story", "the boss plays %s" % _id())
	_track.call("want", "race", "")


func _check_farewell() -> void:
	_track.call("mourn")
	await _frames(2)
	_expect(_id() == "defeat", "defeat plays %s" % _id())
	_track.call("_go_on")
	await _frames(2)
	_expect(_track.call("mood") == "night", "defeat goes on after its song")
	_track.call("mourn")
	await _frames(2)
	_track.call("want", "chase", "chase", 0.0)
	await _frames(2)
	_track.call("want", "chase", "")
	await _frames(2)
	_expect(_track.call("mood") == "night", "defeat came back after a chase")


## Skipping goes through every song before any comes back, and a moment with a single
## song keeps it.
func _check_round() -> void:
	_track.call("arrive", "menu")
	await _frames(2)
	var heard := {}
	for _i in (RADIO_SONGS + 1) * 2:
		var before := _id()
		_press("dc_next_song")
		await _frames(2)
		_expect(_id() != before, "skipping kept %s" % before)
		heard[_id()] = true
	_expect(heard.size() == RADIO_SONGS + 1, "heard %d songs" % heard.size())
	# The same when the song came along from another moment.
	for i in RADIO_SONGS * 8:
		_track.call("arrive", "street" if i % 2 == 0 else "menu")
		await _frames(2)
		var before := _id()
		_press("dc_next_song")
		await _frames(2)
		_expect(_id() != before, "skipping after a move kept %s" % before)
	_track.call("arrive", "garage")
	await _frames(2)
	_press("dc_next_song")
	await _frames(2)
	_expect(_id() == "garage", "skipping left the garage without its song")


func _check_volume() -> void:
	var settings := GameSettings.shared()
	var music := AudioServer.get_bus_index(Buses.MUSIC)
	settings.call("choose", GameSettings.MUSIC, "0")
	_expect(AudioServer.is_bus_mute(music), "the music does not mute")
	_expect(not AudioServer.is_bus_mute(0), "muting the music muted the game")
	settings.call("choose", GameSettings.MUSIC, "100")
	_expect(is_equal_approx(AudioServer.get_bus_volume_linear(music), 1.0), "music below full")


func _song_now() -> Dictionary:
	return _track.call("song")


func _id() -> String:
	return _song_now().get("id", "")


func _press(action: String) -> void:
	if not InputMap.has_action(action):
		InputMap.add_action(action)
	var event := InputEventAction.new()
	event.action = action
	event.pressed = true
	Input.parse_input_event(event)


func _frames(count: int) -> void:
	for _i in count:
		await process_frame


func _expect(ok: bool, message: String) -> void:
	if not ok:
		_failures += 1
		push_error("music: " + message)
