# The film of the loading screen, as a scene: tuned cars of the game at full throttle, cut
# to the beat of its song. Everything is a function of the beat, so it can be recorded at
# any speed (tools/loading) and any car can be changed in LOOKS without touching the rest.
#
# Four takes of eight beats, one car or gang each. Every take starts on a downbeat and
# stands on its own: a loading opens at any of them and leaves at any beat.
extends Node3D

const ReelCar := preload("res://loading/reel_car.gd")
const ReelStreet := preload("res://loading/reel_street.gd")
const ReelEngine := preload("res://loading/reel_engine.gd")

const BPM := 100.0
const BEAT_S := 60.0 / BPM
const TAKE := 8.0
const LENGTH := 32.0
## The engine stands under the street.
const PIT := Vector3(0.0, -60.0, 0.0)

const LOOKS := {
	"gole":
	{
		"name": "GOLE GTI",
		"car": "gole",
		"parts":
		[
			"front/drag",
			"hood/cowl",
			"wheels/droplets",
			"neon/under",
			"exhaust/straight-pipe",
			"suspension/coilovers",
			"gauges/tacho",
			"fitment/drag-front",
			"film/dark",
			"turbo/truck",
			"ecu/popcorn",
			"nitro/street",
		],
		"tints": {"body": "giroflex", "neon": "lan"},
	},
	"topazio":
	{
		"name": "TOPÁZIO SEIS",
		"car": "topazio",
		"parts":
		[
			"hood/blower",
			"wheels/muscle",
			"fitment/wide-rear",
			"exhaust/side",
			"suspension/nose-up",
			"wrap/stripes",
			"intake/individual-throttles",
			"ecu/popcorn",
			"nitro/street",
		],
		"tints": {"body": "cone", "second": "asfalto"},
	},
	"bolota":
	{
		"name": "GOLE BOLOTA",
		"car": "bolota",
		"parts":
		[
			"exhaust/quad",
			"neon/under",
			"wing/street",
			"rear/sport",
			"front/sport",
			"skirts/sport",
			"wheels/blade",
			"suspension/coilovers",
			"headlights/xenon",
			"taillights/crystal",
			"film/dark",
			"shifter/eight-ball",
			"steering/sport",
			"gauges/trio",
			"ecu/popcorn",
			"turbo/kit",
			"nitro/double",
		],
		"tints": {"body": "balada", "neon": "motel", "wheels": "geladinho"},
	},
	"saideira":
	{
		"name": "SAIDEIRA",
		"car": "saideira",
		"parts": ["trunk/wall", "neon/under", "wheels/deep-dish", "suspension/air", "roof/lamps"],
		"tints": {"body": "geladinho", "neon": "farmacia"},
	},
	"corca":
	{
		"name": "CORÇA",
		"car": "hatch",
		"parts":
		[
			"front/sport",
			"skirts/sport",
			"wrap/tribal",
			"neon/under",
			"exhaust/quad",
			"hood/scoop",
			"wing/gt",
			"wheels/ten-spoke",
			"suspension/coilovers",
			"headlights/halo",
		],
		"tints": {"body": "pimenta", "second": "asfalto", "neon": "abajur"},
	},
	"charrete":
	{
		"name": "CHARRETE",
		"car": "charrete",
		"parts":
		[
			"flares/bolt-on",
			"exhaust/bazooka",
			"headlights/yellow",
			"wheels/mesh",
			"fitment/wide-rear",
			"suspension/coilovers",
			"neon/under",
			"louver/slats",
		],
		"tints": {"body": "ipe", "neon": "inferninho", "wheels": "tolo"},
	},
	"fuzue":
	{
		"name": "FUZUÊ",
		"car": "fuzue",
		"parts": ["neon/under", "wheels/five-star", "suspension/coilovers", "exhaust/center"],
		"tints": {"body": "piscina", "neon": "aquario"},
	},
	"firula":
	{
		"name": "FIRULA 26",
		"car": "firula",
		"parts":
		[
			"front/sport",
			"skirts/sport",
			"wheels/turbine",
			"neon/under",
			"suspension/coilovers",
			"headlights/xenon",
			"roof/scoop",
		],
		"tints": {"body": "geladinho", "neon": "inferninho"},
	},
}

