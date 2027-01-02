# The inside of the car, seen from the driver's seat: dials that work, a
# steering wheel, levers, mirrors and wipers. The mesh is generator output
# (art/cars), outside git; without it there is simply no inside view. Everything
# here only shows what DcCar reports. When the body becomes another car, so does
# the inside.
#
# While the driver's eyes are the current camera the painted body is hidden,
# because it is a closed shell. The mesh brings its own bonnet and mirrors.
extends Node3D

## The player sat down in the driver's seat or left it.
signal occupied(inside: bool)
## The wipers start a stroke, up or down.
signal wiped

const Models := preload("res://cars/models.gd")
const Look := preload("res://cars/cabin/cabin_kind.gd")
const Trims := preload("res://cars/cabin/trims.gd")
const Fittings := preload("res://cars/cabin/fittings.gd")
const Gauges := preload("res://cars/cabin/gauges.gd")
const DashPrints := preload("res://cars/cabin/dash_prints.gd")
const RearView := preload("res://cars/cabin/rear_view.gd")
const CockpitCamera := preload("res://cars/cabin/cockpit_camera.gd")
const Vao := preload("res://shared/ui/vao.gd")
const SURFACE := preload("res://cars/cabin/cabin.gdshader")
const GLASS := preload("res://cars/cabin/windshield.gdshader")
const MIRROR := preload("res://cars/cabin/mirror.gdshader")
const RESIN := preload("res://cars/cabin/resin.gdshader")
## Only cameras inside the car see this layer; the mirrors leave it out.
const LAYER := 1 << 4

## Kind of each material the generator names; the colour comes with the mesh.
const SURFACES := {
	"dash": Look.Kind.PLASTIC,
	"panel": Look.Kind.PLASTIC,
	"trim": Look.Kind.PLASTIC,
	"vinyl": Look.Kind.PLASTIC,
	"rubber": Look.Kind.PLASTIC,
	"leather": Look.Kind.HIDE,
	"fabric": Look.Kind.FABRIC,
	"strap": Look.Kind.FELT,
	"lining": Look.Kind.FELT,
	"carpet": Look.Kind.FELT,
	"ribbon": Look.Kind.FELT,
	"black": Look.Kind.SMOOTH,
	"gloss": Look.Kind.SMOOTH,
	"chrome": Look.Kind.METAL,
	"mark": Look.Kind.LAMP,
	"alert": Look.Kind.LAMP,
	"insert": Look.Kind.FABRIC,
	"stitch": Look.Kind.FELT,
	"suede": Look.Kind.FELT,
	"harness": Look.Kind.FELT,
	"wood": Look.Kind.WOOD,
	"yellow": Look.Kind.SMOOTH,
	"blue": Look.Kind.SMOOTH,
	"amber": Look.Kind.SMOOTH,
	"crab": Look.Kind.SMOOTH,
	"shift": Look.Kind.LAMP,
	"steelHose": Look.Kind.METAL,
	"silver": Look.Kind.SMOOTH,
	"lacquer": Look.Kind.SMOOTH,
	"ivory": Look.Kind.SMOOTH,
	"red": Look.Kind.SMOOTH,
	"lime": Look.Kind.SMOOTH,
	"satin": Look.Kind.SMOOTH,
	"bone": Look.Kind.PLASTIC,
	"cream": Look.Kind.PLASTIC,
	"piping": Look.Kind.PLASTIC,
	"sand": Look.Kind.FELT,
	"foam": Look.Kind.FELT,
	"bitumen": Look.Kind.FELT,
	"inlay": Look.Kind.WOOD,
	"steel": Look.Kind.METAL,
	"brushed": Look.Kind.METAL,
	"brass": Look.Kind.METAL,
	"carbon": Look.Kind.CARBON,
	"shell": Look.Kind.CARBON,
	"fibre": Look.Kind.CARBON,
	"burnt": Look.Kind.BURNT,
	"sheet": Look.Kind.SHEET,
	"cage": Look.Kind.SMOOTH,
}
## Clear, so it has a shader of its own.
const CLEAR := "resin"
## Upholstery some cars leave the factory with instead of the woven cloth, by the name
## the mesh gives it.
const CLOTHS := {"ribbed": Look.Kind.RIBBED, "hide": Look.Kind.HIDE}
const UPHOLSTERED: PackedStringArray = ["fabric", "insert"]
## What the workshop swaps: the node of the mesh for each slot. The one of a style is
## called `<node>_<style>`, in the mesh of the car or among the Fittings; a style without
## its own keeps the original.
const SWAPS := {"steering": "SteeringWheel", "shifter": "GearLever", "brakes": "Handbrake"}
## Before the name of a material that came with a fitting and does not change with the car.
const OF_SHOP := "shop:"
## What a fitting shares with the car, so the upholstery and the colours reach it.
const SHARED: PackedStringArray = ["fabric", "vinyl", "stitch", "piping", "harness"]
const GAUGES: PackedStringArray = ["tacho", "boost", "trio"]
## The nitro on the floor: one node for each part, `Bottle_<style>`.
const BOTTLE := "Bottle"
## The light of the dashboard that the prints were drawn for. A car may come with another.
const FACTORY_LIGHT := Color("ff9e4d")
## How much of the street still comes in through each window film.
const FILMS := {"light": 0.86, "dark": 0.68, "limo": 0.46, "mirror": 0.72, "rainbow": 0.78}
## Shared with the painted body, so the bonnet follows its colour and rain.
const BODY_FINISH := {"pintura": "pintura", "trimOutside": "trim"}
const WINDOWS := {"glassFront": 0, "glassSide": 1, "glassRear": 2}
const MOVING := ["Handbrake", "Ribbon", "Gaiter"]

