# The songs of the game. Lives over the scenes, so the music goes on while they
# change. Each scene says what the moment is with `want`, and the strongest moment
# picks the song: a chase beats a race, and a race beats the place.
#
# The songs with voices come from tools/music, outside the repository. A missing
# one is played by DcMusic (Rust) with instruments only.
extends Node

## A song has just come in.
signal started(song: Dictionary)

const Buses := preload("res://shared/sound/buses.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const SongCard := preload("res://shared/sound/song_card.gd")

const NAME := "Soundtrack"
const FOLDER := "res://../../generated/music/"
const NEXT := "dc_next_song"
## From the weakest to the strongest.
const LAYERS := ["place", "race", "chase"]
## The first song heard when the game opens.
const THEME := "du-corre"
## How loud each moment is next to the engine, and how fast it takes over, s.
const GAINS := {"menu": 1.5, "street": 0.9, "race": 1.15, "chase": 1.2, "party": 1.15}
const FADES := {"menu": 1.2, "street": 2.4, "race": 0.5, "chase": 0.25, "party": 0.5}
## Moments that come without a warning, and always have a song waiting.
const AHEAD := ["menu", "street", "race", "chase"]
const SKIP_S := 0.35
## The game is paused: the song steps back.
const PAUSED_GAIN := 0.45
## A song left halfway goes on from there if the moment comes back.
const RESUMES := ["menu", "street"]

## Without a screen nobody is listening: songs are picked, but not loaded.
var silent := DisplayServer.get_name() == "headless"

var _songs: Array[Dictionary] = []
var _maker: RefCounted = ClassDB.instantiate(&"DcMusic")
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
	if _maker != null:
		_songs.assign(_maker.call("songs"))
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


## A new place opens: whatever was going on in the last one is over.
func arrive(mood_now: String) -> void:
	_wants = {"place": mood_now}


## The song of the street makes room for music that comes from a place, from 0 to
## 1. A race or a chase never does.
func step_back(share: float) -> void:
	_aside = share


## The moment being played.
func mood() -> String:
	return _mood


## The song being played: id, title, artist, moods, length and drop.
func song() -> Dictionary:
	return _song


## Every song there is.
func songs() -> Array[Dictionary]:
	return _songs


## Leaves this song for another one of the same moment.
func skip() -> void:
	if _mood.is_empty() or _songs.is_empty():
		return
	_leads[_mood] = -1.0
	_fade_s = SKIP_S
	_bring(_mood)


func _unhandled_input(event: InputEvent) -> void:
	if InputMap.has_action(NEXT) and event.is_action_pressed(NEXT):
		get_viewport().set_input_as_handled()
		skip()


func _process(delta: float) -> void:
	# Scenes may change their mind while they open; only the last word counts.
	_follow()
	_load_ahead()
	var level: float = GAINS.get(_mood, 1.0) * (PAUSED_GAIN if get_tree().paused else 1.0)
	if _mood == "street":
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
		_bring(_mood)


func _follow() -> void:
	var wanted := ""
	for layer: String in LAYERS:
		var mood_now: String = _wants.get(layer, "")
		if not mood_now.is_empty():
			wanted = mood_now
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
	var lead: float = _leads.get(mood_now, -1.0)
	var drop: float = next["song"]["drop"]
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
	_card.show_song(song_now, _mood == "menu")
	started.emit(song_now)


## Keeps one song loaded for each moment, the current one first.
func _load_ahead() -> void:
	if silent or _songs.is_empty():
		return
	if _loading.has("song"):
		var stream := _loaded()
		if stream == null:
			return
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
	var path := ProjectSettings.globalize_path(FOLDER + str(next["id"]) + ".ogg")
	if FileAccess.file_exists(path):
		var box := []
		_loading["box"] = box
		_loading["task"] = WorkerThreadPool.add_task(
			func() -> void: box.append(AudioStreamOggVorbis.load_from_file(path))
		)
	else:
		_maker.call("make", next["id"])


func _loaded() -> AudioStream:
	if not _loading.has("task"):
		return _maker.call("made")
	if not WorkerThreadPool.is_task_completed(_loading["task"]):
		return null
	WorkerThreadPool.wait_for_task_completion(_loading["task"])
	_loading.erase("task")
	var stream: AudioStream = (_loading["box"] as Array)[0]
	if stream == null:
		push_warning("soundtrack: could not read %s" % _loading["song"]["id"])
		_maker.call("make", _loading["song"]["id"])
	return stream


## The next song of a moment. Every one plays once before any comes back.
func _draw(mood_now: String) -> Dictionary:
	var queue: Array = _queues.get(mood_now, [])
	if queue.is_empty():
		queue = _songs.filter(_fits.bind(mood_now))
		queue.shuffle()
		if not _queues.has(mood_now):
			# The theme opens the first round.
			queue.sort_custom(
				func(a: Dictionary, b: Dictionary) -> bool:
					return a["id"] == THEME and b["id"] != THEME
			)
		elif queue.size() > 1 and queue[0]["id"] == _song.get("id", ""):
			queue.push_back(queue.pop_front())
		_queues[mood_now] = queue
	return {} if queue.is_empty() else queue.pop_front()


func _fits(song_now: Dictionary, mood_now: String) -> bool:
	return (song_now["moods"] as PackedStringArray).has(mood_now)


func _on_setting_changed(key: String) -> void:
	if key == GameSettings.MUSIC:
		Buses.set_share(Buses.MUSIC, float(str(_settings.call("value", key))) / 100.0)