## from, beats: when it comes in and how long it stays. A pair of values goes from the
## first to the second along the shot.
##   place   avenue, tunnel or engine
##   eye, at the camera and what it looks at, from the middle of the first car, m; with
##           `stands`, the camera stays where it is in the street and only turns
##   cars    who, and for each one what differs from the shot: at, yaw...
##   speed, front, rear   of the car and of the tread of each axle, m/s
##   revs    of the red line, 0..1; `cut` bounces on the limiter
##   smoke_f, smoke_r, gas, shake, squat, bar   as in reel_car.gd
##   pops    beats of the shot when the exhaust bangs
##   age     how old the smoke is when the shot comes in, s
const SHOTS := [
	# The one with the turbo out of the grille.
	{
		"from": 0.0,
		"beats": 2.0,
		"cars": ["gole"],
		"eye": [Vector3(-2.0, 0.36, -4.9), Vector3(-1.55, 0.42, -3.7)],
		"at": [Vector3(0.1, 0.58, -0.8), Vector3(0.0, 0.55, -1.2)],
		"fov": [40.0, 37.0],
		"front": [6.0, 22.0],
		"smoke_f": [0.4, 1.0],
		"revs": [0.45, 0.98],
		"blips": 1.0,
		"shake": [0.7, 1.3],
		"age": 0.7
	},
	{
		"from": 2.0,
		"beats": 1.0,
		"cars": ["gole"],
		"eye": [Vector3(-1.25, 0.86, -3.0), Vector3(-0.95, 0.8, -2.85)],
		"at": [Vector3(-0.3, 0.6, -2.0), Vector3(-0.28, 0.62, -2.0)],
		"fov": [27.0, 24.0],
		"front": [22.0, 25.0],
		"smoke_f": [1.0, 1.0],
		"revs": [0.9, 1.0],
		"cut": true,
		"shake": [1.6, 2.0],
		"age": 1.2,
		"bar": [1.2, 1.9]
	},
	{
		"from": 3.0,
		"beats": 1.0,
		"cars": ["gole"],
		"inside": true,
		"dials": true,
		"fov": [30.0, 24.0],
		"revs": [0.35, 1.14],
		"shake": [1.0, 1.4],
		"gear": 1,
		"bar": [0.4, 1.8]
	},
	{
		"from": 4.0,
		"beats": 1.5,
		"cars": ["gole"],
		"eye": [Vector3(-2.35, 0.3, -2.5), Vector3(-2.2, 0.34, -2.0)],
		"at": [Vector3(-0.74, 0.34, -1.15), Vector3(-0.72, 0.36, -0.95)],
		"fov": [36.0, 40.0],
		"speed": [1.0, 9.0],
		"front": [30.7, 30.7],
		"smoke_f": [1.0, 1.0],
		"revs": [1.0, 0.98],
		"cut": true,
		"shake": [1.6, 1.4],
		"age": 0.9
	},
	{
		"from": 5.5,
		"beats": 2.5,
		"cars": ["gole"],
		"stands": true,
		"eye": [Vector3(1.7, 0.34, -21.5), Vector3(1.7, 0.34, -21.5)],
		"at": [Vector3(0.0, 0.6, -0.6), Vector3(0.0, 0.6, -0.4)],
		"fov": [11.0, 66.0],
		"speed": [6.0, 25.0],
		"front": [24.0, 26.0],
		"smoke_f": [0.8, 0.0],
		"revs": [0.7, 1.0],
		"gas": [0.0, 0.0],
		"shake": [1.0, 1.0],
		"squat": [0.022, 0.012],
		"age": 0.5
	},
	# Inside the engine, and the one with the engine outside.
	{
		"from": 8.0,
		"beats": 2.0,
		"place": "engine",
		"eye": [Vector3(-2.0, 1.7, -1.5), Vector3(-1.7, 1.3, -0.2)],
		"at": [Vector3(0.0, 1.08, -0.1), Vector3(0.0, 1.12, 0.05)],
		"fov": [46.0, 40.0],
		"revs": [0.8, 1.0]
	},
	{
		"from": 10.0,
		"beats": 1.0,
		"cars": ["topazio"],
		"eye": [Vector3(-1.5, 1.62, -3.3), Vector3(-1.1, 1.5, -3.1)],
		"at": [Vector3(0.0, 1.0, -1.25), Vector3(0.0, 1.02, -1.25)],
		"fov": [31.0, 27.0],
		"rear": [20.0, 26.0],
		"smoke_r": [1.0, 1.0],
		"revs": [0.6, 1.0],
		"shake": [1.8, 2.4],
		"age": 1.0
	},
	{
		"from": 11.0,
		"beats": 1.0,
		"cars": ["topazio"],
		"exit": true,
		"eye": [Vector3(-1.5, 0.28, -1.15), Vector3(-1.35, 0.26, -0.95)],
		"at": [Vector3(0.0, 0.02, 0.1), Vector3(0.0, 0.02, 0.1)],
		"fov": [38.0, 35.0],
		"rear": [26.0, 28.0],
		"smoke_r": [0.35, 0.5],
		"revs": [1.0, 0.94],
		"cut": true,
		"shake": [1.4, 1.4],
		"pops": [0.0, 0.5],
		"age": 0.4
	},
	{
		"from": 12.0,
		"beats": 2.0,
		"cars": ["topazio"],
		"eye": [Vector3(-2.9, 0.42, 4.7), Vector3(-2.1, 0.5, 4.9)],
		"at": [Vector3(0.0, 0.62, 0.6), Vector3(0.0, 0.66, 0.2)],
		"fov": [42.0, 47.0],
		"speed": [0.0, 7.0],
		"rear": [28.0, 30.0],
		"smoke_r": [0.8, 0.55],
		"revs": [0.95, 1.0],
		"cut": true,
		"shake": [1.5, 1.5],
		"squat": [0.02, 0.05],
		"age": 0.7
	},
	{
		"from": 14.0,
		"beats": 2.0,
		"cars": ["topazio"],
		"eye": [Vector3(-4.9, 0.62, -2.4), Vector3(-4.5, 0.5, 1.5)],
		"at": [Vector3(0.0, 0.66, -0.3), Vector3(0.0, 0.66, 0.1)],
		"fov": [47.0, 50.0],
		"speed": [27.0, 38.0],
		"rear": [30.0, 38.0],
		"revs": [0.62, 1.0],
		"shake": [0.9, 1.0],
		"squat": [0.03, 0.018]
	},
	# A gear up in the tunnel, and the bottle opens.
	{
		"from": 16.0,
		"beats": 1.0,
		"cars": ["bolota"],
		"place": "tunnel",
		"inside": true,
		"lever": true,
		"fov": [36.0, 30.0],
		"speed": [38.0, 40.0],
		"revs": [1.0, 0.72],
		"gears": [2, 3, 0.42],
		"shake": [0.8, 0.8]
	},
	{
		"from": 17.0,
		"beats": 1.0,
		"cars": ["bolota"],
		"place": "tunnel",
		"eye": [Vector3(1.5, 0.3, -4.7), Vector3(0.7, 0.26, -4.0)],
		"at": [Vector3(0.0, 0.6, 0.0), Vector3(0.0, 0.58, 0.0)],
		"fov": [46.0, 48.0],
		"roll": [3.0, -2.0],
		"speed": [41.0, 44.0],
		"revs": [0.74, 0.86],
		"shake": [0.8, 0.8]
	},
	{
		"from": 18.0,
		"beats": 2.0,
		"cars": ["bolota"],
		"place": "tunnel",
		"eye": [Vector3(0.75, 0.62, 4.0), Vector3(0.1, 0.8, 5.7)],
		"at": [Vector3(0.0, 0.66, 0.0), Vector3(0.0, 0.8, -4.0)],
		"fov": [46.0, 68.0],
		"speed": [44.0, 60.0],
		"revs": [0.86, 1.0],
		"gas": [1.0, 1.0],
		"burst": true,
		"shake": [1.0, 1.4],
		"squat": [0.02, 0.012],
		"kick": 1.0
	},
	{
		"from": 20.0,
		"beats": 1.0,
		"cars": ["bolota"],
		"place": "tunnel",
		"eye": [Vector3(-1.75, 0.3, 2.5), Vector3(-1.6, 0.3, 2.2)],
		"at": [Vector3(-0.6, 0.42, -0.4), Vector3(-0.6, 0.45, -0.9)],
		"fov": [48.0, 52.0],
		"speed": [56.0, 58.0],
		"revs": [0.8, 0.9],
		"gas": [1.0, 1.0],
		"shake": [1.0, 1.0]
	},
	{
		"from": 21.0,
		"beats": 1.0,
		"cars": ["bolota"],
		"place": "tunnel",
		"eye": [Vector3(0.95, 0.36, 3.6), Vector3(0.75, 0.34, 3.3)],
		"at": [Vector3(0.0, 0.34, 1.7), Vector3(0.0, 0.36, 1.7)],
		"fov": [38.0, 35.0],
		"speed": [58.0, 58.0],
		"revs": [0.92, 1.0],
		"cut": true,
		"pops": [0.0, 0.5],
		"shake": [1.4, 1.4]
	},
	{
		"from": 22.0,
		"beats": 2.0,
		"cars": ["bolota"],
		"place": "tunnel",
		"eye": [Vector3(3.4, 2.3, -5.2), Vector3(-2.3, 0.42, -4.3)],
		"at": [Vector3(0.0, 0.5, 0.0), Vector3(0.0, 0.58, -0.3)],
		"fov": [50.0, 44.0],
		"roll": [-7.0, 2.0],
		"speed": [58.0, 62.0],
		"revs": [0.85, 1.0],
		"gas": [1.0, 0.0],
		"shake": [1.0, 1.0]
	},
	# The whole gang.
	{
		"from": 24.0,
		"beats": 2.0,
		"cars": ["saideira"],
		"eye": [Vector3(2.3, 1.5, 4.6), Vector3(-0.8, 1.5, 4.2)],
		"at": [Vector3(0.0, 1.0, 1.1), Vector3(0.0, 1.06, 1.1)],
		"fov": [40.0, 34.0],
		"revs": [0.4, 0.5],
		"bass": true
	},
	{
		"from": 26.0,
		"beats": 2.0,
		"cars": ["corca", "fuzue", "firula"],
		"spots": [Vector3.ZERO, Vector3(-2.7, 0.0, 2.6), Vector3(2.7, 0.0, 3.4)],
		"eye": [Vector3(-1.0, 0.36, -6.4), Vector3(0.9, 0.46, -5.2)],
		"at": [Vector3(0.0, 0.62, 0.0), Vector3(0.0, 0.62, 0.4)],
		"fov": [46.0, 52.0],
		"speed": [34.0, 38.0],
		"revs": [0.7, 0.95],
		"shake": [0.9, 0.9]
	},
	{
		"from": 28.0,
		"beats": 2.0,
		"cars": ["charrete"],
		"eye": [Vector3(-4.3, 0.42, 1.2), Vector3(-3.0, 0.46, 3.7)],
		"at": [Vector3(0.0, 0.55, 0.0), Vector3(0.1, 0.6, 0.2)],
		"fov": [44.0, 47.0],
		"yaw": [-20.0, -44.0],
		"steer": 30.0,
		"speed": [12.0, 9.0],
		"front": [11.0, 8.0],
		"rear": [29.0, 31.0],
		"smoke_r": [1.0, 1.0],
		"lean": [0.03, 0.04],
		"revs": [0.88, 1.0],
		"cut": true,
		"pops": [0.5, 1.25],
		"shake": [1.0, 1.0],
		"age": 0.6
	},
	{
		"from": 30.0,
		"beats": 2.0,
		"cars": ["corca", "charrete", "firula"],
		"spots": [Vector3.ZERO, Vector3(-2.7, 0.0, -2.4), Vector3(2.7, 0.0, -3.6)],
		"eye": [Vector3(1.1, 0.55, 4.4), Vector3(0.2, 1.25, 7.0)],
		"at": [Vector3(0.0, 0.7, 0.0), Vector3(0.0, 1.7, -6.0)],
		"fov": [50.0, 66.0],
		"speed": [36.0, 50.0],
		"revs": [0.8, 1.0],
		"gas": [1.0, 1.0],
		"burst": true,
		"shake": [1.0, 1.2],
		"kick": 1.0
	},
]