const STEERING_RATIO := 13.0
const STEERING_SOFT_LIMIT := deg_to_rad(330.0)
## Where the lever leans in each gear: across and along the car, radians.
const GATE := Vector2(0.17, 0.2)
const HANDBRAKE_UP := deg_to_rad(24.0)
const NEEDLE_RATE := 14.0
const LEVER_RATE := 11.0
## Where the first car seats its driver.
const FIRST_SEAT := Vector3(-0.36, 1.2, 0.27)
## The views that are measured from a part, not from the driver: the seats of each car
## stand somewhere else in relation to it.
const VIEWED_FROM := {"shifter": "GearLever", "brakes:hydraulic-handbrake": "Handbrake"}
## The long rod of an old car, on whose tip goes the lever of the workshop.
const LONG_ROD := "LeverRod"

const RIBBON_M := 0.11
const RIBBON_DAMPING := 1.7
const GRAVITY := 9.81

const STROKE_S := 0.62
const STROKE_RAD := 1.72
## Seconds between wipes in light and in heavy rain.
const WIPE_EVERY_S := Vector2(5.0, 1.9)
## Wetness from which water is falling and not only lying on the road.
const RAIN_FROM := 0.6

## Other files to look for the mesh in, instead of the car's own.
@export var model_paths := PackedStringArray()

## The driver's eyes, or null without the mesh.
var eye: CockpitCamera
## The lamp of whoever looks around in here with the car parked, 0 off to 1: no light of a
## closed room gets in through the windows.
var work_light := 0.0:
	set(value):
		work_light = value
		for material in _surfaces:
			material.set_shader_parameter("work_light", value)

var _car: Node3D
var _body: Node3D
var _model: Node3D
## Which car this is the inside of.
var _car_id := ""
## What the mesh says about its windows and wipers.
var _measures := {}
var _surfaces: Array[ShaderMaterial] = []
var _panes: Array[ShaderMaterial] = []
var _mirrors: Array[ShaderMaterial] = []
var _parts := {}
var _wipers: Array[Node3D] = []
var _rear_view: RearView
var _rests := {}
var _speed_needle: Node3D
var _rpm_needle: Node3D
var _top_rpm := DashPrints.TOP_RPM
var _gear_text: Label3D
var _trip_text: Label3D
var _brake_text: Label3D
var _inside := false
var _visited := false
var _made := {}
var _factory := {}
## The fittings that are on, by what they stand for: [style, nodes].
var _fitted := {}
var _gauges: Gauges
var _bonnet: Array[MeshInstance3D] = []
var _backlight := -1.0
var _steer := 0.0
var _gate := Vector2.ZERO
var _lever := 0.0
var _swing := Vector2.ZERO
var _swing_speed := Vector2.ZERO
var _clock := 0.0
var _wipe := 0.0
var _trip_m := 0.0


