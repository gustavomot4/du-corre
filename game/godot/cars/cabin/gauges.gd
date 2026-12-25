# The gauges the workshop sells: a big rev counter with a shift light, one gauge on the
# pillar or three on the dashboard. The cups come with the mesh of the cabin; this puts
# faces and needles on them and moves the needles.
extends Node3D

const GaugePrints := preload("res://cars/cabin/gauge_prints.gd")
const DashPrints := preload("res://cars/cabin/dash_prints.gd")
const Look := preload("res://cars/cabin/cabin_kind.gd")
const Vao := preload("res://shared/ui/vao.gd")
## The gauges of each style and the radius of their faces, m.
const SETS := {"tacho": ["rpm"], "boost": ["boost"], "trio": ["boost", "oil", "nitro"]}
const RADIUS := {"rpm": 0.053, "boost": 0.0284, "oil": 0.0284, "nitro": 0.0284}
const NEEDLE_RATE := 14.0
## Share of the red line from which the lamp says to shift.
const SHIFT_AT := 0.93
## The oil starts cold and settles hotter the harder the engine works, °C.
const OIL_COLD := 38.0
const OIL_WARM := 84.0
const OIL_WORK := 34.0
const OIL_RATE := 0.03

var _cabin: Node3D
var _car: Node3D
var _needles := {}
var _style := ""
var _oil := OIL_COLD
var _lamp: ShaderMaterial


func _init(cabin: Node3D, car: Node3D) -> void:
	name = "Gauges"
	_cabin = cabin
	_car = car


## Puts the needles on the cups of a style. Only once for each car.
func fit(style: String, model: Node3D) -> void:
	if style == _style or not SETS.has(style):
		return
	_style = style
	_needles.clear()
	for old in get_children():
		old.queue_free()
	var prints := GaugePrints.new()
	var faces: Array[ShaderMaterial] = []
	for dial: String in SETS[style]:
		var spot := model.get_node("Dial_%s_%s" % [style, dial]) as Node3D
		var holder := Node3D.new()
		holder.transform = spot.transform
		add_child(holder)
		var radius: float = RADIUS[dial]
		faces.append(
			_cabin.call("print_face", holder, Vector2.ONE * radius * 2.0, GaugePrints.region(dial))
		)
		faces[-1].set_shader_parameter("print_round", true)
		_needles[dial] = _cabin.call(
			"needle", holder, Vector2.ZERO, radius / DashPrints.DIAL_RADIUS
		)
	prints.drawn.connect(
		func(picture: Texture2D) -> void:
			for face in faces:
				face.set_shader_parameter("print_map", picture)
	)
	add_child(prints)
	var light := model.get_node_or_null("ShiftLight/ShiftLight_shift") as MeshInstance3D
	if light != null:
		_lamp = light.material_override as ShaderMaterial


func refresh(delta: float) -> void:
	var rpm := maxf(float(_car.call("rpm")), 0.0)
	var top := maxf(float(_car.call("redline_rpm")), 1.0)
	_oil = lerpf(_oil, OIL_WARM + OIL_WORK * pow(rpm / top, 2.0), 1.0 - exp(-OIL_RATE * delta))
	var shown := {
		"rpm": rpm,
		"boost": maxf(float(_car.call("boost_bar")), 0.0),
		"oil": _oil,
		"nitro": float(_car.call("nitro_left")) * 100.0,
	}
	var k := 1.0 - exp(-NEEDLE_RATE * delta)
	for dial: String in _needles:
		var needle: Node3D = _needles[dial]
		var turn := DashPrints.needle_turn(GaugePrints.share(dial, shown[dial]))
		needle.rotation.z = lerpf(needle.rotation.z, turn, k)
	if _lamp != null:
		_lamp.set_shader_parameter("glow", 3.5 if rpm > top * SHIFT_AT else 0.0)
