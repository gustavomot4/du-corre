# The film that covers a loading: tuned cars at full throttle, cut to the beat of its song.
# tools/loading makes it and leaves it outside the repository; without it, `is_here` says
# so and the curtain stays plain. The song leads, and the picture follows it: a scene that
# opens holds the frames back, never the sound.
extends Control

const Marks := preload("res://loading/loading_marks.gd")
const Reel := preload("res://loading/reel.gd")
const Buses := preload("res://shared/sound/buses.gd")

const FOLDER := "res://../../generated/loading/"
const FILM := "film.ogv"
const SONG := "film.wav"
const HINT := ["ENTER", "A", "PULAR"]
## Next to the songs of the owner, which are quieter.
const GAIN := 0.8
## The picture is brought back when it is this far from the song, s.
const DRIFT_S := 0.12
## It is only cut on a half beat, and is gone this much later, s.
const CUT := 0.5
const GONE_S := 0.3
const SKIPPED_S := 0.2
## The song makes way for its closing hit, s.
const HIT_S := 0.05
## The light of a cut: over the film where a take begins, and as it leaves.
const FLASH := Color(0.8, 0.88, 1.0)
const FLASH_FALL := 12.0
const TAKE_FLASH := 0.55

## The take that opens the next loading: a different one each time.
static var _next_take := -1

var marks := Marks.new()
## Where the film is, in beats of the song.
var beat := 0.0

var _picture := VideoStreamPlayer.new()
var _song := AudioStreamPlayer.new()
var _hit := AudioStreamPlayer.new()
var _light := ColorRect.new()
var _leaves_at := INF
var _started := false
var _left := false


## Whether there is a film, and somebody to watch it.
static func is_here() -> bool:
	return (
		DisplayServer.get_name() != "headless"
		and FileAccess.file_exists(_path(FILM))
		and FileAccess.file_exists(_path(SONG))
	)


static func _path(file: String) -> String:
	return ProjectSettings.globalize_path(FOLDER + file)


## The beat where the next film opens.
static func next_take() -> float:
	var takes := int(Reel.LENGTH / Reel.TAKE)
	_next_take = (randi() if _next_take < 0 else _next_take + 1) % takes
	return _next_take * Reel.TAKE


func _init() -> void:
	set_anchors_preset(Control.PRESET_FULL_RECT)
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_light.set_anchors_preset(Control.PRESET_FULL_RECT)
	_light.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_light.color = Color(FLASH, 0.0)
	marks.hint = PackedStringArray(HINT)


func _ready() -> void:
	Buses.open()
	beat = next_take()
	var frame := AspectRatioContainer.new()
	frame.set_anchors_preset(Control.PRESET_FULL_RECT)
	frame.ratio = 16.0 / 9.0
	frame.stretch_mode = AspectRatioContainer.STRETCH_COVER
	frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(frame)
	_picture.expand = true
	_picture.volume = 0.0
	_picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
	frame.add_child(_picture)
	add_child(marks)
	add_child(_light)
	for player: AudioStreamPlayer in [_song, _hit]:
		player.bus = Buses.MUSIC
		player.volume_linear = GAIN
		add_child(player)
	if is_here():
		_read()


func _read() -> void:
	var film := VideoStreamTheora.new()
	film.file = _path(FILM)
	_picture.stream = film
	var song := AudioStreamWAV.load_from_file(_path(SONG))
	if song == null:
		return
	# The same sound twice: once around the bars, and the hit that closes them.
	_hit.stream = song.duplicate()
	song.loop_mode = AudioStreamWAV.LOOP_FORWARD
	song.loop_begin = 0
	song.loop_end = int(Reel.LENGTH * Reel.BEAT_S * song.mix_rate)
	_song.stream = song


# Only once the scene around it is built: until then nobody would see the picture.
func _start() -> void:
	_started = true
	if _picture.stream != null:
		_picture.play()
		_picture.stream_position = beat * Reel.BEAT_S
	if _song.stream != null:
		_song.play(beat * Reel.BEAT_S)


## Asks the film to end. It does so on the beat, with the hit that closes the song, and
## answers how long that takes until the last of it is gone, s.
func leave() -> float:
	if _leaves_at == INF:
		_leaves_at = ceilf(beat / CUT) * CUT
	return (_leaves_at - beat) * Reel.BEAT_S + GONE_S


## Ends it at once, for whoever has seen enough.
func skip() -> void:
	_left = true
	marks.visible = false
	_fade(SKIPPED_S, SKIPPED_S)


func _process(delta: float) -> void:
	if _left:
		return
	if not _started:
		_start()
		return
	beat += delta / Reel.BEAT_S
	if _song.playing and _is_heard():
		_follow_song()
	if beat >= _leaves_at:
		_close()
		return
	var now := fposmod(beat, Reel.LENGTH)
	_follow_picture(now)
	var star := Reel.star_at(now)
	marks.star = star["name"]
	marks.star_from = star["from"]
	marks.follow(now)
	var since := fposmod(now, Reel.TAKE)
	_light.color.a = TAKE_FLASH * exp(-since * FLASH_FALL)


# Tests run faster than the sound does.
func _is_heard() -> bool:
	return DisplayServer.get_name() != "headless"


func _follow_song() -> void:
	var heard := _song.get_playback_position() + AudioServer.get_time_since_last_mix()
	heard -= AudioServer.get_output_latency()
	var turn := Reel.LENGTH
	var now := fposmod(heard / Reel.BEAT_S, turn)
	var ahead := fposmod(now - fposmod(beat, turn) + turn * 0.5, turn) - turn * 0.5
	# Only forward, or a cut would be seen twice.
	beat = maxf(beat + ahead, beat - 0.02)


func _follow_picture(now: float) -> void:
	if _picture.stream == null:
		return
	if not _picture.is_playing():
		_picture.play()
	var want := now * Reel.BEAT_S
	if absf(_picture.stream_position - want) > DRIFT_S:
		_picture.stream_position = want


func _close() -> void:
	_left = true
	if _hit.stream != null:
		# It rings on over the street, after this node is gone.
		_hit.reparent(get_tree().root)
		_hit.finished.connect(_hit.queue_free)
		_hit.play(Reel.LENGTH * Reel.BEAT_S)
	_light.color.a = 1.0
	marks.visible = false
	_fade(GONE_S, HIT_S)


func _fade(time_s: float, song_s: float) -> void:
	var fade := create_tween()
	fade.tween_property(self, "modulate:a", 0.0, time_s)
	fade.parallel().tween_property(_song, "volume_linear", 0.0, song_s)
	fade.tween_callback(queue_free)
