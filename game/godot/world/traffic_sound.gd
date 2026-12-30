# What the traffic sounds like: horns of whoever is stuck behind the player or
# was hit, alarms of parked cars and the rush of the nearest cars going by. The
# sounds are made here, from noise and a few notes, when the city opens.
extends Node3D

const Buses := preload("res://shared/sound/buses.gd")

const RATE := 22050
const PASSERS := 4
const HORNS := 3
const ALARMS := 2

static var _made := {}

@export var traffic_path: NodePath

var _passers: Array[AudioStreamPlayer3D] = []
var _horns: Array[AudioStreamPlayer3D] = []
var _alarms: Array[AudioStreamPlayer3D] = []

@onready var _traffic: Node3D = get_node(traffic_path)


## Everything heard here. Made the first time, which takes a while.
static func sounds() -> Dictionary:
	if _made.is_empty():
		_made = {"rush": _rush(), "horn": _horn(), "alarms": range(ALARMS).map(_alarm)}
	return _made


func _ready() -> void:
	var made := sounds()
	var rush: AudioStream = made["rush"]
	for i in PASSERS:
		var player := _player(rush, 5.0, 55.0)
		player.volume_db = -80.0
		_passers.append(player)
		# Out of step, or the loops would beat together.
		player.play(rush.get_length() * i / PASSERS)
	var horn: AudioStream = made["horn"]
	for i in HORNS:
		_horns.append(_player(horn, 9.0, 120.0))
	_traffic.connect("honked", _honk)
	for i in ALARMS:
		var player := _player(made["alarms"][i], 6.0, 90.0)
		player.volume_db = -9.0
		_alarms.append(player)
	_traffic.connect("alarmed", _ring)


func _player(stream: AudioStream, size: float, reach: float) -> AudioStreamPlayer3D:
	var player := AudioStreamPlayer3D.new()
	player.stream = stream
	player.bus = Buses.WORLD
	player.unit_size = size
	player.max_distance = reach
	player.attenuation_filter_cutoff_hz = 9000.0
	add_child(player)
	return player


func _process(delta: float) -> void:
	var camera := get_viewport().get_camera_3d()
	if camera == null:
		return
	var near: Array = _traffic.call("nearest", camera.global_position, PASSERS)
	for i in PASSERS:
		var player := _passers[i]
		var loud := 0.0
		if i < near.size():
			var car: Dictionary = near[i]
			# Whoever is nearest changes; the swap is hidden by fading.
			if (
				player.global_position.distance_to(car["position"]) > 6.0
				and player.volume_db > -55.0
			):
				loud = 0.0
			else:
				player.global_position = car["position"]
				loud = clampf(float(car["speed"]) / 16.0, 0.0, 1.0)
				var heavy: bool = car["kind"] == 5
				player.pitch_scale = lerpf(0.7, 1.15, loud) * (0.75 if heavy else 1.0)
				loud *= 1.4 if heavy else 0.8
		var wanted := maxf(linear_to_db(maxf(loud, 1e-4)), -60.0)
		player.volume_db = move_toward(player.volume_db, wanted, delta * 160.0)


func _honk(at: Vector3, style: int) -> void:
	for player in _horns:
		if not player.playing:
			player.global_position = at
			player.pitch_scale = 0.84 + (style % 7) * 0.055
			player.volume_db = -5.0
			player.play()
			return


func _ring(at: Vector3, style: int, seconds: float) -> void:
	# Two at once are enough for a street.
	var player := _alarms[style % ALARMS]
	if player.playing:
		return
	player.global_position = at
	player.play()
	await get_tree().create_timer(seconds, false).timeout
	if is_instance_valid(player):
		player.stop()


static func _sound(samples: PackedFloat32Array, looped: bool) -> AudioStreamWAV:
	var bytes := PackedByteArray()
	bytes.resize(samples.size() * 2)
	for i in samples.size():
		bytes.encode_s16(i * 2, int(clampf(samples[i], -1.0, 1.0) * 32000.0))
	var out := AudioStreamWAV.new()
	out.format = AudioStreamWAV.FORMAT_16_BITS
	out.mix_rate = RATE
	out.data = bytes
	if looped:
		out.loop_mode = AudioStreamWAV.LOOP_FORWARD
		out.loop_end = samples.size()
	return out


# Two reeds a third apart, short-long.
static func _horn() -> AudioStreamWAV:
	var samples := PackedFloat32Array()
	samples.resize(int(RATE * 0.85))
	for i in samples.size():
		var t := float(i) / RATE
		var on := 1.0 if t < 0.16 or t > 0.25 else 0.0
		var edge := minf(minf(t, absf(t - 0.16)), minf(absf(t - 0.25), 0.85 - t))
		var tone := 0.0
		for note: float in [412.0, 518.0]:
			for harmonic in range(1, 8):
				tone += sin(TAU * note * harmonic * t) / harmonic * (1.0 if harmonic < 5 else 0.6)
		samples[i] = tanh(tone * 0.9) * 0.55 * on * clampf(edge * 120.0, 0.0, 1.0)
	return _sound(samples, false)


# The siren of a cheap car alarm: a whistle that climbs or that seesaws.
static func _alarm(kind: int) -> AudioStreamWAV:
	var lap := 0.42 if kind == 0 else 0.68
	var samples := PackedFloat32Array()
	samples.resize(int(RATE * lap * 2.0))
	var phase := 0.0
	for i in samples.size():
		var t := fposmod(float(i) / RATE, lap) / lap
		var note := lerpf(1150.0, 2100.0, t * t)
		if kind == 1:
			note = 1320.0 if t < 0.5 else 980.0
		phase = fposmod(phase + note / RATE, 1.0)
		# The seam between two whistles is a breath, not a click.
		var breath := clampf(minf(t, 1.0 - t) * 40.0, 0.0, 1.0)
		samples[i] = tanh(sin(TAU * phase) * 1.8) * 0.34 * breath
	return _sound(samples, true)


# Tyres and air: noise with the highs taken out, over a low hum.
static func _rush() -> AudioStreamWAV:
	var rng := RandomNumberGenerator.new()
	rng.seed = 11
	var count := RATE * 2
	var fade := RATE / 5
	var noise := PackedFloat32Array()
	noise.resize(count + fade)
	var low := 0.0
	var lower := 0.0
	for i in noise.size():
		var white := rng.randf_range(-1.0, 1.0)
		low += (white - low) * 0.16
		lower += (white - lower) * 0.02
		noise[i] = low * 0.55 + lower * 1.5
	var samples := PackedFloat32Array()
	samples.resize(count)
	for i in count:
		# The end runs into the beginning.
		var mixed := noise[i]
		if i < fade:
			mixed = lerpf(noise[count + i], noise[i], float(i) / fade)
		var t := float(i) / RATE
		var hum := sin(TAU * 62.0 * t) * 0.10 + sin(TAU * 124.0 * t) * 0.06
		samples[i] = mixed * 0.8 + hum
	return _sound(samples, true)
