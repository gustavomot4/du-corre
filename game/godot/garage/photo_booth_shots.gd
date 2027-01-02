# The pictures of the photo booth: where the camera stands for each card and what of the
# car can be seen from there. Positions follow the car, whose spots (plates, pipe and
# wheels) come with its mesh.
extends RefCounted

enum Kind { OUTSIDE, INSIDE, WHEEL }

## Slots that change nothing anyone can see.
const UNSEEN: PackedStringArray = [
	"engine", "turbo", "ecu", "intake", "gearbox", "differential", "suspension"
]
## Slots seen from inside only.
const CABIN: PackedStringArray = ["nitro", "diet", "steering", "shifter", "seats", "trim", "gauges"]
## Colours seen from inside only.
const CABIN_TINTS: PackedStringArray = ["dash", "seats", "bolsters", "trim", "stitch"]

## Slots whose part stands by itself on the table: which picture of TABLE.
const LAID: Dictionary = {"wheels": "wheel", "tires": "tire", "brakes": "brake"}

## What the card of each group shows.
const GROUPS := {
	"cars": "cars",
	"engine": "engine",
	"wheels": "wheels",
	"body": "body",
	"paint": "paint",
	"lights": "lights",
	"cabin": "cabin",
	"upholstery": "seats",
	"repair": "repair",
}
## From outside: the spot to look at (Poser.spot) and how far from it, across, up and
## back; where the camera stands (0 is behind the car, 180 in front), how high above it,
## both in degrees, and how far. A long lens, as whoever photographs cars uses: half of
## the distance fits across the picture. The shots of MIRRORED are for a spot on the left
## of the car; one on the right is seen from the other side.
const FOV := 18.0
const OUTSIDE := {
	"cars": ["Middle", Vector3(0.0, 0.62, 0.0), 218.0, 7.0, 9.0],
	"wheels": ["WheelFL", Vector3(0.0, 0.14, 0.05), 240.0, 5.0, 3.4],
	"body": ["PlateRear", Vector3(0.1, 0.24, -0.6), 36.0, 7.0, 7.0],
	"paint": ["Middle", Vector3(0.0, 0.8, -0.5), 214.0, 24.0, 7.6],
	"lights": ["Headlight", Vector3(0.12, -0.02, 0.0), 206.0, 5.0, 3.2],
	"repair": ["", Vector3(2.9, 1.42, 6.2), 166.0, 3.0, 6.6],
	"exhaust": ["Pipe", Vector3(0.22, 0.1, 0.0), -30.0, 5.0, 3.0],
	"exhaust:side": ["Exit", Vector3(0.0, 0.1, 0.2), -72.0, 6.0, 2.8],
	"front": ["PlateFront", Vector3(-0.05, 0.1, 0.2), 208.0, 6.0, 5.2],
	"rear": ["PlateRear", Vector3(0.05, 0.12, -0.2), 27.0, 6.0, 5.4],
	"skirts": ["Middle", Vector3(-0.8, 0.34, -0.1), 240.0, 7.0, 6.8],
	"flares": ["WheelFL", Vector3(0.0, 0.2, 0.0), 236.0, 6.0, 3.8],
	"hood": ["PlateFront", Vector3(0.0, 0.5, 0.75), 208.0, 24.0, 5.0],
	"wing": ["Tail", Vector3(0.0, -0.06, -0.3), 34.0, 11.0, 5.0],
	"roof": ["Top", Vector3(0.0, 0.05, -0.1), 218.0, 18.0, 5.4],
	"trunk": ["PlateRear", Vector3(0.05, 0.4, -0.75), 28.0, 13.0, 6.8],
	"louver": ["Tail", Vector3(0.0, 0.1, -0.7), 30.0, 22.0, 5.6],
	"fitment": ["WheelRL", Vector3(0.1, 0.12, 0.0), 318.0, 6.0, 4.0],
	"headlights": ["Headlight", Vector3(0.16, -0.02, 0.0), 206.0, 4.0, 3.0],
	"taillights": ["Taillight", Vector3(0.04, 0.0, 0.0), -26.0, 6.0, 3.0],
	"film": ["Top", Vector3(-0.4, -0.34, 0.0), 240.0, 7.0, 6.0],
	"neon": ["Middle", Vector3(0.0, 0.46, 0.0), 226.0, 10.0, 9.0],
	"finish": ["Middle", Vector3(0.0, 0.7, -0.5), 216.0, 13.0, 7.0],
	"wrap": ["Middle", Vector3(0.0, 0.68, 0.0), 240.0, 8.0, 9.0],
}
const MIRRORED: PackedStringArray = ["Pipe", "Exit"]
## From inside, measured from where Cabin.view_origin says: the eye, what it looks at and
## the lens.
const INSIDE := {
	"engine": [Vector3(-0.42, 1.08, -0.18), Vector3(-0.44, 1.03, -0.62), 25.0],
	"cabin": [Vector3(0.3, 1.2, 0.3), Vector3(-0.22, 0.95, -0.5), 48.0],
	"steering": [Vector3(-0.1, 1.2, 0.12), Vector3(-0.36, 0.94, -0.4), 46.0],
	"nitro": [Vector3(0.05, 1.12, 0.1), Vector3(0.36, 0.42, -0.42), 38.0],
	"diet": [Vector3(0.17, 1.18, -0.5), Vector3(0.12, 0.96, 0.15), 74.0],
	"shifter": [Vector3(-0.15, 0.45, 0.24), Vector3(0.0, 0.195, 0.01), 36.0],
	"shifter:pistol": [Vector3(-0.28, 0.5, 0.28), Vector3(0.0, 0.25, 0.01), 42.0],
	"brakes:hydraulic-handbrake": [Vector3(0.09, 0.60, -0.50), Vector3(0.0, 0.21, 0.0), 40.0],
	"seats": [Vector3(0.38, 1.3, -0.42), Vector3(-0.1, 0.8, 0.5), 56.0],
	"trim": [Vector3(0.24, 1.2, 0.14), Vector3(-0.03, 0.9, -0.5), 62.0],
	"gauges": [Vector3(-0.33, 1.2, 0.05), Vector3(-0.35, 1.02, -0.6), 40.0],
}
## The same from the middle of the gauges of each style, which every dashboard has in a
## place of its own.
const DIALS := {
	"gauges:tacho": [Vector3(-0.12, 0.15, 0.58), Vector3(-0.07, 0.0, 0.0), 38.0],
	"gauges:boost": [Vector3(0.16, 0.1, 0.52), Vector3(0.07, -0.03, -0.02), 38.0],
	"gauges:trio": [Vector3(-0.15, 0.14, 0.56), Vector3(-0.07, -0.01, 0.0), 38.0],
}
## On the table, turned to show how deep a wheel is, the tread of a tyre or the caliper on
## its disc: the eye and the lens.
const TABLE := {
	"wheel": [Vector3(2.35, 0.3, 0.95), 14.8],
	"tire": [Vector3(1.62, 0.42, 1.95), 14.4],
	"brake": [Vector3(2.35, 0.35, -0.85), 9.2],
}
## What shows the lamps on, and with how much of the room's light.
const LIT := {
	"lights": 0.3,
	"headlights": 0.3,
	"taillights": 0.45,
	"neon": 0.3,
	"engine": 0.5,
	"gauges": 0.8,
}
## A lamp beside the camera, for what the tubes of the room do not reach.
const FILL := {
	"repair": 1.2,
	"exhaust": 1.7,
	"exhaust:side": 0.9,
	"rear": 0.6,
	"wing": 0.7,
	"body": 0.5,
	"taillights": 0.3,
	"wheels": 0.3,
	"brakes:hydraulic-handbrake": 1.4,
}
## The front wheels turn to the camera where the whole of them is in sight, degrees.
const STEER := {"cars": 16.0, "wrap": 12.0, "neon": 14.0}
## What the rev counter shows in the pictures of the dashboard.
const REVS := {"engine": 4600.0, "gauges": 3200.0}


