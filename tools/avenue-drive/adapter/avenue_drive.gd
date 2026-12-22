# Non-invasive driving adapter for Codex's Paulista avenue (V02-V07).
# Instantiates the chosen art/lab scene untouched, mutes its inspection hotkeys
# so W/A/S/D/Space/C/B/M/R drive the car cleanly, replaces the static hero car
# with the Rust/Jolt DcCar, and maps F1..F5 to live weather and lighting.
extends Node3D

const Colliders := preload("res://avenue_colliders.gd")
const Smoke := preload("res://avenue_smoke.gd")
const SURFACES := ["wet", "damp", "dry"]
const SURFACE_LABELS := {
	"wet": "CHUVA",
	"damp": "PISTA ÚMIDA",
	"dry": "PISTA SECA",
}
const LAMP_LABELS := {"mixed": "POSTES MISTOS", "led": "POSTES LED", "sodium": "POSTES DE SÓDIO"}
const SHOP_LABELS := {
	"open": "PADARIA ABERTA", "closing": "PADARIA FECHANDO", "closed": "PADARIA FECHADA"
}
const COMMANDS := [
	["CHUVA, ÚMIDO, SECO", "F1", ""],
	["NOITE E DIA", "F2", ""],
	["POSTES", "F3", ""],
	["VIATURA", "F4", ""],
	["PADARIA", "F5", ""],
	["VOLTAR AO INÍCIO", "HOME", ""],
]
# Water on the paint for each road condition, and the city dirt the car carries.
const PAINT_WETNESS := {"wet": 1.0, "damp": 0.4, "dry": 0.0}
const PAINT_DIRT := 0.55
const SHOP_MODES := ["open", "closing", "closed"]
# Render layer of the car body, so its own tail glow lights the road but not
# the bodywork (at full brake it used to wash the whole rear in flat red).
const CAR_LAYER := 2
const START_POS := Vector3(1.75, 0.12, 2.0)

var lab: Node
var colliders := Colliders.new()

var _scene_path := "res://night.tscn"
var _version_tag := "night"
var _cache_dir := ""
var _surface := "wet"
var _lamps := "mixed"
var _shop := "open"
var _day := false
var _patrol := true
var _bakery_lit := true
var _steady := false
var _ssr := false
var _drive_smoke := false
var _diag := PackedStringArray()

var _hero_headlights: Array[SpotLight3D] = []
var _hero_taillights: Array[OmniLight3D] = []
var _smoke: RefCounted
var _dressed := []
var _wind_clock := 0.0
var _walk_clock := 7.8
var _walk_pause := 0.0

@onready var _collider_root: Node3D = $Colliders
@onready var _car: RigidBody3D = $Car
@onready var _camera: Camera3D = $ChaseCamera
@onready var _hud: CanvasLayer = $Hud


func _ready() -> void:
	_parse_args()
	_mount_lab()
	_hide_static_hero()
	_shield_car_from_tail_glow()
	colliders.build(_collider_root, lab)
	colliders.apply_surface(String(lab.get("condition")))
	if "patrol_on" in lab:
		colliders.set_patrol_enabled(bool(lab.get("patrol_on")))
	_camera.make_current()
	_setup_hud()
	_sync_car_effects(0.0)
	if _drive_smoke:
		_smoke = Smoke.new()
		_smoke.call("attach", self, _car)


func _process(delta: float) -> void:
	if lab == null:
		return
	_sync_car_effects(delta)


func _physics_process(delta: float) -> void:
	if _smoke != null:
		_smoke.call("step", delta)


func _unhandled_key_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed or key.echo:
		return
	match key.keycode:
		KEY_F1:
			_cycle_surface()
		KEY_F2:
			_toggle_day()
		KEY_F3:
			cycle_lamps()
		KEY_F4:
			toggle_patrol()
		KEY_F5:
			_cycle_bakery()
		KEY_HOME:
			respawn_car(START_POS)
		KEY_F11:
			var win := get_window()
			var full := win.mode == Window.MODE_FULLSCREEN
			win.mode = Window.MODE_WINDOWED if full else Window.MODE_FULLSCREEN


# V02 to V04 are night-only scenes without a "day" property, and get() returns
# null there, which bool() refuses.
func is_day() -> bool:
	return "day" in lab and bool(lab.get("day"))


func set_surface_state(state: String) -> void:
	if lab == null or not SURFACES.has(state):
		return
	lab.call("set_surface", state)
	colliders.apply_surface(state)
	_hud.call("notify", SURFACE_LABELS[state])


func cycle_lamps() -> void:
	if lab == null or not ("setting" in lab):
		return
	var schemes: Array = lab.get("SCHEMES")
	var current := String(lab.get("setting"))
	var next := String(schemes[(schemes.find(current) + 1) % schemes.size()])
	lab.call("configure", next, bool(lab.get("bakery_on")), bool(lab.get("patrol_on")))
	_hud.call("notify", LAMP_LABELS.get(next, next))