func _ready() -> void:
	_car = get_parent() as Node3D
	_body = _car.get_node_or_null("Body") as Node3D
	visible = false
	set_process(false)


## Builds the cabin the first time. False when there is no mesh for it.
func prepare() -> bool:
	if eye != null:
		return true
	if not _build():
		return false
	eye = CockpitCamera.new()
	eye.name = "CockpitCamera"
	eye.position = _seat()
	add_child(eye)
	if _body != null and _body.has_signal("dressed"):
		_body.connect("dressed", _on_dressed)
	if _car.has_signal("damaged"):
		_car.connect("damaged", _show_damage)
	set_process(true)
	return true


func _seat() -> Vector3:
	return (_model.get_node("DriverEye") as Node3D).position


func _body_id() -> String:
	return str(_body.get("car_id")) if _body != null and "car_id" in _body else Models.STOCK


func _on_dressed() -> void:
	if _body_id() == _car_id:
		_fit()
		return
	# Another car: nothing in here is of any use to it, but whoever looks through the
	# driver's eyes keeps them.
	for part in get_children():
		if part != eye:
			remove_child(part)
			part.queue_free()
	for list: Array in [_surfaces, _panes, _mirrors, _wipers, _bonnet]:
		list.clear()
	for table: Dictionary in [_parts, _rests, _made, _factory, _fitted]:
		table.clear()
	_backlight = -1.0
	if _build():
		eye.position = _seat()
	else:
		set_process(false)


func _build() -> bool:
	_car_id = _body_id()
	var from := Models.paths(_car_id, "cabin") if model_paths.is_empty() else model_paths
	_model = Models.bring(from, false)
	if _model == null:
		return false
	add_child(_model)
	var shell := _model.get_node_or_null("Cabin")
	_measures = shell.get_meta(&"extras", {}) if shell != null else {}
	_dress(_model)
	_fit_mirrors()
	_fit_dials()
	for part: String in MOVING:
		_loosen(_model.get_node(part))
	_gauges = Gauges.new(self, _car)
	add_child(_gauges)
	_fit()
	for side: String in ["WiperL", "WiperR"]:
		var wiper := _model.get_node(side) as Node3D
		_loosen(wiper)
		_wipers.append(wiper)
	_show_damage(false)
	return true


## True while the player looks out from the driver's seat.
func is_occupied() -> bool:
	return _inside


## Lets another camera look around in here, as in the garage.
func visit(inside: bool) -> void:
	if prepare():
		_visited = inside
		work_light = float(inside)
		_set_inside(inside)


## Where a view of the garage is measured from: the part it shows, or how far this car's
## driver sits from the one of the first car, whose cabin the others were made for.
func view_origin(shot: String) -> Vector3:
	if _model == null:
		return Vector3.ZERO
	var part: String = VIEWED_FROM.get(shot, VIEWED_FROM.get(shot.get_slice(":", 0), ""))
	if not part.is_empty():
		var at := (_model.get_node(part) as Node3D).position
		return at + Vector3.UP * (_rod_m() if part == "GearLever" else 0.0)
	return _seat() - FIRST_SEAT


## Which way a view of the garage looks. The brake under the dashboard is seen from the
## seats, and the one between them, from the dashboard.
func view_side(shot: String) -> Vector3:
	if _model == null or VIEWED_FROM.get(shot, "") != "Handbrake":
		return Vector3.ONE
	var brake := (_model.get_node("Handbrake") as Node3D).position
	var is_ahead := brake.z < (_model.get_node("GearLever") as Node3D).position.z + 0.05
	# From nearer: the bucket seats come almost to the lever.
	return Vector3(0.3, 1.0, -0.6) if is_ahead else Vector3.ONE