var camera := Camera3D.new()
var street := ReelStreet.new()
var engine := ReelEngine.new()

var _cars := {}
var _shot := {}
var _way := 0.0
var _age := 0.0
var _popped := 0
var _dash := OmniLight3D.new()


func _ready() -> void:
	add_child(street)
	engine.position = PIT
	add_child(engine)
	_dash.omni_range = 1.6
	_dash.light_color = Color(0.86, 0.93, 1.0)
	_dash.light_specular = 0.3
	add_child(_dash)
	camera.near = 0.03
	camera.far = 1200.0
	add_child(camera)
	camera.make_current()


## Reads the cars of the shots between two beats, which takes a while each.
func bring(from := 0.0, to := LENGTH) -> void:
	for shot: Dictionary in SHOTS:
		if shot["from"] + shot["beats"] <= from or shot["from"] >= to:
			continue
		for who: String in shot.get("cars", []):
			_car(who, float(shot.get("steer", 0.0)))


## Whatever is printed or worked out in the first frames of a shot, such as the dials of a
## dashboard, before anyone looks. Wait for it.
func rehearse(from := 0.0, to := LENGTH) -> void:
	for shot: Dictionary in SHOTS:
		if shot.get("inside", false) and shot["from"] < to and shot["from"] + shot["beats"] > from:
			for i in 6:
				show_at(float(shot["from"]) + 0.01, 0.001)
				await get_tree().process_frame
	rewind()