func toggle_patrol() -> void:
	if lab == null or not ("patrol_on" in lab):
		return
	var next := not bool(lab.get("patrol_on"))
	lab.call("configure", String(lab.get("setting")), bool(lab.get("bakery_on")), next)
	colliders.set_patrol_enabled(next)
	_hud.call("notify", "VIATURA NA ÁREA" if next else "SEM VIATURA")


func respawn_car(at: Vector3) -> void:
	_car.global_transform = Transform3D(Basis.IDENTITY, at - Vector3.UP * 0.38)
	_car.call("reset_car")


func _parse_args() -> void:
	for arg in OS.get_cmdline_user_args():
		var eq := arg.find("=")
		if eq < 0:
			continue
		var key := arg.substr(0, eq)
		var val := arg.substr(eq + 1)
		_apply_arg(key, val)


func _apply_arg(key: String, val: String) -> void:
	match key:
		"scene":
			_scene_path = val
		"version":
			_version_tag = val
		"cache":
			_cache_dir = val
		"surface":
			_surface = val
		"lamps":
			_lamps = val
		"shop":
			_shop = val
		"day":
			_day = val == "1"
		"patrol":
			_patrol = val == "1"
		"bakery":
			_bakery_lit = val == "1"
		"steady":
			_steady = val == "1"
		"ssr":
			_ssr = val == "1"
		"drive_smoke":
			_drive_smoke = val == "1"
		"diag":
			_diag = val.split(",", false)


func _build_lab_switches() -> PackedStringArray:
	var out := PackedStringArray(["chase", _surface])
	for item in _diag:
		out.append(item)
	if _version_tag == "night":
		out.append("lamps-" + _lamps)
		if not _patrol:
			out.append("no-patrol")
		if not _bakery_lit:
			out.append("unlit")
		if _steady:
			out.append("steady")
	if _day:
		out.append("day")
	if _shop != "open":
		out.append(_shop)
	if _ssr:
		out.append("ssr")
	return out


func _mount_lab() -> void:
	var packed := load(_scene_path) as PackedScene
	lab = packed.instantiate()
	if not _cache_dir.is_empty():
		lab.set("cache", _cache_dir)
	lab.set("switches", _build_lab_switches())
	add_child(lab)
	# Prevent lab hotkeys (A, S, D, Space, B, M, R) from fighting driving inputs.
	lab.set_process_unhandled_key_input(false)
	var lab_cam := lab.get("camera") as Camera3D
	if lab_cam != null:
		lab_cam.current = false


func _hide_static_hero() -> void:
	for child in lab.get_children():
		if child is Label3D and (child as Label3D).text == "DU CORRE":
			(child as Label3D).visible = false
		elif child is SpotLight3D and absf((child as Node3D).position.z + 2.04) < 0.1:
			_hero_headlights.append(child as SpotLight3D)
		elif child is OmniLight3D and absf((child as Node3D).position.z - 2.12) < 0.1:
			_hero_taillights.append(child as OmniLight3D)
		elif (
			child is Node3D and (child as Node3D).position.is_equal_approx(Vector3(1.75, 0.0, 0.0))
		):
			if not child.find_children("*", "MeshInstance3D", true, false).is_empty():
				(child as Node3D).visible = false
	_hero_headlights.sort_custom(func(a, b): return a.position.x < b.position.x)
	_hero_taillights.sort_custom(func(a, b): return a.position.x < b.position.x)


func _shield_car_from_tail_glow() -> void:
	for node in _car.find_children("*", "VisualInstance3D", true, false):
		(node as VisualInstance3D).layers = CAR_LAYER
	for light in _hero_taillights:
		light.light_cull_mask &= ~CAR_LAYER


# The map shows what the scene really has: the avenue, its cross-street and the
# building lots Codex lays out (V05 on).
func _setup_hud() -> void:
	var streets := [
		{
			"points": PackedVector2Array([Vector2(0, 16), Vector2(0, -212)]),
			"width": 14.0,
			"main": true,
			"name": "AV. PAULISTA",
		},
		{"points": PackedVector2Array([Vector2(-46, -30), Vector2(46, -30)]), "width": 12.0},
	]
	var blocks := []
	var lots: Variant = lab.get("lots")
	if lots is Array:
		for lot: Array in lots:
			var size := Vector2(float(lot[2]), float(lot[3]))
			blocks.append(Rect2(Vector2(float(lot[0]), float(lot[1])) - size * 0.5, size))
	_hud.call("set_streets", streets, blocks)
	_hud.get_node("PauseMenu").set("extra_commands", COMMANDS)


func _cycle_surface() -> void:
	var current := String(lab.get("condition"))
	var next := String(SURFACES[(SURFACES.find(current) + 1) % SURFACES.size()])
	set_surface_state(next)


func _toggle_day() -> void:
	if lab.has_method("set_day"):
		lab.call("set_day", not is_day())
		_hud.call("notify", "DIA" if is_day() else "NOITE")


