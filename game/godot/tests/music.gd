# The soundtrack: every moment has songs, the strongest moment wins, a song left
# halfway comes back, and the choices of the player reach the right channel.
extends SceneTree

const Soundtrack := preload("res://shared/sound/soundtrack.gd")
const Buses := preload("res://shared/sound/buses.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const MOODS := ["menu", "street", "race", "chase", "party"]
const MOST_WAIT_S := 60.0

var _failures := 0
var _track: Node


func _initialize() -> void:
	GameSettings.use(GameSettings.new("user://test_music.cfg"))
	_run.call_deferred()


func _run() -> void:
	_track = Soundtrack.of(self)
	await process_frame
	_expect(Soundtrack.of(self) == _track, "there are two soundtracks")
	_check_songs()
	_track.set("silent", true)
	await _check_moments()
	await _check_round()
	_check_volume()
	await _check_sound()
	DirAccess.remove_absolute("user://test_music.cfg")
	if _failures == 0:
		print("OK: the soundtrack follows the game")
	quit(_failures)


func _check_songs() -> void:
	var songs: Array = _track.call("songs")
	_expect(songs.size() >= 12, "only %d songs" % songs.size())
	for mood: String in MOODS:
		var fit := songs.filter(func(song: Dictionary) -> bool: return mood in song["moods"])
		_expect(fit.size() >= 2, "%s has %d songs" % [mood, fit.size()])
	for song: Dictionary in songs:
		_expect(song["length"] > 60.0, "%s is too short" % song["id"])
		_expect(song["drop"] < song["length"] * 0.5, "%s takes off too late" % song["id"])


func _check_moments() -> void:
	_track.call("arrive", "menu")
	await _frames(2)
	_expect(_id() == "du-corre", "the game opens with %s" % _id())
	_expect(_track.get("_card").call("is_showing"), "nobody says what is playing")
	_track.call("arrive", "street")
	await _frames(2)
	_expect(_plays("street"), "the street plays %s" % _id())
	_track.call("want", "race", "race", 3.0)
	await _frames(2)
	_expect(_plays("race"), "the race plays %s" % _id())
	_track.call("want", "chase", "chase", 0.0)
	await _frames(2)
	_expect(_plays("chase"), "the chase plays %s" % _id())
	_track.call("want", "race", "")
	await _frames(2)
	_expect(_track.call("mood") == "chase", "the end of the race stopped the chase")
	_track.call("want", "chase", "")
	await _frames(2)
	_expect(_track.call("mood") == "street", "the street did not come back")


## Skipping goes through every song before any comes back.
func _check_round() -> void:
	_track.call("arrive", "race")
	await _frames(2)
	var fit: Array = (_track.call("songs") as Array).filter(
		func(song: Dictionary) -> bool: return "race" in song["moods"]
	)
	var heard := {}
	for _i in fit.size() * 2:
		var before := _id()
		_press("dc_next_song")
		await _frames(2)
		_expect(_id() != before, "skipping kept %s" % before)
		heard[_id()] = true
	_expect(heard.size() == fit.size(), "heard %d of %d songs" % [heard.size(), fit.size()])


func _check_volume() -> void:
	var settings := GameSettings.shared()
	var music := AudioServer.get_bus_index(Buses.MUSIC)
	settings.call("choose", GameSettings.MUSIC, "0")
	_expect(AudioServer.is_bus_mute(music), "the music does not mute")
	_expect(not AudioServer.is_bus_mute(0), "muting the music muted the game")
	settings.call("choose", GameSettings.MUSIC, "100")
	_expect(is_equal_approx(AudioServer.get_bus_volume_linear(music), 1.0), "music below full")


func _check_sound() -> void:
	var maker: RefCounted = ClassDB.instantiate(&"DcMusic")
	_expect(not maker.call("make", "no-such-song"), "made a song that does not exist")
	_expect(maker.call("make", "vao"), "could not start a song")
	_expect(not maker.call("make", "vao"), "made two songs at a time")
	var stream: AudioStreamWAV = null
	var start := Time.get_ticks_msec()
	while stream == null and Time.get_ticks_msec() - start < MOST_WAIT_S * 1000.0:
		await process_frame
		stream = maker.call("made")
	_expect(stream != null, "the song never came")
	if stream == null:
		return
	_expect(stream.stereo, "the song is not in stereo")
	_expect(stream.get_length() > 90.0, "the song has %.1f s" % stream.get_length())
	var loudest := 0
	for i in range(0, stream.data.size() - 1, 9973 * 2):
		loudest = maxi(loudest, absi(stream.data.decode_s16(i)))
	_expect(loudest > 4000, "the song is silent (%d)" % loudest)


func _id() -> String:
	return (_track.call("song") as Dictionary).get("id", "")


func _plays(mood: String) -> bool:
	return _track.call("mood") == mood and mood in (_track.call("song") as Dictionary)["moods"]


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