# How much longer the lever of this car is than the ones of the workshop.
func _rod_m() -> float:
	return float(_measures.get("lever", 0.0))


# The lever of the workshop follows the tip of the long rod, where there is one.
func _lean_lever(lean: Basis) -> void:
	var lever: Node3D = _parts["GearLever"]
	var rod := _model.get_node_or_null(LONG_ROD) as Node3D
	if rod != null and rod.visible:
		_place(rod, lean)
		var rest: Transform3D = _rests[rod]
		_rests[lever] = Transform3D(rest.basis, rest.origin + lean * (Vector3.UP * _rod_m()))
	_place(lever, lean)


# Puts on what the car wears inside. The street car has no bonnet of its own in here,
# so the ones of the workshop come in too.
func _fit() -> void:
	var look: Dictionary = _body.get("look") if _body != null and "look" in _body else {}
	var styles: Dictionary = look.get("styles", {})
	for slot: String in SWAPS:
		_swap(SWAPS[slot], styles.get(slot, ""))
	_seat_in(styles.get("seats", ""))
	_strip(styles.get("diet", ""))
	var gauges: String = styles.get("gauges", "")
	for style in GAUGES:
		(_model.get_node("Gauges_" + style) as Node3D).visible = style == gauges
	(_model.get_node("ShiftLight") as Node3D).visible = gauges == "tacho"
	_gauges.visible = gauges in GAUGES
	_gauges.fit(gauges, _model)
	var bottle := "%s_%s" % [BOTTLE, styles.get("nitro", "")]
	for node: Node3D in _model.find_children(BOTTLE + "*", "Node3D", false, false):
		node.visible = node.name == bottle
	_upholster(styles, look.get("tints", {}))
	var own := Color(str(_measures.get("dash", "#" + FACTORY_LIGHT.to_html(false))))
	_light_with((look.get("tints", {}) as Dictionary).get("dash", own))
	for pane in _panes:
		pane.set_shader_parameter("film", FILMS.get(styles.get("film", ""), 1.0))
	_bring_bonnet()


# Puts the part of this style where the one of the factory stands.
func _swap(stock: String, style: String) -> void:
	var original := _model.get_node(stock) as Node3D
	var chosen := "%s_%s" % [stock, style]
	var shown: Node3D = _model.get_node_or_null(chosen)
	if shown == null or not _fitted.get(stock, ["", []])[1].is_empty():
		var rest: Transform3D = _rests.get(original, original.transform)
		var own := _fit_piece(stock, chosen, [rest])
		shown = own[0] if not own.is_empty() else shown
	if shown == null:
		shown = original
	for node: Node3D in _model.get_children():
		if node.name == stock or node.name.begins_with(stock + "_"):
			node.visible = node == shown
	_loosen(shown)
	_parts[stock] = shown
	var rod := _model.get_node_or_null(LONG_ROD) as Node3D
	if stock == "GearLever" and rod != null:
		rod.visible = shown != original
		_loosen(rod)
		_lean_lever(Basis.IDENTITY)


# Brings a piece of the workshop, once for each place, and throws out the one that stood
# for the same thing. Nothing when the workshop does not have it.
func _fit_piece(what: String, piece: String, places: Array) -> Array:
	var on: Array = _fitted.get(what, ["", []])
	if on[0] == piece:
		return on[1]
	for old: Node3D in on[1]:
		_rests.erase(old)
		_model.remove_child(old)
		old.queue_free()
	var nodes: Array[Node3D] = []
	for place: Transform3D in places:
		var fresh := Fittings.take(piece)
		if fresh == null:
			break
		fresh.transform = place
		_dress(fresh, OF_SHOP)
		_model.add_child(fresh)
		nodes.append(fresh)
	_fitted[what] = [piece, nodes]
	# Whatever is new has yet to hear about the lights.
	_backlight = -1.0
	return nodes


