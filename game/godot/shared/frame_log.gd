# Remembers how long each frame took and what was going on in the slow ones, from the first
# scene on. F9 writes it all to a file on the desktop, for whoever is chasing a stutter that
# only one computer has. It holds nothing about the player: the machine, the settings and
# the numbers.
extends CanvasLayer

const GameSettings := preload("res://shared/settings/game_settings.gd")
const Vao := preload("res://shared/ui/vao.gd")
const FILE := "du-corre-medicao.txt"
const SAVED := "MEDIÇÃO GRAVADA NA ÁREA DE TRABALHO: "
const NOT_SAVED := "NÃO DEU PARA GRAVAR A MEDIÇÃO"
const SAID_S := 5.0
## A frame this long is felt, ms.
const SLOW_MS := 25.0
## Seconds and slow frames kept; the oldest ones go first.
const SECONDS := 900
const SLOW := 400
## What the graphics card had to build: a new one in the middle of the street is a stop.
const SHADERS := [
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_CANVAS,
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_MESH,
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SURFACE,
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_DRAW,
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SPECIALIZATION,
]

var _seconds := PackedStringArray()
var _slow := PackedStringArray()
var _all := PackedFloat32Array()
var _in_second := PackedFloat32Array()
var _graphics := 0.0
var _second_end := 0
var _shaders := 0
# When the frame began, when it began to draw and when it left for the screen, us.
var _began := 0
var _drawn := 0
var _left := 0
var _label := Control.new()
var _said := ""
var _said_until := 0


func _ready() -> void:
	layer = 100
	process_mode = Node.PROCESS_MODE_ALWAYS
	# Before everybody else: the time of the others is what comes after.
	process_priority = -1000
	_label.set_anchors_preset(Control.PRESET_FULL_RECT)
	_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_label.draw.connect(_paint)
	add_child(_label)
	RenderingServer.viewport_set_measure_render_time(get_tree().root.get_viewport_rid(), true)
	RenderingServer.frame_pre_draw.connect(_on_drawing)
	RenderingServer.frame_post_draw.connect(_on_drawn)
	_began = Time.get_ticks_usec()
	_drawn = _began
	_left = _began
	_second_end = _began + 1_000_000


func _exit_tree() -> void:
	RenderingServer.frame_pre_draw.disconnect(_on_drawing)
	RenderingServer.frame_post_draw.disconnect(_on_drawn)


func _process(_delta: float) -> void:
	var now := Time.get_ticks_usec()
	_note(now)
	_began = now
	_drawn = now
	_left = now
	if not _said.is_empty() and now > _said_until:
		_said = ""
		_label.queue_redraw()


func _input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed or key.echo or key.keycode != KEY_F9:
		return
	get_viewport().set_input_as_handled()
	var desktop := OS.get_system_dir(OS.SYSTEM_DIR_DESKTOP)
	_said = NOT_SAVED
	if not desktop.is_empty() and save(desktop.path_join(FILE)):
		_said = SAVED + FILE
	_said_until = Time.get_ticks_usec() + roundi(SAID_S * 1e6)
	_label.queue_redraw()


func save(path: String) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		push_warning("frame log: could not write %s" % path)
		return false
	file.store_string(report())
	return file.get_error() == OK


## All that is known so far, as text.
func report() -> String:
	var settings := GameSettings.shared()
	var root := get_tree().root
	var lines := PackedStringArray(["DU CORRE: MEDICAO", ""])
	lines.append("placa: %s" % RenderingServer.get_video_adapter_name())
	lines.append("processador: %s, %d nucleos" % [_processor(), OS.get_processor_count()])
	lines.append("sistema: %s %s" % [OS.get_name(), OS.get_version()])
	lines.append("tela: %s, janela %s" % [DisplayServer.screen_get_size(), root.size])
	lines.append("sincronia: %d" % DisplayServer.window_get_vsync_mode())
	for key: String in [
		GameSettings.GRAPHICS, GameSettings.REFLECTION, GameSettings.WINDOW, GameSettings.MODE
	]:
		lines.append("%s: %s" % [key, settings.call("value", key)])
	lines.append(
		"memoria da placa: %.0f MB" % (_info(RenderingServer.RENDERING_INFO_VIDEO_MEM_USED) / 1e6)
	)
	lines.append("")
	lines.append(_summary())
	lines.append("")
	lines.append("QUADROS LONGOS (ms: total | jogo | desenho | espera e fisica | placa)")
	lines.append_array(_slow)
	lines.append("")
	lines.append("CADA SEGUNDO (quadros | medio | pior | placa, ms)")
	lines.append_array(_seconds)
	return "\n".join(lines) + "\n"