## The next moment shown opens its shot again.
func rewind() -> void:
	_shot = {}


static func shot_at(beat: float) -> Dictionary:
	for shot: Dictionary in SHOTS:
		if beat >= shot["from"] and beat < shot["from"] + shot["beats"]:
			return shot
	return SHOTS[-1]


## The car alone on the screen at a beat, and since which beat: {name, from}.
static func star_at(beat: float) -> Dictionary:
	var star := {"name": "", "from": 0.0}
	for shot: Dictionary in SHOTS:
		if shot["from"] > beat:
			break
		var cars: Array = shot.get("cars", [])
		var who: String = LOOKS[cars[0]]["name"] if cars.size() == 1 else ""
		if who != star["name"]:
			star = {"name": who, "from": shot["from"]}
	return star


## How the engine turns at a beat, as a share of the red line: the sound follows it too.
static func revs_at(shot: Dictionary, share: float) -> float:
	var pair: Array = shot.get("revs", [0.3, 0.3])
	var beats: float = share * float(shot["beats"])
	var revs := lerpf(pair[0], pair[1], pow(share, 0.7))
	if shot.has("blips"):
		# The foot goes down on each beat.
		revs = lerpf(pair[0], pair[1], pow(minf(fposmod(beats, shot["blips"]) * 1.7, 1.0), 0.6))
	if shot.has("gears"):
		var at: float = shot["gears"][2]
		revs = lerpf(0.9, 1.0, share / at) if share < at else lerpf(0.68, 0.76, share)
	if shot.get("cut", false) and revs > 0.9:
		revs -= 0.07 * fposmod(beats * BEAT_S * 15.0, 1.0)
	return revs


