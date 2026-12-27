# The two channels under the main output. What happens in the street goes through
# World, so that sitting inside the car muffles the street and not the music.
extends RefCounted

const WORLD := &"World"
const MUSIC := &"Music"
## Where the beat is, Hz, and how loud it is in silence and on a strong one, dB.
const BEAT_HZ := Vector2(35.0, 120.0)
const BEAT_DB := Vector2(-42.0, -14.0)

## On the music: the loudspeakers of the player's car, and who listens to the beat.
static var _bass: AudioEffectLowShelfFilter
static var _ear: AudioEffectSpectrumAnalyzer


## Makes sure both exist, with a limiter on the output for when everything
## happens at once.
static func open() -> void:
	for bus: StringName in [WORLD, MUSIC]:
		if AudioServer.get_bus_index(bus) >= 0:
			continue
		AudioServer.add_bus()
		var index := AudioServer.bus_count - 1
		AudioServer.set_bus_name(index, bus)
		AudioServer.set_bus_send(index, &"Master")
	for i in AudioServer.get_bus_effect_count(0):
		if AudioServer.get_bus_effect(0, i) is AudioEffectHardLimiter:
			return
	AudioServer.add_bus_effect(0, AudioEffectHardLimiter.new())


## Sets a channel from a share of the scale, 0..1. The ear hears in ratios:
## squaring makes the steps sound even.
static func set_share(bus: StringName, share: float, gain := 1.0) -> void:
	var index := AudioServer.get_bus_index(bus)
	AudioServer.set_bus_mute(index, share <= 0.0)
	AudioServer.set_bus_volume_linear(index, share * share * gain)


## How much more low end the music has, dB.
static func set_bass(gain_db: float) -> void:
	_listen()
	_bass.gain = db_to_linear(gain_db)
	AudioServer.set_bus_effect_enabled(AudioServer.get_bus_index(MUSIC), 0, gain_db > 0.0)


## How strong the low end of the music is right now, 0..1.
static func bass_level() -> float:
	_listen()
	var heard := (
		AudioServer.get_bus_effect_instance(AudioServer.get_bus_index(MUSIC), 1)
		as AudioEffectSpectrumAnalyzerInstance
	)
	if heard == null:
		return 0.0
	var loud := heard.get_magnitude_for_frequency_range(BEAT_HZ.x, BEAT_HZ.y).length()
	return clampf(inverse_lerp(BEAT_DB.x, BEAT_DB.y, linear_to_db(maxf(loud, 1e-6))), 0.0, 1.0)


# Only when a car with loudspeakers is around: the analyser costs a little all the time.
static func _listen() -> void:
	open()
	if _bass != null:
		return
	_bass = AudioEffectLowShelfFilter.new()
	_bass.cutoff_hz = 110.0
	_ear = AudioEffectSpectrumAnalyzer.new()
	_ear.buffer_length = 0.1
	var index := AudioServer.get_bus_index(MUSIC)
	AudioServer.add_bus_effect(index, _bass, 0)
	AudioServer.add_bus_effect(index, _ear, 1)
	AudioServer.set_bus_effect_enabled(index, 0, false)