func _on_drawing() -> void:
	_drawn = Time.get_ticks_usec()


func _on_drawn() -> void:
	_left = Time.get_ticks_usec()


# The frame that ends where this one begins.
func _note(now: int) -> void:
	var took := (now - _began) / 1000.0
	var view := get_tree().root.get_viewport_rid()
	var graphics := RenderingServer.viewport_get_measured_render_time_gpu(view)
	_in_second.append(took)
	_graphics += graphics
	if took > SLOW_MS:
		_note_slow(now, took, graphics)
	if now >= _second_end:
		_close_second(now)


func _note_slow(now: int, took: float, graphics: float) -> void:
	var shaders := _shaders_so_far()
	var parts := [now / 1e6, took]
	parts.append_array([(_drawn - _began) / 1000.0, (_left - _drawn) / 1000.0])
	parts.append_array([(now - _left) / 1000.0, graphics, shaders - _shaders, _place()])
	_shaders = shaders
	_slow.append("%8.2f s  %6.1f | %6.1f | %6.1f | %6.1f | %5.1f  desenhos novos %d  %s" % parts)
	if _slow.size() > SLOW:
		_slow.remove_at(0)


func _close_second(now: int) -> void:
	var total := 0.0
	var worst := 0.0
	for one in _in_second:
		total += one
		worst = maxf(worst, one)
	var count := _in_second.size()
	var parts := [now / 1e6, count, total / count, worst, _graphics / count, _place()]
	_seconds.append("%8.1f s  %4d | %5.1f | %6.1f | %5.1f  %s" % parts)
	if _seconds.size() > SECONDS:
		_seconds.remove_at(0)
	_all.append_array(_in_second)
	_in_second.clear()
	_graphics = 0.0
	_shaders = _shaders_so_far()
	_second_end = now + 1_000_000


# Where in the game: the scene, and in the city the street, the speed and whether the
# curtain is still up.
func _place() -> String:
	var scene := get_tree().current_scene
	if scene == null:
		return "entre cenas"
	var stage: Variant = scene.get("_stage")
	var city: Node = stage if stage is Node else scene
	var place := String(scene.name)
	if not city.has_method("is_covered"):
		return place
	if bool(city.call("is_covered")):
		return place + ", cortina"
	var car: Node3D = city.get("car")
	var world: Node = city.get("world")
	if car == null or world == null:
		return place
	var at := car.global_position
	var street: String = world.call("street_at", Vector2(at.x, at.z))
	return "%s, %s, %d km/h" % [place, street, roundi(car.call("speed_kmh"))]


func _summary() -> String:
	var all := _all.duplicate()
	all.append_array(_in_second)
	if all.is_empty():
		return "nada medido"
	all.sort()
	var at := func(share: float) -> float: return all[int((all.size() - 1) * share)]
	var said := "%d quadros: metade abaixo de %.1f ms, 95 %% abaixo de %.1f, 99 %% abaixo de "
	said += "%.1f, pior %.1f"
	return said % [all.size(), at.call(0.5), at.call(0.95), at.call(0.99), all[-1]]


func _shaders_so_far() -> int:
	var sum := 0
	for one: RenderingServer.RenderingInfo in SHADERS:
		sum += _info(one)
	return sum


func _info(what: RenderingServer.RenderingInfo) -> int:
	return RenderingServer.get_rendering_info(what)


func _processor() -> String:
	return OS.get_processor_name().strip_edges()


func _paint() -> void:
	if _said.is_empty():
		return
	var unit := _label.size.y / Vao.FRAME.y
	var tall := int(28 * unit)
	var wide := Vao.width(_said, tall) + 48.0 * unit
	var at := Vector2((_label.size.x - wide) * 0.5, 40.0 * unit)
	_label.draw_rect(Rect2(at, Vector2(wide, 56.0 * unit)), Color(Vao.NIGHT, 0.92))
	Vao.text(_label, _said, at + Vector2(24, 38) * unit, tall, Vao.INK)