## Shows the film at a beat. Call it with small steps forward: the smoke and the road
## follow what was between them.
func show_at(beat: float, delta: float) -> void:
	var shot := shot_at(beat)
	var fresh: bool = shot != _shot
	if fresh:
		_shot = shot
		_way = 0.0
		_age = 0.0
		_popped = 0
		var place: String = shot.get("place", "avenue")
		street.go_under(place == "tunnel")
		street.visible = place != "engine"
		engine.visible = place == "engine"
		for car: Node3D in _cars.values():
			car.visible = false
	var share := clampf((beat - float(shot["from"])) / float(shot["beats"]), 0.0, 1.0)
	_age += delta
	if shot.get("place", "") == "engine":
		# Four strokes, four cylinders: two of them fire in each turn.
		engine.pose(beat * 2.0)
		_aim(shot, share, PIT, 0.0)
		return
	var speed := _mix(shot, "speed", share)
	_way += speed * delta
	var middle := Vector3(0.0, 0.0, -_way)
	var row := 0
	for who: String in shot["cars"]:
		var car := _car(who, float(shot.get("steer", 0.0)))
		car.visible = true
		car.position.x = 0.0
		car.position.z = middle.z
		if shot.has("spots"):
			var off: Vector3 = shot["spots"][row]
			# They trade places a little, as in a real race.
			off.z -= sin(share * 2.6 + row * 1.9) * 0.9 * float(row > 0)
			car.position.x = off.x
			car.position.z += off.z
		car.rotation.y = deg_to_rad(_mix(shot, "yaw", share))
		_pose(car, shot, share, beat, delta, fresh)
		row += 1
	if fresh:
		for who: String in shot["cars"]:
			_car(who, float(shot.get("steer", 0.0))).smoke_from(float(shot.get("age", 0.0)))
	_aim(shot, share, middle, speed)


