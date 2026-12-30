# The short sounds of the career, made by code when the city opens: the pager,
# the countdown, money coming in and going out.
extends AudioStreamPlayer

const RATE := 22050
const EDGE_S := 0.004
const LEVEL := 0.28
## Pairs of frequency, Hz, and length, s; silence is 0 Hz.
const NOTES := {
	"pager": [[2730.0, 0.06], [0.0, 0.05], [2730.0, 0.06], [0.0, 0.05], [2730.0, 0.1]],
	"count": [[440.0, 0.16]],
	"go": [[880.0, 0.42]],
	"loaded": [[523.0, 0.07], [0.0, 0.03], [523.0, 0.07]],
	"paid": [[659.0, 0.08], [784.0, 0.08], [1047.0, 0.22]],
	"lost": [[392.0, 0.14], [330.0, 0.14], [262.0, 0.3]],
}

static var _made := {}


## All of them, by name. Made the first time, which takes a while.
static func sounds() -> Dictionary:
	if _made.is_empty():
		var fresh := {}
		for cue: String in NOTES:
			fresh[cue] = _make(NOTES[cue])
		_made = fresh
	return _made


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	sounds()


func cue(what: String) -> void:
	stream = sounds()[what]
	play()


# A square wave with its corners off, as from a cheap buzzer. Every note starts
# and ends at zero, or it would click.
static func _make(notes: Array) -> AudioStreamWAV:
	var data := PackedByteArray()
	for note: Array in notes:
		var pitch: float = note[0]
		var length: float = note[1]
		var count := int(length * RATE)
		var from := data.size()
		data.resize(from + count * 2)
		for i in count:
			var at := float(i) / RATE
			var phase := TAU * pitch * at
			var wave := sin(phase)
			# The third harmonic only where it stays below half the rate.
			if pitch * 3.0 < RATE * 0.45:
				wave += 0.28 * sin(phase * 3.0)
			var edge := minf(minf(at, length - at) / EDGE_S, 1.0)
			var fall := exp(-2.2 * at / length)
			var value := wave * edge * fall * LEVEL if pitch > 0.0 else 0.0
			data.encode_s16(from + i * 2, int(clampf(value, -1.0, 1.0) * 32767.0))
	var made := AudioStreamWAV.new()
	made.format = AudioStreamWAV.FORMAT_16_BITS
	made.mix_rate = RATE
	made.data = data
	return made