# The seats of another shape stand where the two in front do.
func _seat_in(style: String) -> void:
	var at: Array = _measures.get("seat", [FIRST_SEAT.x, 0.0, 0.0])
	var places := []
	for side: float in [1.0, -1.0]:
		places.append(Transform3D(Basis.IDENTITY, Vector3(at[0] * side, at[1], at[2])))
	var shape: String = Trims.SHAPES.get(style, style)
	var own := _fit_piece("Seat", "%s_%s" % [Fittings.SEAT, shape], places)
	for seat: Node3D in own:
		_loosen(seat)
	_parts["Seats"] = own


# What the diet takes out, seats included, whoever made them.
func _strip(diet: String) -> void:
	for stock in Fittings.SEATS:
		(_model.get_node(stock) as Node3D).visible = true
	Fittings.strip(_model, diet)
	var own: Array = _parts["Seats"]
	for i in own.size():
		var stock := _model.get_node(Fittings.SEATS[i]) as Node3D
		(own[i] as Node3D).visible = stock.visible
		stock.visible = false


func _upholster(styles: Dictionary, tints: Dictionary) -> void:
	var chosen := Trims.of(styles, tints, _factory)
	for key: String in _factory:
		var how: Array = chosen.get(key, _factory[key])
		var material := _made[key] as ShaderMaterial
		material.set_shader_parameter("kind", how[0])
		material.set_shader_parameter("base", how[1])
		material.set_shader_parameter("thread_color", tints.get("stitch", Color.TRANSPARENT))


func _light_with(color: Color) -> void:
	for material in _surfaces:
		material.set_shader_parameter("backlight_color", color)
		material.set_shader_parameter("print_tinted", not color.is_equal_approx(FACTORY_LIGHT))


func _bring_bonnet() -> void:
	for old in _bonnet:
		old.queue_free()
	_bonnet.clear()
	if _body == null or not _body.has_method("pieces_of"):
		return
	for piece: MeshInstance3D in _body.call("pieces_of", "hood"):
		var copy := piece.duplicate() as MeshInstance3D
		copy.layers = LAYER
		copy.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		add_child(copy)
		_bonnet.append(copy)
		_body.call("adopt_copy", copy, piece)


func _process(delta: float) -> void:
	if (eye.current or _visited) != _inside:
		_set_inside(eye.current or _visited)
	_trip_m += absf(float(_car.call("speed_kmh"))) / 3.6 * delta
	if not _inside:
		return
	_clock = fposmod(_clock + delta, 3600.0)
	_move_controls(delta)
	_move_dials(delta)
	if _gauges.visible:
		_gauges.refresh(delta)
	_swing_ribbon(delta)
	_run_wipers(delta)
	_light_up()
	_rear_view.refresh(delta)


func _set_inside(value: bool) -> void:
	_inside = value
	visible = value
	if _body != null:
		_body.visible = not value
	if not value:
		_rear_view.stop()
	occupied.emit(value)


# Broken glass in front of the driver, and the mirrors that are gone.
func _show_damage(_crash: bool) -> void:
	if not _car.has_method("damage_report"):
		return
	var report: Dictionary = _car.call("damage_report")
	for pane in _panes:
		pane.set_shader_parameter("cracks", report["cracks"])
	for side in 2:
		var mirror := _model.get_node(["MirrorLeft", "MirrorRight"][side]) as Node3D
		mirror.visible = report["lost"][side] == 0


# Gives each mesh its surface. The ones of a fitting keep the colour they came with,
# whatever the car, but for what they share with it.
func _dress(root: Node3D, prefix := "") -> void:
	for mesh: MeshInstance3D in root.find_children("*", "MeshInstance3D", true, false):
		mesh.layers = LAYER
		mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		var original := mesh.mesh.surface_get_material(0) as StandardMaterial3D
		var key := original.resource_name
		var own := key if key in SHARED else prefix + key
		if not _made.has(own):
			_made[own] = _material(key, original)
			if own == key and SURFACES.has(key):
				_factory[key] = [_kind_of(key), original.albedo_color]
		mesh.material_override = _made[own]
		if BODY_FINISH.has(key) and _body != null and _body.has_method("adopt"):
			_body.call("adopt", mesh)


