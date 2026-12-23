# The two channels under the main output. What happens in the street goes through
# World, so that sitting inside the car muffles the street and not the music.
extends RefCounted

const WORLD := &"World"
const MUSIC := &"Music"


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
