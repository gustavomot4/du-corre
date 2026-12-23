# The siren of a police car, made here from one note that climbs and falls: a
# long wail and, when they are close, a quick yelp.
extends AudioStreamPlayer3D

const Buses := preload("res://shared/sound/buses.gd")

const RATE := 22050
## Lowest and highest note, Hz, and the time of one climb and fall, s.
const LOW := 620.0
const HIGH := 1420.0
const WAIL_S := 3.4
const YELP_S := 0.38
## How long each one lasts before the other comes, s.
const TURNS := {"wail": 7.5, "yelp": 3.2}

static var _wail: AudioStreamWAV
static var _yelp: AudioStreamWAV

var _left := 0.0


func _ready() -> void:
	if _wail == null:
		_wail = _sweep(WAIL_S)
		_yelp = _sweep(YELP_S)
	bus = Buses.WORLD
	unit_size = 13.0
	max_distance = 420.0
	volume_db = -7.0
	attenuation_filter_cutoff_hz = 7000.0
	max_polyphony = 1
	set_process(false)


func wail(on: bool) -> void:
	if on == playing:
		return
	set_process(on)
	if on:
		stream = _wail
		_left = TURNS["wail"]
		# Two cars never wail in step.
		pitch_scale = randf_range(0.96, 1.05)
		play(randf() * WAIL_S)
	else:
		stop()


func _process(delta: float) -> void:
	_left -= delta
	if _left > 0.0:
		return
	var long := stream == _yelp
	stream = _wail if long else _yelp
	_left = TURNS["wail" if long else "yelp"]
	play()


# A note that goes up and comes down once. Its last wave ends where the first
# begins, so the loop has no click.
static func _sweep(seconds: float) -> AudioStreamWAV:
	var count := int(RATE * seconds)
	var turns := 0.0
	for i in count:
		turns += _note(float(i) / count) / RATE
	var fit := roundf(turns) / turns
	var bytes := PackedByteArray()
	bytes.resize(count * 2)
	var phase := 0.0
	for i in count:
		phase += _note(float(i) / count) / RATE * fit
		# A horn driver at full tilt: almost a square, with the corners off.
		var wave := tanh(sin(TAU * phase) * 2.6 + sin(TAU * phase * 2.0) * 0.5) * 0.42
		bytes.encode_s16(i * 2, int(wave * 32000.0))
	var made := AudioStreamWAV.new()
	made.format = AudioStreamWAV.FORMAT_16_BITS
	made.mix_rate = RATE
	made.data = bytes
	made.loop_mode = AudioStreamWAV.LOOP_FORWARD
	made.loop_end = count
	return made


static func _note(share: float) -> float:
	var climb := 0.5 - 0.5 * cos(TAU * share)
	return LOW * pow(HIGH / LOW, climb)
