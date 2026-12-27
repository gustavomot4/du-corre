# The songs of the game. Lives over the scenes, so the music goes on while they
# change. Each scene says what the moment is with `want`, and the strongest moment
# picks the song: a chase beats a race, and a race beats the place.
#
# The songs are recordings, kept outside the repository: tools/music prepares them
# from game/data/music/songs.toml. Without them the game runs without music.
extends Node

## A song has just come in.
signal started(song: Dictionary)

const Buses := preload("res://shared/sound/buses.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const SongCard := preload("res://shared/sound/song_card.gd")

const NAME := "Soundtrack"
const FOLDER := "res://../../generated/music/"
const LIST := "songs.json"
const NEXT := "dc_next_song"
## From the weakest to the strongest.
const LAYERS := ["place", "race", "chase", "end"]
## How loud each moment is next to the engine, and how fast it takes over, s.
const GAINS := {
	"intro": 1.3,
	"menu": 1.3,
	"garage": 1.0,
	"night": 0.85,
	"day": 0.95,
	"race": 1.2,
	"story": 1.2,
	"chase": 1.3,
	"defeat": 1.3,
}
const FADES := {
	"intro": 0.4,
	"menu": 1.2,
	"garage": 1.6,
	"night": 2.4,
	"day": 2.4,
	"race": 0.5,
	"story": 0.5,
	"chase": 0.25,
	"defeat": 0.3,
}
## Moments that come without a warning, and always have a song waiting.
const AHEAD := ["menu", "night", "day", "race", "chase", "defeat", "story", "garage"]
const SKIP_S := 0.35
## Somebody else has the floor: how fast the song leaves and comes back, s.
const HUSH_S := 0.25
## The game is paused: the song steps back.
const PAUSED_GAIN := 0.45
## A song left halfway goes on from there if the moment comes back.
const RESUMES := ["menu", "garage", "night", "day"]

## Without a screen nobody is listening: songs are picked, but not loaded.
var silent := DisplayServer.get_name() == "headless"
## It is night in the street, which has a theme of its own.
var late := false

var _songs: Array[Dictionary] = []
var _opened := false
var _wants := {}
var _leads := {}
var _mood := ""
var _song := {}
## Songs still to come for each moment, in the order of the draw.
var _queues := {}
## Loaded ahead for each moment: {song, stream}.
var _ready_for := {}
var _loading := {}
## Where a song was left: {song, stream, at_s}.
var _left := {}
var _players: Array[AudioStreamPlayer] = []
var _front := 0
var _fade_s := 1.0
## Somebody else plays close by: 1 leaves this song silent.
var _aside := 0.0
var _hushed := false
var _card: SongCard
var _settings: RefCounted


## The one soundtrack, created the first time somebody asks for it.
static func of(tree: SceneTree) -> Node:
	if tree.root.has_meta(NAME):
		return tree.root.get_meta(NAME)
	var made: Node = (load("res://shared/sound/soundtrack.gd") as GDScript).new()
	made.name = NAME
	tree.root.set_meta(NAME, made)
	# The root is busy while a scene comes in.
	tree.root.add_child.call_deferred(made)
	return made


func _init() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	Buses.open()
	_songs.assign(_read_list())
	for i in 2:
		var player := AudioStreamPlayer.new()
		player.bus = Buses.MUSIC
		player.volume_linear = 0.0
		_players.append(player)
		add_child(player)
	_card = SongCard.new()
	add_child(_card)


func _ready() -> void:
	_settings = GameSettings.shared()
	_settings.connect("changed", _on_setting_changed)
	_on_setting_changed(GameSettings.MUSIC)


func _exit_tree() -> void:
	if _loading.has("task"):
		WorkerThreadPool.wait_for_task_completion(_loading["task"])
	if _settings != null and _settings.is_connected("changed", _on_setting_changed):
		_settings.disconnect("changed", _on_setting_changed)


## Says what moment a layer is living, or "" for none. With `lead_s`, the song
## enters so that its strongest part falls that many seconds from now.
func want(layer: String, mood_now: String, lead_s := -1.0) -> void:
	if _wants.get(layer, "") == mood_now:
		return
	_wants[layer] = mood_now
	_leads[mood_now] = lead_s
	if not mood_now.is_empty() and layer != "end":
		# Whoever is running again has not lost anything yet.
		_wants.erase("end")


## A new place opens: whatever was going on in the last one is over.
func arrive(mood_now: String) -> void:
	_wants = {"place": mood_now}


## The title screen: the first time it opens the game, with the overture, until the
## player touches something.
func open() -> void:
	arrive("menu" if _opened else "intro")
	_opened = true


## The player is there: the overture gives way to the song of the menu.
func greet() -> void:
	if _wants.get("place", "") == "intro":
		arrive("menu")


## It went wrong: a short farewell over everything, and then the street again.
func mourn() -> void:
	_wants.erase("end")
	want("end", "defeat")


## The song of the street makes room for music that comes from a place, from 0 to
## 1. A race or a chase never does.
func step_back(share: float) -> void:
	_aside = share


## The film of a loading brings its own song: this one stops where it is, and nothing new
## comes in until the film is over.
func hush(on: bool) -> void:
	_hushed = on
	for player in _players:
		if not on:
			player.stream_paused = false


## The moment being played.
func mood() -> String:
	return _mood


## The song being played: id, title, moods, radio, loop, loop_start, length and drop.
func song() -> Dictionary:
	return _song


## Every song there is.
func songs() -> Array[Dictionary]:
	return _songs


## Leaves this song for another one of the same moment.
func skip() -> void:
	greet()
	if _mood.is_empty() or _songs.filter(_fits.bind(_mood)).size() < 2:
		return
	_leads[_mood] = -1.0
	_fade_s = SKIP_S
	_bring(_mood)


func _unhandled_input(event: InputEvent) -> void:
	if InputMap.has_action(NEXT) and event.is_action_pressed(NEXT):
		get_viewport().set_input_as_handled()
		skip()


func _process(delta: float) -> void:
	if _hushed:
		_load_ahead()
		for player in _players:
			player.volume_linear = move_toward(player.volume_linear, 0.0, delta / HUSH_S)
			player.stream_paused = player.volume_linear <= 0.0
		return
	# Scenes may change their mind while they open; only the last word counts.
	_follow()
	_load_ahead()
	var level: float = GAINS.get(_mood, 1.0) * (PAUSED_GAIN if get_tree().paused else 1.0)
	if _mood == "night" or _mood == "day":
		level *= 1.0 - _aside
	for i in _players.size():
		var player := _players[i]
		var goal := level if i == _front and not _mood.is_empty() else 0.0
		var step := delta * maxf(level, 0.2) / _fade_s
		player.volume_linear = move_toward(player.volume_linear, goal, step)
		if i != _front and player.playing and player.volume_linear <= 0.0:
			player.stop()
	if silent or _song.is_empty() or _loading.get("play", false):
		return
	var front := _players[_front]
	if not front.playing and not front.stream_paused:
		_go_on()


# A song came to its end. The ones that open and close something play only once.
func _go_on() -> void:
	match _mood:
		"intro":
			greet()
		"defeat":
			_wants.erase("end")
		_:
			_bring(_mood)


func _follow() -> void:
	var wanted := ""
	for layer: String in LAYERS:
		var mood_now: String = _wants.get(layer, "")
		if not mood_now.is_empty():
			wanted = mood_now
	if wanted == "street":
		wanted = "night" if late else "day"
	if wanted == _mood:
		return
	if RESUMES.has(_mood) and _players[_front].playing:
		var at := _players[_front].get_playback_position()
		_left[_mood] = {"song": _song, "stream": _players[_front].stream, "at_s": at}
	var before := _mood
	_mood = wanted
	if _mood.is_empty():
		return
	_fade_s = FADES[_mood]
	# A song that is also for this moment does not need to stop.
	if not _song.is_empty() and RESUMES.has(before) and RESUMES.has(_mood) and _fits(_song, _mood):
		return
	if _left.has(_mood):
		var left: Dictionary = _left[_mood]
		_left.erase(_mood)
		_start(left["song"], left["stream"], left["at_s"])
		return
	_bring(_mood)


## Starts the next song of a moment, or as soon as it is loaded.
func _bring(mood_now: String) -> void:
	if silent:
		_start(_draw(mood_now), null, 0.0)
		return
	if not _ready_for.has(mood_now):
		_loading["play"] = true
		return
	var next: Dictionary = _ready_for[mood_now]
	_ready_for.erase(mood_now)
	if _is_on(next["song"]) and _songs.filter(_fits.bind(mood_now)).size() > 1:
		# Loaded before it came on by another way.
		(_queues[mood_now] as Array).push_back(next["song"])
		_loading["play"] = true
		return
	var lead: float = _leads.get(mood_now, -1.0)
	var drop: float = next["song"].get("drop", 0.0)
	if mood_now == "chase" and lead < 0.0:
		# Nobody waits for an introduction with a siren behind.
		lead = 0.0
	_leads[mood_now] = -1.0
	_start(next["song"], next["stream"], maxf(0.0, drop - lead) if lead >= 0.0 else 0.0)


func _start(song_now: Dictionary, stream: AudioStream, at_s: float) -> void:
	if song_now.is_empty():
		return
	_song = song_now
	if stream != null:
		_front = 1 - _front
		var player := _players[_front]
		player.stream = stream
		player.volume_linear = 0.0
		player.play(at_s)
	if song_now["radio"]:
		_card.show_song(song_now, _mood in ["menu", "garage"])
	started.emit(song_now)


## Keeps one song loaded for each moment, the current one first.
func _load_ahead() -> void:
	if silent or _songs.is_empty():
		return
	if _loading.has("song"):
		if not WorkerThreadPool.is_task_completed(_loading["task"]):
			return
		WorkerThreadPool.wait_for_task_completion(_loading["task"])
		var stream: AudioStream = (_loading["box"] as Array)[0]
		if stream == null:
			push_warning("soundtrack: could not read %s" % _loading["song"]["id"])
			_songs.erase(_loading["song"])
		else:
			_ready_for[_loading["mood"]] = {"song": _loading["song"], "stream": stream}
		var play: bool = _loading.get("play", false)
		_loading = {}
		if play:
			if _ready_for.has(_mood):
				_bring(_mood)
			else:
				_loading["play"] = true
		return
	var order: Array = [_mood] + AHEAD
	for mood_now: String in order:
		if mood_now.is_empty() or _ready_for.has(mood_now):
			continue
		_load(mood_now)
		return


func _load(mood_now: String) -> void:
	var next := _draw(mood_now)
	if next.is_empty():
		_ready_for[mood_now] = {"song": {}, "stream": null}
		return
	_loading["mood"] = mood_now
	_loading["song"] = next
	var box := []
	_loading["box"] = box
	_loading["task"] = WorkerThreadPool.add_task(func() -> void: box.append(read_song(next)))


## A song ready to play, which takes a moment. Null when it is not there.
static func read_song(song_now: Dictionary) -> AudioStreamOggVorbis:
	var path := ProjectSettings.globalize_path(FOLDER + str(song_now["id"]) + ".ogg")
	if not FileAccess.file_exists(path):
		return null
	var stream := AudioStreamOggVorbis.load_from_file(path)
	if stream != null:
		stream.loop = song_now["loop"]
		stream.loop_offset = song_now["loop_start"]
	return stream


static func _read_list() -> Array:
	var path := ProjectSettings.globalize_path(FOLDER + LIST)
	if not FileAccess.file_exists(path):
		return []
	var list: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	return list if list is Array else []


## The next song of a moment: its theme, and then the radio in any order. Every one
## plays once before any comes back.
func _draw(mood_now: String) -> Dictionary:
	var queue: Array = _queues.get(mood_now, [])
	if queue.is_empty():
		queue = _songs.filter(_fits.bind(mood_now))
		queue.shuffle()
		queue.sort_custom(
			func(a: Dictionary, b: Dictionary) -> bool: return not a["radio"] and b["radio"]
		)
		_queues[mood_now] = queue
	if queue.is_empty():
		return {}
	# A song goes on from one moment into another, whose draw may have it next.
	if _is_on(queue[0]):
		if queue.size() == 1:
			var others := _songs.filter(_fits.bind(mood_now)).filter(
				func(other: Dictionary) -> bool: return not _is_on(other)
			)
			return queue.pop_front() if others.is_empty() else others.pick_random()
		queue.push_back(queue.pop_front())
	return queue.pop_front()


func _is_on(song_now: Dictionary) -> bool:
	return song_now.get("id", "") == _song.get("id", "")


func _fits(song_now: Dictionary, mood_now: String) -> bool:
	return mood_now in song_now["moods"]


func _on_setting_changed(key: String) -> void:
	if key == GameSettings.MUSIC:
		Buses.set_share(Buses.MUSIC, float(str(_settings.call("value", key))) / 100.0)
