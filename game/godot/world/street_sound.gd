# What the street sounds like at night and by its buskers: the beat that gets
# through the doors of the bars, the boot of a car at the meeting point, somebody
# with a guitar, and the talk of whoever stands around. The places come from the
# map (dc_world::life). The songs are the ones of the radio, but for the guitar,
# which is played by DcGuitar from its own sheets.
extends Node3D

## Order of dc_world::Tune.
enum Tune { SAMBA, ROCK, ELECTRONIC, CHATTER, BASS, GUITAR }
## Order of dc_world::When.
enum When { ALWAYS, DAY, NIGHT }

const Buses := preload("res://shared/sound/buses.gd")
const SideWork := preload("res://shared/side_work.gd")
const Soundtrack := preload("res://shared/sound/soundtrack.gd")

const BAR := &"Bar"
## What each kind of place plays.
const SONGS := {
	Tune.SAMBA: ["baile-melodico"],
	Tune.ROCK: ["turbo-rush", "ignition-chase"],
	Tune.ELECTRONIC: ["ignition-chase", "baile-melodico", "turbo-rush"],
	Tune.BASS: ["ignition-chase"],
	Tune.GUITAR: ["violao-calcada", "violao-ladeira"],
}
## Heard at once, from this far, m, and as loud as one is from this close, m.
const PLAYERS := 3
const REACH_M := {Tune.BASS: 95.0, Tune.GUITAR: 34.0}
const DOOR_REACH_M := 52.0
const SIZE_M := {Tune.BASS: 9.0, Tune.GUITAR: 4.0}
const DOOR_SIZE_M := 5.5
const LEVEL := {Tune.BASS: 1.0, Tune.GUITAR: 0.7}
const DOOR_LEVEL := 0.6
## A source keeps its player until another is this much louder.
const LOYALTY := 1.4
## The wall lets only the bass through; at the door it opens up, Hz and m.
const MUFFLED_HZ := Vector2(260.0, 1500.0)
const MUFFLED_M := Vector2(34.0, 5.0)
const FADE_S := 1.1
const LOOK_S := 0.25
## Talk is heard from people this close, m, and is full with this many. It stays
## under the engine at idle: one notices the people, and not what they say.
const TALK_M := 18.0
const TALKERS := 12.0
const TALK_LEVEL := 0.34
## Close to a source and slow, the song of the game steps back this much.
const YIELDS := 0.8
const YIELD_M := Vector2(30.0, 9.0)
const YIELD_MPS := Vector2(12.0, 4.0)
## Of a song of DcGuitar: 16 bits, twice.
const GUITAR_FRAME_BYTES := 4

@export var traffic_path: NodePath
@export var car_path: NodePath

## Set by the city: whether the night people are out.
var night := false
## Without a screen nobody listens: places are picked, but nothing is loaded.
var silent := DisplayServer.get_name() == "headless"

var _places: Array[Dictionary] = []
var _voices: Array[Voice] = []
var _talk: AudioStreamPlayer3D
var _talk_level := 0.0
var _talk_wanted := 0.0
var _look := 0.0
var _songs := {}
var _loading := {}
var _guitar: RefCounted
var _chatter: RefCounted
var _muffle := AudioEffectLowPassFilter.new()

@onready var _traffic: Node3D = get_node(traffic_path)
@onready var _car: RigidBody3D = get_node(car_path)


## One loudspeaker, and the place it stands for.
class Voice:
	var player: AudioStreamPlayer3D
	var place := {}
	var level := 0.0
	## Others are louder from here: it fades, and then takes another place.
	var leaving := false


func _ready() -> void:
	_open_bus()
	for i in PLAYERS:
		var voice := Voice.new()
		voice.player = _player()
		_voices.append(voice)
	_talk = _player()
	_talk.unit_size = 4.0
	_talk.max_distance = TALK_M * 2.0
	_talk.panning_strength = 0.5
	if not silent:
		_chatter = ClassDB.instantiate(&"DcChatter")
		_chatter.call("make", 3)


func _exit_tree() -> void:
	Soundtrack.of(get_tree()).call("step_back", 0.0)


## The places being heard: `{position, tune, song, level}`.
func heard() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for voice in _voices:
		if not voice.place.is_empty():
			var place := voice.place.duplicate()
			place["level"] = voice.level
			out.append(place)
	return out


## How loud the talk around is, 0..1.
func talk() -> float:
	return _talk_level