## The picture of a part: a style that sits elsewhere on the car has a picture of its own.
static func of_part(slot: String, look: Dictionary) -> String:
	var own := "%s:%s" % [slot, (look.get("styles", {}) as Dictionary).get(slot, "")]
	if OUTSIDE.has(own) or DIALS.has(own) or INSIDE.has(own):
		return own
	return LAID.get(slot, slot)


## What a table says about a shot, or about the slot it is a picture of.
static func setting(table: Dictionary, shot: String, otherwise: float) -> float:
	return table.get(shot, table.get(shot.get_slice(":", 0), otherwise))


static func kind_of(shot: String) -> Kind:
	if TABLE.has(shot):
		return Kind.WHEEL
	return Kind.INSIDE if INSIDE.has(shot) or DIALS.has(shot) else Kind.OUTSIDE


## What of a `DcGarage.look()` a picture shows. Two looks with the same answer make the
## same picture.
static func seen(shot: String, look: Dictionary) -> String:
	var kind := kind_of(shot)
	var styles: Dictionary = look.get("styles", {})
	var tints: Dictionary = look.get("tints", {})
	var words: Array = [shot, look.get("car", "")]
	if kind == Kind.WHEEL:
		for slot: String in ["brakes"] if shot == "brake" else ["wheels", "tires", "fitment"]:
			words.append(styles.get(slot, ""))
		return str(words + [tints.get("calipers" if shot == "brake" else "wheels")])
	for slot: String in _sorted(styles):
		# The bonnet and the film of the windows are in sight from inside too.
		if slot not in UNSEEN and (kind == Kind.INSIDE or slot not in CABIN):
			words.append_array([slot, styles[slot]])
	for tint: String in _sorted(tints):
		if kind == Kind.INSIDE or tint not in CABIN_TINTS:
			words.append_array([tint, tints[tint]])
	if kind != Kind.INSIDE:
		for own: String in ["lowering_m", "half_track_m", "wheel_widths"]:
			words.append(look.get(own, 0.0))
	return str(words)


static func _sorted(table: Dictionary) -> Array:
	var keys := table.keys()
	keys.sort()
	return keys
