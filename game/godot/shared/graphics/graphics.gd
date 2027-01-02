# How much work the picture gets: what each level of GRÁFICOS turns on, in any scene
# that has this node. The scene says where its environment, its sun and the player's
# car are; whoever draws something of its own by level listens to `applied`.
extends Node

## `look` is one of LEVELS, already in force.
signal applied(look: Dictionary)

const GameSettings := preload("res://shared/settings/game_settings.gd")
const CarMirror := preload("res://cars/finish/car_mirror.gd")
const MotionBlur := preload("res://shared/graphics/motion_blur.gd")
const Puffs := preload("res://feedback/puffs.gd")
const FrameKeeper := preload("res://shared/graphics/frame_keeper.gd")
const GameWindow := preload("res://shared/settings/game_window.gd")

## msaa: samples per pixel. The buffers of bounced light and of reflections come out
## striped with it, so the two higher levels do without, and the top one draws more
## pixels than the screen has (`pixels`, per side) instead. Smoothing over time leaves
## trails of the traffic, whose instances change places.
## mist: air with volume, that shows the beams of light, and in how many cells a side.
## mirror: how the car's paint sees the street. lamp_shadows_m: how far from the camera
## the street lamps throw shadows. sun_m and sun_px: reach and size of the sun's.
## sun_blur: how soft the edge of its shadow is, in points of the shadow map, and sun_soft:
## how many samples smooth it.
## shop_lights: how many shop windows light the street in front of them.
## smoke_stops: how finely each puff of smoke is worked out; 0 draws it flat.
## blur: samples of the streaks of speed; 0 goes without them.
## floor_mirror: points per side of the reflection of a waxed floor, for each one of the
## screen; 0 leaves the floor dull.
## crowd_shadows: whether the traffic and the people have one of their own.
const LEVELS := {
	"light":
	{
		"msaa": Viewport.MSAA_DISABLED,
		"pixels": 1.0,
		"ssao": false,
		"ssil": false,
		"ssr": false,
		"ssr_whole": false,
		"mist": false,
		"mist_cells": 64,
		"mirror": CarMirror.Pace.STILL,
		"lamp_shadows_m": 0.0,
		"sun_m": 110.0,
		"sun_px": 2048,
		"sun_blur": 1.0,
		"sun_soft": RenderingServer.SHADOW_QUALITY_SOFT_VERY_LOW,
		"soft": RenderingServer.SHADOW_QUALITY_SOFT_VERY_LOW,
		"smoke_stops": 0,
		"crowd_shadows": false,
		"shop_lights": 0,
		"blur": 0,
		"floor_mirror": 0.0,
		"mesh_px": 2.0,
	},
	"normal":
	{
		"msaa": Viewport.MSAA_2X,
		"pixels": 1.0,
		"ssao": true,
		"ssil": false,
		"ssr": false,
		"ssr_whole": false,
		"mist": true,
		"mist_cells": 64,
		"mirror": CarMirror.Pace.SLOW,
		"lamp_shadows_m": 0.0,
		"sun_m": 180.0,
		"sun_px": 4096,
		"sun_blur": 1.5,
		"sun_soft": RenderingServer.SHADOW_QUALITY_SOFT_MEDIUM,
		"soft": RenderingServer.SHADOW_QUALITY_SOFT_LOW,
		"smoke_stops": 0,
		"crowd_shadows": false,
		"shop_lights": 0,
		"blur": 8,
		"floor_mirror": 0.5,
		"mesh_px": 1.0,
	},
	"high":
	{
		"msaa": Viewport.MSAA_DISABLED,
		"pixels": 1.0,
		"ssao": true,
		"ssil": true,
		"ssr": true,
		"ssr_whole": false,
		"mist": true,
		"mist_cells": 96,
		"mirror": CarMirror.Pace.SLOW,
		"lamp_shadows_m": 24.0,
		"sun_m": 180.0,
		"sun_px": 4096,
		"sun_blur": 2.0,
		"sun_soft": RenderingServer.SHADOW_QUALITY_SOFT_HIGH,
		"soft": RenderingServer.SHADOW_QUALITY_SOFT_MEDIUM,
		"smoke_stops": 4,
		"crowd_shadows": true,
		"shop_lights": 6,
		"blur": 14,
		"floor_mirror": 0.5,
		"mesh_px": 1.0,
	},
	"top":
	{
		"msaa": Viewport.MSAA_DISABLED,
		"pixels": 1.4,
		"ssao": true,
		"ssil": true,
		"ssr": true,
		"ssr_whole": true,
		"mist": true,
		"mist_cells": 128,
		"mirror": CarMirror.Pace.LIVE,
		"lamp_shadows_m": 48.0,
		"sun_m": 240.0,
		"sun_px": 8192,
		"sun_blur": 3.0,
		"sun_soft": RenderingServer.SHADOW_QUALITY_SOFT_ULTRA,
		"soft": RenderingServer.SHADOW_QUALITY_SOFT_ULTRA,
		"smoke_stops": 7,
		"crowd_shadows": true,
		"shop_lights": 14,
		"blur": 20,
		"floor_mirror": 0.75,
		"mesh_px": 0.5,
	},
}
## Who goes through the levels in the menu only sees the one they stop at, s.
const PAUSE_S := 0.45
## How thick the reflections take what they see to be, m: as wide as a car. A ray that
## goes in under the sills is lost with less, and a strip of sky shows on the wet road
## between the tyres and their own reflection.
const MIRROR_DEPTH_M := 1.8

## The gap that keeps a wall out of its own shadow. The engine widens it with the blur,
## until the car throws none: here it shrinks as the blur grows, a little more than that.
const SHADOW_GAP := 0.1
const GAP_SHRINK := 1.4