func _player() -> AudioStreamPlayer3D:
	var player := AudioStreamPlayer3D.new()
	player.bus = Buses.WORLD
	player.volume_linear = 0.0
	add_child(player)
	return player


# Behind a wall there is only the low end; all doors share the filter, set by the
# nearest one.
func _open_bus() -> void:
	Buses.open()
	var index := AudioServer.get_bus_index(BAR)
	if index < 0:
		AudioServer.add_bus()
		index = AudioServer.bus_count - 1
		AudioServer.set_bus_name(index, BAR)
		AudioServer.set_bus_send(index, Buses.WORLD)
	while AudioServer.get_bus_effect_count(index) > 0:
		AudioServer.remove_bus_effect(index, 0)
	_muffle.cutoff_hz = MUFFLED_HZ.x
	_muffle.db = AudioEffectFilter.FILTER_12DB
	AudioServer.add_bus_effect(index, _muffle)


## What DcGuitar handed over in pieces, going round and round. On any thread.
static func guitar_song(pieces: Array[PackedByteArray]) -> AudioStreamWAV:
	var bytes := PackedByteArray()
	for piece in pieces:
		bytes.append_array(piece)
	if bytes.is_empty():
		return null
	var song := AudioStreamWAV.new()
	song.format = AudioStreamWAV.FORMAT_16_BITS
	song.stereo = true
	song.data = bytes
	song.loop_mode = AudioStreamWAV.LOOP_FORWARD
	song.loop_end = bytes.size() / GUITAR_FRAME_BYTES
	return song


func _process(delta: float) -> void:
	if _places.is_empty() and not _read_places():
		return
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	var at := camera.global_position
	_look -= delta
	if _look <= 0.0:
		_look = LOOK_S
		_hand_out(at)
		_listen_to_people(at)
	_load()
	var step := delta / FADE_S
	var door := INF
	for voice in _voices:
		var on := _is_open(voice.place) and _songs.has(voice.place["song"]) and not voice.leaving
		var goal := _gain(voice.place) if on else 0.0
		voice.level = move_toward(voice.level, goal, step)
		voice.player.volume_linear = voice.level
		if on and voice.place["indoors"]:
			door = minf(door, at.distance_to(voice.place["position"]))
	var near := clampf(inverse_lerp(MUFFLED_M.x, MUFFLED_M.y, door), 0.0, 1.0)
	# The ear hears in ratios here too.
	_muffle.cutoff_hz = MUFFLED_HZ.x * pow(MUFFLED_HZ.y / MUFFLED_HZ.x, near)
	_talk_level = move_toward(_talk_level, _talk_wanted, step)
	_talk.volume_linear = _talk_level * TALK_LEVEL
	Soundtrack.of(get_tree()).call("step_back", YIELDS * _closeness())


func _read_places() -> bool:
	if not bool(_traffic.call("is_open")):
		return false
	for source: Dictionary in _traffic.call("sources"):
		var names: Array = SONGS.get(source["tune"], [])
		if names.is_empty():
			continue
		var at: Vector3 = source["position"]
		# The same place always plays the same, and starts somewhere of its own.
		var draw := absi(int(at.x * 13.0) ^ int(at.z * 7.0))
		source["song"] = names[draw % names.size()]
		source["shift_s"] = float(draw % 97)
		_places.append(source)
	return true


func _is_open(place: Dictionary) -> bool:
	if place.is_empty():
		return false
	match int(place["when"]):
		When.DAY:
			return not night
		When.NIGHT:
			return night
	return true


func _reach(place: Dictionary) -> float:
	return DOOR_REACH_M if place["indoors"] else float(REACH_M.get(place["tune"], 40.0))


func _size(place: Dictionary) -> float:
	return DOOR_SIZE_M if place["indoors"] else float(SIZE_M.get(place["tune"], 5.0))


func _gain(place: Dictionary) -> float:
	return DOOR_LEVEL if place["indoors"] else float(LEVEL.get(place["tune"], 0.8))