func _material(key: String, original: StandardMaterial3D) -> Material:
	if BODY_FINISH.has(key):
		var painted: Material = null
		if _body != null and _body.has_method("finish_material"):
			painted = _body.call("finish_material", BODY_FINISH[key])
		return painted if painted != null else original
	var material := ShaderMaterial.new()
	if WINDOWS.has(key):
		material.shader = GLASS
		material.set_shader_parameter("window", WINDOWS[key])
		Models.tell(material, _measures)
		_panes.append(material)
	elif key == CLEAR:
		_paint(material, Look.Kind.SMOOTH, original.albedo_color)
		material.shader = RESIN
	elif SURFACES.has(key):
		_paint(material, _kind_of(key), original.albedo_color)
	else:
		return original
	return material


func _kind_of(key: String) -> Look.Kind:
	var cloth: String = _measures.get("cloth", "")
	return CLOTHS[cloth] if key in UPHOLSTERED and CLOTHS.has(cloth) else SURFACES[key]


func _paint(material: ShaderMaterial, kind: Look.Kind, color: Color) -> void:
	material.shader = SURFACE
	material.set_shader_parameter("kind", kind)
	material.set_shader_parameter("base", color)
	Models.tell(material, _measures)
	material.set_shader_parameter("cluster", (_model.get_node("Cluster") as Node3D).position)
	material.set_shader_parameter("work_light", work_light)
	_surfaces.append(material)


func _fit_mirrors() -> void:
	_rear_view = RearView.new()
	_rear_view.hidden_layers = LAYER
	_rear_view.watch_from(_car)
	add_child(_rear_view)
	for mirror: String in ["MirrorInner", "MirrorLeft", "MirrorRight"]:
		var holder := _model.get_node(mirror) as Node3D
		var material := ShaderMaterial.new()
		material.shader = MIRROR
		Models.tell(material, _measures)
		material.set_shader_parameter("rear_view", _rear_view.get_texture())
		material.set_shader_parameter("opening_tan", RearView.opening_tan())
		material.set_shader_parameter("pivot", holder.position)
		material.set_shader_parameter("stance", holder.basis)
		material.set_shader_parameter("inside", mirror == "MirrorInner")
		for glass: MeshInstance3D in holder.find_children("*", "MeshInstance3D", true, false):
			glass.material_override = material
		_mirrors.append(material)


func _fit_dials() -> void:
	var cluster := _model.get_node("Cluster") as Node3D
	var radio := _model.get_node("Radio") as Node3D
	var face := print_face(cluster, DashPrints.FACE, DashPrints.face_region())
	face.set_shader_parameter("print_arched", true)
	var display := print_face(radio, DashPrints.RADIO, DashPrints.radio_region())
	var prints := DashPrints.new(float(_car.call("redline_rpm")))
	_top_rpm = prints.top_rpm
	prints.drawn.connect(
		func(picture: Texture2D) -> void:
			face.set_shader_parameter("print_map", picture)
			display.set_shader_parameter("print_map", picture)
	)
	add_child(prints)
	_speed_needle = needle(cluster, DashPrints.SPEED_AT)
	_rpm_needle = needle(cluster, DashPrints.RPM_AT)
	_gear_text = _label(cluster, Vector2(0, 0.012), 72, Vao.INK)
	_trip_text = _label(cluster, DashPrints.SPEED_AT + Vector2(0, -0.0335), 24, Vao.MUTED)
	_brake_text = _label(cluster, Vector2(0, -0.026), 34, Vao.HOT)
	_brake_text.text = "(!)"


