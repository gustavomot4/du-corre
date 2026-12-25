# How the maps write the name of a street: capitals, with the long words cut
# the way the signs of the city cut them.
extends RefCounted

const SHORT := {
	"AVENIDA ": "AV. ",
	"RUA ": "R. ",
	"ALAMEDA ": "AL. ",
	"PRAÇA ": "PÇA. ",
	"TRAVESSA ": "TV. ",
	"VIADUTO ": "VD. ",
	"PRESIDENTE ": "PRES. ",
	"DOUTOR ": "DR. ",
	"BRIGADEIRO ": "BRIG. ",
	"PROFESSOR ": "PROF. ",
	"ENGENHEIRO ": "ENG. ",
}


static func shorten(name: String) -> String:
	var out := name.to_upper()
	for long: String in SHORT:
		out = out.replace(long, SHORT[long])
	return out


## One line, or two of about the same length when it is wider than `room`.
## `wide` tells how wide a text is.
static func lines(name: String, room: float, wide: Callable) -> PackedStringArray:
	var words := name.split(" ")
	var best := PackedStringArray([name])
	var least: float = wide.call(name)
	if least <= room:
		return best
	for i in range(1, words.size()):
		var first := " ".join(words.slice(0, i))
		var second := " ".join(words.slice(i))
		# The lower line has less room in a round map.
		var longest := maxf(wide.call(first), wide.call(second) * 1.3)
		if longest < least:
			least = longest
			best = PackedStringArray([first, second])
	return best