# In force since the game opened: the sun's and the lamps'.
static var _soft := -Vector2i.ONE

## Empty for a place that lights its own air whatever the level.
@export var environment_path := NodePath("../WorldEnvironment")
@export var sun_path: NodePath
@export var car_path: NodePath

## Screens beside the main one, and cars beside the player's, that get the same. Call
## `apply` after filling them.
var views: Array[Viewport] = []
var cars: Array[Node3D] = []

## What is in force, one of LEVELS.
var look: Dictionary = LEVELS["normal"]

## Whether the picture gives way where the card cannot keep up. Tests and photos want
## always the same one.
var gives_way := GameWindow.is_ours()

var _settings: RefCounted
var _wait := 0.0
var _keeper := FrameKeeper.new()
var _last := 0


## The level the player chose, for who has no such node in its scene.
static func chosen() -> Dictionary:
	return LEVELS[GameSettings.shared().call("value", GameSettings.GRAPHICS)]


func _ready() -> void:
	# The settings page opens with the game paused.
	process_mode = Node.PROCESS_MODE_ALWAYS
	_settings = GameSettings.shared()
	_settings.connect("changed", _on_changed)
	if gives_way:
		RenderingServer.viewport_set_measure_render_time(get_viewport().get_viewport_rid(), true)
	apply()


func _exit_tree() -> void:
	_settings.disconnect("changed", _on_changed)


func _on_changed(key: String) -> void:
	if key == GameSettings.GRAPHICS:
		_wait = PAUSE_S


func _process(delta: float) -> void:
	if _wait > 0.0:
		_wait -= delta
		if _wait <= 0.0 and chosen() != look:
			apply()
	elif gives_way:
		_follow()


func _follow() -> void:
	var now := Time.get_ticks_usec()
	var frame := (now - _last) / 1000.0
	_last = now
	if look["pixels"] <= 1.0 and look["mirror"] != CarMirror.Pace.LIVE:
		return
	var view := get_viewport().get_viewport_rid()
	var card := RenderingServer.viewport_get_measured_render_time_gpu(view)
	if _keeper.follow(frame, card, look["pixels"]):
		_give_way()


func _give_way() -> void:
	for view in _all_views():
		view.scaling_3d_scale = _keeper.pixels(look["pixels"])
	_polish(get_node_or_null(car_path) as Node3D, _mirror_pace())


func _mirror_pace() -> int:
	var pace: int = look["mirror"]
	return pace if _keeper.is_mirror_live() else mini(pace, CarMirror.Pace.SLOW)


func _all_views() -> Array[Viewport]:
	var all: Array[Viewport] = [get_viewport()]
	all.append_array(views)
	return all


## What the shaders are built for. Whoever brings a scene in calls this before the first
## one is asked for: when the softness of the shadows is set, even to what it was, the
## engine waits for the last shader on its way and throws all of them away.
static func prepare(all: Array[Viewport]) -> void:
	var wanted := chosen()
	for view in all:
		view.msaa_3d = wanted["msaa"]
		view.scaling_3d_scale = wanted["pixels"]
		view.mesh_lod_threshold = wanted["mesh_px"]
	RenderingServer.directional_shadow_atlas_set_size(wanted["sun_px"], true)
	var soft := Vector2i(wanted["sun_soft"], wanted["soft"])
	if soft != _soft:
		_soft = soft
		RenderingServer.directional_soft_shadow_filter_set_quality(soft.x)
		RenderingServer.positional_soft_shadow_filter_set_quality(soft.y)
	var cells: int = wanted["mist_cells"]
	RenderingServer.environment_set_volumetric_fog_volume_size(cells, cells)
	RenderingServer.environment_set_ssr_half_size(not wanted["ssr_whole"])


func apply() -> void:
	look = chosen()
	_keeper.reset()
	prepare(_all_views())
	Puffs.refine(look["smoke_stops"])
	MotionBlur.samples = look["blur"]
	var air := get_node_or_null(environment_path) as WorldEnvironment
	if air != null:
		_light_air(air.environment)
	_light_sun(get_node_or_null(sun_path) as DirectionalLight3D)
	_polish(get_node_or_null(car_path) as Node3D, look["mirror"])
	# Several live mirrors would draw the street two dozen times in each frame.
	for car in cars:
		_polish(car, mini(look["mirror"], CarMirror.Pace.SLOW))
	applied.emit(look)


func _light_air(air: Environment) -> void:
	air.ssao_enabled = look["ssao"]
	air.ssil_enabled = look["ssil"]
	air.ssil_radius = 4.0
	air.ssil_intensity = 0.9
	air.ssr_enabled = look["ssr"]
	air.ssr_max_steps = 96
	air.ssr_fade_in = 0.05
	air.ssr_fade_out = 1.2
	air.ssr_depth_tolerance = MIRROR_DEPTH_M
	air.volumetric_fog_enabled = look["mist"]


func _light_sun(sun: DirectionalLight3D) -> void:
	if sun != null:
		sun.directional_shadow_max_distance = look["sun_m"]
		# Not `light_angular_distance`: it lets the sun through the towers, and leaves the
		# shadow of the car in dots.
		sun.shadow_blur = look["sun_blur"]
		sun.shadow_bias = SHADOW_GAP / pow(look["sun_blur"], GAP_SHRINK)


func _polish(car: Node3D, pace: int) -> void:
	if car == null:
		return
	var mirror := car.get_node_or_null("Mirror") as CarMirror
	if mirror == null:
		mirror = CarMirror.new()
		mirror.name = "Mirror"
		car.add_child(mirror)
	mirror.pace = pace as CarMirror.Pace