# The loudest open places from here get the players, and one keeps its own while
# it can: an open boot in the street beats three bars behind their walls.
func _hand_out(at: Vector3) -> void:
	var found: Array[Dictionary] = []
	for place in _places:
		var gap := at.distance_to(place["position"])
		if gap < _reach(place) and _is_open(place):
			var loud := _size(place) * _gain(place) / maxf(gap, 1.0)
			for voice in _voices:
				if voice.place == place:
					loud *= LOYALTY
			found.append({"loud": loud, "place": place})
	found.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a["loud"] > b["loud"])
	var wanted: Array = found.slice(0, PLAYERS).map(
		func(n: Dictionary) -> Dictionary: return n["place"]
	)
	for voice in _voices:
		voice.leaving = voice.place not in wanted
		if not voice.leaving:
			wanted.erase(voice.place)
		elif not voice.place.is_empty() and voice.level <= 0.0:
			voice.player.stop()
			voice.place = {}
	for voice in _voices:
		if voice.place.is_empty() and not wanted.is_empty():
			_give(voice, wanted.pop_front())


func _give(voice: Voice, place: Dictionary) -> void:
	voice.place = place
	voice.level = 0.0
	voice.leaving = false
	var player := voice.player
	player.global_position = place["position"]
	player.max_distance = _reach(place) * 1.15
	player.unit_size = _size(place)
	player.bus = BAR if place["indoors"] else Buses.WORLD
	_start(voice)


# The music was already going when the player came.
func _start(voice: Voice) -> void:
	var stream: AudioStream = _songs.get(voice.place["song"])
	if stream == null or silent:
		return
	voice.player.stream = stream
	var clock := Time.get_ticks_msec() / 1000.0 + float(voice.place["shift_s"])
	voice.player.play(fposmod(clock, stream.get_length()))


# --- Songs, one at a time and off the main thread


func _load() -> void:
	if silent:
		for voice in _voices:
			if not voice.place.is_empty():
				_songs[voice.place["song"]] = null
		return
	if _chatter != null:
		_talk.stream = _chatter.call("made")
		if _talk.stream != null:
			_chatter = null
			_talk.play()
	if not _loading.is_empty():
		if not _is_loaded():
			return
		_songs[_loading["song"]] = (_loading["box"] as Array)[0]
		for voice in _voices:
			if voice.place.get("song", "") == _loading["song"]:
				_start(voice)
		_loading = {}
		return
	for voice in _voices:
		if not voice.place.is_empty() and not _songs.has(voice.place["song"]):
			_fetch(voice.place["song"])
			return


func _is_loaded() -> bool:
	if _loading.has("task"):
		return (_loading["task"] as SideWork.Work).is_done()
	# One piece per frame, put together elsewhere.
	var piece: PackedByteArray = _guitar.call("piece")
	if not piece.is_empty():
		(_loading["pieces"] as Array[PackedByteArray]).append(piece)
	elif not bool(_guitar.call("is_playing")):
		var box: Array = _loading["box"]
		var pieces: Array[PackedByteArray] = _loading["pieces"]
		_loading["task"] = SideWork.begin(func() -> void: box.append(guitar_song(pieces)))
	return false


# In a bar the same song goes round and round, and so does a busker's.
func _fetch(id: String) -> void:
	if id in SONGS[Tune.GUITAR]:
		if _guitar == null:
			_guitar = ClassDB.instantiate(&"DcGuitar")
		if _guitar.call("make", id):
			var pieces: Array[PackedByteArray] = []
			_loading = {"song": id, "box": [], "pieces": pieces}
		else:
			_songs[id] = null
		return
	var box := []
	var song := {"id": id, "loop": true, "loop_start": 0.0}
	var task := SideWork.begin(func() -> void: box.append(Soundtrack.read_song(song)))
	_loading = {"song": id, "box": box, "task": task}


# --- Who talks, and who listens


func _listen_to_people(at: Vector3) -> void:
	var around: Vector4 = _traffic.call("talk_around", at, TALK_M)
	_talk_wanted = clampf(sqrt(around.w / TALKERS), 0.0, 1.0)
	if around.w <= 0.0:
		return
	var there := Vector3(around.x, around.y + 1.5, around.z)
	# The middle of the group moves as the player does: it must not jump.
	var share := 0.35 if _talk_level > 0.02 else 1.0
	_talk.global_position = _talk.global_position.lerp(there, share)


# How much the player came to hear a place: near one, and slowly.
func _closeness() -> float:
	var most := 0.0
	for voice in _voices:
		if voice.place.is_empty() or not _is_open(voice.place):
			continue
		var gap := _car.global_position.distance_to(voice.place["position"])
		most = maxf(most, clampf(inverse_lerp(YIELD_M.x, YIELD_M.y, gap), 0.0, 1.0))
	var speed := _car.linear_velocity.length()
	return most * clampf(inverse_lerp(YIELD_MPS.x, YIELD_MPS.y, speed), 0.0, 1.0)