func _pose(
	car: Node3D, shot: Dictionary, share: float, beat: float, delta: float, fresh: bool
) -> void:
	var speed := _mix(shot, "speed", share)
	car.speed = speed
	car.front_tread = _mix(shot, "front", share) if shot.has("front") else speed
	car.rear_tread = _mix(shot, "rear", share) if shot.has("rear") else speed
	car.front_smoke = _mix(shot, "smoke_f", share)
	car.rear_smoke = _mix(shot, "smoke_r", share)
	car.gas = _mix(shot, "gas", share)
	car.shake = _mix(shot, "shake", share)
	car.squat = _mix(shot, "squat", share)
	car.lean = _mix(shot, "lean", share)
	car.bar = _mix(shot, "bar", share)
	car.revs = revs_at(shot, share) * car.redline_rpm()
	car.gear_now = int(shot.get("gear", 3))
	if shot.has("gears"):
		car.gear_now = shot["gears"][0] if share < float(shot["gears"][2]) else shot["gears"][1]
	car.bass = 1.7 * kick_at(beat) if shot.has("bass") else 0.0
	if shot.has("bass"):
		car.squat = -0.007 * car.bass
	if fresh:
		car.open(false)
		if shot.get("burst", false):
			car.burst(1.0)
	var pops: Array = shot.get("pops", [])
	if _popped < pops.size() and share * float(shot["beats"]) >= float(pops[_popped]):
		_popped += 1
		car.burst(1.0)
	car.step(delta)
	if shot.get("inside", false):
		car.open(true)


## The kick of the song, 0..1: where it falls in a bar is in tools/loading/song.py.
static func kick_at(beat: float) -> float:
	var in_bar := fposmod(beat, 4.0)
	var best := 9.0
	for hit: float in [0.0, 0.75, 1.5, 2.5, 3.25]:
		if in_bar >= hit:
			best = in_bar - hit
	return exp(-best * 5.0)