## A flat surface that shows a part of a printed picture.
func print_face(holder: Node3D, size: Vector2, region: Vector4) -> ShaderMaterial:
	var quad := QuadMesh.new()
	quad.size = size
	var material := ShaderMaterial.new()
	_paint(material, Look.Kind.DIAL, Color.BLACK)
	material.set_shader_parameter("print_region", region)
	_attach(holder, quad, material, Vector3.ZERO)
	return material


## A needle over a dial. `size` 1 fits the ones the car comes with.
func needle(cluster: Node3D, at: Vector2, size := 1.0) -> Node3D:
	var pivot := Node3D.new()
	pivot.position = Vector3(at.x, at.y, 0.003)
	pivot.scale = Vector3(size, size, 1.0)
	cluster.add_child(pivot)
	var blade := PrismMesh.new()
	blade.size = Vector3(0.0034, 0.05, 0.001)
	_attach(pivot, blade, _lamp(Vao.HOT, 0.9), Vector3(0, 0.019, 0))
	var cap := CylinderMesh.new()
	cap.top_radius = 0.0052
	cap.bottom_radius = 0.0064
	cap.height = 0.004
	cap.radial_segments = 24
	var knob := ShaderMaterial.new()
	_paint(knob, Look.Kind.SMOOTH, Color("111214"))
	_attach(pivot, cap, knob, Vector3(0, 0, 0.002)).rotation.x = PI * 0.5
	_loosen(pivot)
	return pivot


func _lamp(color: Color, glow: float) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	_paint(material, Look.Kind.LAMP, color)
	material.set_shader_parameter("glow", glow)
	return material


func _attach(holder: Node3D, mesh: Mesh, material: Material, at: Vector3) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.mesh = mesh
	node.material_override = material
	node.layers = LAYER
	node.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	node.position = at
	holder.add_child(node)
	return node


func _label(holder: Node3D, at: Vector2, size: int, color: Color) -> Label3D:
	var label := Label3D.new()
	label.font = Vao.font()
	label.font_size = size
	label.pixel_size = 0.00028
	label.outline_size = 0
	label.modulate = color
	label.layers = LAYER
	label.position = Vector3(at.x, at.y, 0.0012)
	holder.add_child(label)
	return label


# Moved by hand every frame, so the engine must not smooth it a second time.
func _loosen(part: Node3D) -> void:
	part.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	if not _rests.has(part):
		_rests[part] = part.transform
	_parts[String(part.name)] = part
	_place(part, Basis.IDENTITY)


# Turns a part about its own pivot and tells its material where it is.
func _place(part: Node3D, turn: Basis) -> void:
	var rest: Transform3D = _rests[part]
	part.transform = Transform3D(rest.basis * turn, rest.origin)
	var in_car := part.transform
	var above := part.get_parent() as Node3D
	while above != null and above != _model:
		in_car = above.transform * in_car
		above = above.get_parent() as Node3D
	var q := in_car.basis.get_rotation_quaternion()
	for mesh: Node in part.get_children():
		if mesh is GeometryInstance3D:
			var shape := mesh as GeometryInstance3D
			shape.set_instance_shader_parameter("turn", Vector4(q.x, q.y, q.z, q.w))
			shape.set_instance_shader_parameter("pivot", in_car.origin)


func _move_controls(delta: float) -> void:
	var wheels := float(_car.call("steer_angle")) * STEERING_RATIO
	var wanted := STEERING_SOFT_LIMIT * tanh(wheels / STEERING_SOFT_LIMIT)
	_steer = lerpf(_steer, wanted, 1.0 - exp(-LEVER_RATE * delta))
	_place(_parts["SteeringWheel"], Basis(Vector3.BACK, _steer))

	var gear := int(_car.call("gear"))
	var gate := Vector2.ZERO
	if gear != 0:
		# 1 and 2 on the left, 5 and reverse on the right, odd gears forward.
		var slot := 6 if gear < 0 else gear
		var column := floorf((slot - 1) / 2.0) - 1.0
		gate = Vector2(column, -1.0 if slot % 2 == 1 else 1.0) * GATE
	_gate = _gate.lerp(gate, 1.0 - exp(-LEVER_RATE * delta))
	var lean := Basis.from_euler(Vector3(_gate.y, 0.0, -_gate.x))
	_lean_lever(lean)
	# The leather around the lever is sewn to the console: its foot stays, its top goes along.
	var along := lean.y / lean.y.y
	_place(_parts["Gaiter"], Basis(Vector3.RIGHT, along, Vector3.BACK))

	_lever = lerpf(_lever, float(_car.call("handbrake_lever")), 1.0 - exp(-LEVER_RATE * delta))
	_place(_parts["Handbrake"], Basis(Vector3.RIGHT, _lever * HANDBRAKE_UP))