func _cycle_bakery() -> void:
	if "bakery_on" in lab and not bool(lab.get("bakery_on")):
		lab.call("configure", String(lab.get("setting")), true, bool(lab.get("patrol_on")))
		_hud.call("notify", "PADARIA ACESA")
		return
	var store: Node = lab.get("store")
	if store == null or not lab.has_method("set_service"):
		return
	var current := String(store.get("mode"))
	var idx := SHOP_MODES.find(current)
	if "bakery_on" in lab and current == "closed":
		lab.call("set_service", "open")
		lab.call("configure", String(lab.get("setting")), false, bool(lab.get("patrol_on")))
	else:
		lab.call("set_service", String(SHOP_MODES[(idx + 1) % SHOP_MODES.size()]))
	var mode := String(store.get("mode"))
	var lit := not ("bakery_on" in lab) or bool(lab.get("bakery_on"))
	_hud.call("notify", SHOP_LABELS.get(mode, mode) if lit else "PADARIA APAGADA")


func _sync_car_effects(delta: float) -> void:
	var car_xf := _car.global_transform
	var brake := float(_car.call("brake_light")) if _car.has_method("brake_light") else 0.0
	var daytime := is_day()
	_dress_car(daytime)

	for i in _hero_headlights.size():
		var side := -1.0 if i == 0 else 1.0
		var local_xf := Transform3D(Basis(Vector3.RIGHT, -0.10), Vector3(side * 0.589, 0.64, -2.08))
		_hero_headlights[i].global_transform = car_xf * local_xf

	for i in _hero_taillights.size():
		var side := -1.0 if i == 0 else 1.0
		_hero_taillights[i].global_position = car_xf * Vector3(side * 0.60, 0.82, 1.94)
		_hero_taillights[i].light_energy = lerpf(0.08, 1.55, brake) * (0.15 if daytime else 1.0)

	_sync_wet_reflections(car_xf, brake, daytime)
	_sync_atmosphere(delta)


# Lamps and paint of the car's own model. The V08 lab brings its own body and
# finish, without this script.
func _dress_car(daytime: bool) -> void:
	var state := [daytime, String(lab.get("condition"))]
	var body := _car.get_node("Body")
	if state == _dressed or not body.has_method("set_weather"):
		return
	_dressed = state
	body.set("running_lights", not daytime)
	body.call("set_weather", PAINT_WETNESS.get(state[1], 0.0), PAINT_DIRT)


func _sync_wet_reflections(car_xf: Transform3D, brake: float, daytime: bool) -> void:
	var sources: PackedVector3Array = lab.get("source_positions")
	var colors: PackedVector3Array = lab.get("source_colors")
	if sources.size() != 14 or colors.size() != 14:
		return
	var red := Color("ff1025").srgb_to_linear() * lerpf(0.24, 1.35, brake)
	if daytime:
		red *= 0.05
	var tint := Vector3(red.r, red.g, red.b)
	sources[10] = car_xf * Vector3(-0.60, 0.82, 1.90)
	sources[11] = car_xf * Vector3(0.60, 0.82, 1.90)
	colors[10] = tint
	colors[11] = tint
	lab.set("source_positions", sources)
	lab.set("source_colors", colors)
	var road_mat := lab.get("road") as ShaderMaterial
	if road_mat != null:
		road_mat.set_shader_parameter("sources", sources)
		road_mat.set_shader_parameter("radiance", colors)


func _sync_atmosphere(delta: float) -> void:
	var active_cam := get_viewport().get_camera_3d()
	var anchor := active_cam.global_position if active_cam != null else _car.global_position
	var weather := lab.get("weather") as Node3D
	if weather != null:
		weather.position = Vector3(anchor.x, 9.0, anchor.z - 4.0)

	var grove: Variant = lab.get("grove")
	if grove != null and delta > 0.0:
		_wind_clock += delta
		(grove as RefCounted).call("set_wind_time", _wind_clock)

	_sync_pedestrian(delta)


func _sync_pedestrian(delta: float) -> void:
	if not ("walker" in lab):
		return
	var walker: RefCounted = lab.get("walker")
	var root := walker.get("root") as Node3D
	if root == null or not root.visible:
		return

	var car_dist := _car.global_position.distance_to(Vector3(0.0, 0.0, -21.0))
	if _walk_clock >= 12.45:
		walker.call("walk", -1.0)
		root.transform = Transform3D(Basis(Vector3.UP, PI), Vector3(7.65, 0.14, -20.2))
		lab.call("_drop_cover")
		_walk_pause += delta
		if _walk_pause > 5.0 and car_dist > 26.0:
			_walk_pause = 0.0
			_walk_clock = -0.55
		return

	# Wait on the left curb ramp if the car is close before entering the lane.
	if _walk_clock < 1.0 and car_dist < 16.0:
		walker.call("walk", _walk_clock)
		lab.call("_drop_cover")
		return

	_walk_clock += delta
	walker.call("walk", _walk_clock)
	lab.call("_drop_cover")