func _aim(shot: Dictionary, share: float, middle: Vector3, speed: float) -> void:
	_dash.light_energy = 0.0
	var eased := share * share * (3.0 - 2.0 * share) * 0.6 + share * 0.4
	var eye: Vector3
	var at: Vector3
	if shot.get("dials", false):
		var car := _car(shot["cars"][0], 0.0)
		at = car.dials()
		eye = at + car.global_basis * Vector3(0.05, 0.05, 0.34 - 0.07 * eased)
	elif shot.get("lever", false):
		var car := _car(shot["cars"][0], 0.0)
		var seat: Vector3 = car.view_origin("cabin")
		at = seat + Vector3(-0.31, 1.0, -0.6)
		eye = seat + Vector3(-0.16 - 0.04 * eased, 1.13, 0.1 - 0.08 * eased)
		# The lamps of the tunnel go by over the dashboard.
		_dash.position = seat + Vector3(0.1, 1.24, -0.1)
		_dash.light_energy = 0.9 + 4.5 * pow(absf(sin(_way / 6.0 * PI)), 5.0)
	else:
		eye = middle + (shot["eye"][0] as Vector3).lerp(shot["eye"][1], eased)
		at = middle + (shot["at"][0] as Vector3).lerp(shot["at"][1], eased)
		if shot.get("stands", false):
			eye = shot["eye"][0]
		if shot.get("exit", false):
			var pipe: Vector3 = _car(shot["cars"][0], 0.0).spot("Exit")
			# On whichever side it comes out.
			var side := Vector3(-signf(pipe.x), 1.0, 1.0)
			eye = pipe + (eye - middle) * side
			at = pipe + (at - middle) * side
	# Somebody holds the camera, and the bottle pushes it back.
	var t := (float(shot["from"]) + share * float(shot["beats"])) * BEAT_S
	var hand := 0.004 + speed * 0.00022 + _mix(shot, "shake", share) * 0.0022
	if shot.get("inside", false):
		# Everything is a hand away: the same tremble would blur the numbers.
		hand *= 0.12
	eye += Vector3(sin(t * 23.0), sin(t * 31.0 + 1.0), sin(t * 17.0 + 2.0)) * hand
	at += Vector3(sin(t * 27.0 + 3.0), sin(t * 37.0), 0.0) * hand
	var kick := float(shot.get("kick", 0.0)) * exp(-share * 7.0)
	eye += Vector3(sin(t * 90.0), cos(t * 77.0), 0.0) * 0.035 * kick
	var roll := deg_to_rad(_mix(shot, "roll", share))
	camera.look_at_from_position(eye, at, Vector3.UP.rotated((at - eye).normalized(), roll))
	# The picture jumps a little with the kick, like everything around a loud car.
	var punch := 1.0 - 0.022 * kick_at(float(shot["from"]) + share * float(shot["beats"]))
	# A lens that opens as the car comes closer keeps it large all the way.
	var opened := pow(share, 3.2) if shot.get("stands", false) else share
	camera.fov = (_mix(shot, "fov", opened) + kick * 7.0) * punch
	camera.near = 0.03 if shot.get("inside", false) else 0.12


func _mix(shot: Dictionary, key: String, share: float) -> float:
	if not shot.has(key):
		return 0.0
	return lerpf(shot[key][0], shot[key][1], share)


func _car(who: String, steer: float) -> Node3D:
	if _cars.has(who):
		return _cars[who]
	var spec: Dictionary = LOOKS[who]
	var garage := ClassDB.instantiate("DcGarage") as RefCounted
	garage.call("drive", spec["car"])
	for part: String in spec["parts"]:
		if not bool(garage.call("install", part.get_slice("/", 0), part)):
			push_warning("reel: %s does not take %s" % [spec["car"], part])
	for tint: String in spec["tints"]:
		garage.call("set_tint", tint, spec["tints"][tint])
	var car := ReelCar.new(spec["car"])
	add_child(car)
	car.outfit(garage.call("look"), steer)
	car.visible = false
	_cars[who] = car
	return car