func _move_dials(delta: float) -> void:
	var k := 1.0 - exp(-NEEDLE_RATE * delta)
	var speed := absf(float(_car.call("speed_kmh"))) / DashPrints.TOP_KMH
	var rpm := maxf(float(_car.call("rpm")), 0.0) / _top_rpm
	for pair: Array in [[_speed_needle, speed], [_rpm_needle, rpm]]:
		var needle: Node3D = pair[0]
		needle.rotation.z = lerpf(needle.rotation.z, DashPrints.needle_turn(pair[1]), k)
	_gear_text.text = String(_car.call("gear_label"))
	_trip_text.text = ("%05.1f" % (_trip_m / 1000.0)).replace(".", ",")
	_brake_text.visible = _lever > 0.12


# A pendulum on the mirror: the car's push swings it, gravity brings it back.
func _swing_ribbon(delta: float) -> void:
	var push: Vector3 = _car.call("acceleration")
	var step := minf(delta, 0.05) * 0.5
	for i in 2:
		var pull := Vector2(-push.x, -push.z) / RIBBON_M - _swing * GRAVITY / RIBBON_M
		_swing_speed += (pull * 0.6 - _swing_speed * RIBBON_DAMPING) * step
		_swing = (_swing + _swing_speed * step).limit_length(1.1)
	_place(_parts["Ribbon"], Basis.from_euler(Vector3(-_swing.y, 0.0, _swing.x)))


func _run_wipers(delta: float) -> void:
	var water := float(_body.get("wetness")) if _body != null and "wetness" in _body else 0.0
	var rain := clampf((water - RAIN_FROM) / (1.0 - RAIN_FROM), 0.0, 1.0)
	var every := lerpf(WIPE_EVERY_S.x, WIPE_EVERY_S.y, rain)
	var wiping := rain > 0.0
	# A stroke under way finishes before the blades rest.
	if wiping or _wipe > 0.0 and _wipe < 2.0 * STROKE_S:
		var before := _wipe
		_wipe = fposmod(_wipe + delta, every)
		if before == 0.0 or _wipe < before or before < STROKE_S and _wipe >= STROKE_S:
			wiped.emit()
	else:
		_wipe = 0.0
	var share := clampf(_wipe / STROKE_S, 0.0, 2.0)
	var angle := STROKE_RAD * 0.5 * (1.0 - cos(PI * share))
	for wiper in _wipers:
		_place(wiper, Basis(Vector3.BACK, angle))
	var airflow := clampf(absf(float(_car.call("speed_kmh"))) / 110.0, 0.0, 1.0)
	for pane in _panes:
		pane.set_shader_parameter("rain", rain)
		pane.set_shader_parameter("clock_s", _clock)
		pane.set_shader_parameter("airflow", airflow)
		pane.set_shader_parameter("wiping", wiping)
		pane.set_shader_parameter("stroke", Vector4(STROKE_RAD, STROKE_S, every, _wipe))


func _light_up() -> void:
	var lit := 1.0 if _body != null and bool(_body.get("running_lights")) else 0.15
	if is_equal_approx(lit, _backlight):
		return
	_backlight = lit
	for material in _surfaces:
		material.set_shader_parameter("backlight", lit)
	for material in _mirrors:
		material.set_shader_parameter("powered", 1.0)
