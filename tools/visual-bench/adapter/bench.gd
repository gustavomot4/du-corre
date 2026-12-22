extends Node
# Frame-time adapter for the visual lab. It lives only in the temporary bench
# project, so the lab scene and its camera stay exactly as Codex wrote them.

const HEADER := "index,time_ms,frame_ms,gpu_ms,render_cpu_ms,draw_calls"

var view := "chase"
var out_dir := ""
var tag := "bench"
var cache_dir := ""
var warmup_s := 10.0
var duration_s := 60.0
var rain := true
var tour_enabled := false
var scale_3d := 1.0
# Set for the scenes with a car in them, and the script that drives it.
var drive_scene := ""
var driver_script := ""
var driver: Node

var lab: Node
var viewport_rid: RID
var recording := false
var measuring := false
var finished := false
var focus_lost_count := 0
var focused := true
var tour_starts := 0

var phase_start_usec := 0
var last_usec := 0
var phases := {}

# Two windows share one preallocated buffer set each, so _process never
# allocates or touches the disk while the measurement runs.
var warm := {}
var meas := {}


func _ready() -> void:
	var adapter_ready_ms := Time.get_ticks_msec()
	process_priority = -1000
	_parse_args()
	if out_dir.is_empty():
		push_error("bench: missing out= argument")
		get_tree().quit(3)
		return
	phases["engine_to_adapter_ready"] = float(adapter_ready_ms)

	var build_start := Time.get_ticks_usec()
	if drive_scene.is_empty():
		var scene: PackedScene = load("res://lab.tscn")
		lab = scene.instantiate()
		if not cache_dir.is_empty():
			# Set before add_child so the lab's _ready already reads the explicit cache.
			lab.cache = cache_dir
		add_child(lab)
	else:
		_mount_drive()
	phases["scene_build"] = (Time.get_ticks_usec() - build_start) / 1000.0

	get_viewport().scaling_3d_scale = scale_3d
	viewport_rid = get_viewport().get_viewport_rid()
	RenderingServer.viewport_set_measure_render_time(viewport_rid, true)
	get_window().focus_exited.connect(_on_focus_exited)

	var first_start := Time.get_ticks_usec()
	await RenderingServer.frame_post_draw
	phases["first_frame"] = (Time.get_ticks_usec() - first_start) / 1000.0

	if not rain and driver == null:
		_send_key(KEY_R)
	if tour_enabled:
		_start_tour()

	var capacity := int(ceil((warmup_s + duration_s) * 2000.0)) + 1024
	warm = _new_buffer(int(ceil(warmup_s * 2000.0)) + 1024)
	meas = _new_buffer(capacity)
	get_window().focus_entered.connect(_on_focus_entered)
	# A window launched by a background process may start behind the active
	# app; ask for the foreground and give the OS a moment before recording.
	if not get_window().has_focus():
		DisplayServer.window_move_to_foreground()
		var wait_until := Time.get_ticks_msec() + 2000
		while not get_window().has_focus() and Time.get_ticks_msec() < wait_until:
			await get_tree().process_frame
	# A window that never got focus is as unreliable as one that lost it.
	focused = get_window().has_focus()
	if not focused:
		focus_lost_count += 1
		print("bench: window not focused when recording started")
	phase_start_usec = Time.get_ticks_usec()
	last_usec = phase_start_usec
	recording = true


func _parse_args() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() > 0:
		view = args[0]
	for i in range(1, args.size()):
		var arg: String = args[i]
		var eq := arg.find("=")
		if eq < 0:
			continue
		var key := arg.substr(0, eq)
		var value := arg.substr(eq + 1)
		match key:
			"out": out_dir = value
			"tag": tag = value
			"cache": cache_dir = value
			"warmup": warmup_s = value.to_float()
			"duration": duration_s = value.to_float()
			"rain": rain = value == "1"
			"tour": tour_enabled = value == "1"
			"scale": scale_3d = value.to_float()
			"drive": drive_scene = value
			"driver": driver_script = value


func _mount_drive() -> void:
	var host: Node3D = (load(drive_scene) as PackedScene).instantiate()
	driver = (load(driver_script) as GDScript).new()
	driver.host = host
	driver.before_scene()
	add_child(host)
	add_child(driver)


func _new_buffer(size: int) -> Dictionary:
	var b := {
		"count": 0,
		"time": PackedFloat64Array(),
		"frame": PackedFloat64Array(),
		"gpu": PackedFloat64Array(),
		"cpu": PackedFloat64Array(),
		"draws": PackedInt64Array(),
	}
	for k in ["time", "frame", "gpu", "cpu", "draws"]:
		b[k].resize(size)
	return b


func _push(b: Dictionary, time_ms: float, frame_ms: float, gpu: float, cpu: float, draws: int) -> void:
	var i: int = b["count"]
	if i >= b["time"].size():
		# Rare growth path: only reached above ~2000 fps, cheaper than losing samples.
		for k in ["time", "frame", "gpu", "cpu", "draws"]:
			b[k].resize(b[k].size() * 2)
	b["time"][i] = time_ms
	b["frame"][i] = frame_ms
	b["gpu"][i] = gpu
	b["cpu"][i] = cpu
	b["draws"][i] = draws
	b["count"] = i + 1


func _process(_delta: float) -> void:
	if not recording or finished:
		return
	var now := Time.get_ticks_usec()
	var frame_ms := (now - last_usec) / 1000.0
	last_usec = now
	var elapsed_ms := (now - phase_start_usec) / 1000.0
	var gpu := RenderingServer.viewport_get_measured_render_time_gpu(viewport_rid)
	var cpu := RenderingServer.viewport_get_measured_render_time_cpu(viewport_rid)
	var draws := int(Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME))
	if not measuring:
		_push(warm, elapsed_ms, frame_ms, gpu, cpu, draws)
		if elapsed_ms >= warmup_s * 1000.0:
			phases["warmup"] = elapsed_ms
			measuring = true
			phase_start_usec = now
		return
	_push(meas, elapsed_ms, frame_ms, gpu, cpu, draws)
	if elapsed_ms >= duration_s * 1000.0:
		phases["measure"] = elapsed_ms
		finished = true
		recording = false
		_finish()


func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT:
		_on_focus_exited()
	elif what == NOTIFICATION_APPLICATION_FOCUS_IN:
		_on_focus_entered()


# Both the application and the window report the same loss; count transitions
# so one click elsewhere is one loss.
func _on_focus_exited() -> void:
	if recording and focused:
		focus_lost_count += 1
		# Rare event; one log line helps tell a user click from a launch problem.
		print("bench: focus lost at %d ms" % Time.get_ticks_msec())
	focused = false


func _on_focus_entered() -> void:
	focused = true


func _exit_tree() -> void:
	# Esc in the lab or closing the window ends the process with code 0; leave a
	# marker so the round is refused with a clear reason instead of looking fine.
	if finished or out_dir.is_empty():
		return
	var file := FileAccess.open(out_dir.path_join(tag) + "-adapter.json", FileAccess.WRITE)
	if file:
		file.store_string(JSON.stringify({
			"interrupted": true,
			"phases_ms": phases,
			"rows": {"warmup": warm.get("count", 0), "measure": meas.get("count", 0)},
		}, "  "))
		file.close()


func _send_key(code: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.pressed = true
	lab._unhandled_key_input(event)


func _start_tour() -> void:
	if finished:
		return
	_send_key(KEY_SPACE)
	tour_starts += 1
	var tween: Tween = lab.tour
	if tween:
		tween.finished.connect(_start_tour, CONNECT_DEFERRED | CONNECT_ONE_SHOT)


func _write_csv(path: String, b: Dictionary) -> bool:
	var lines := PackedStringArray()
	lines.append(HEADER)
	for i in b["count"]:
		lines.append("%d,%.4f,%.4f,%.4f,%.4f,%d" % [i, b["time"][i], b["frame"][i], b["gpu"][i], b["cpu"][i], b["draws"][i]])
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		push_error("bench: cannot write " + path)
		return false
	file.store_string("\n".join(lines) + "\n")
	file.close()
	return true


func _vsync_name(mode: int) -> String:
	match mode:
		DisplayServer.VSYNC_DISABLED: return "disabled"
		DisplayServer.VSYNC_ENABLED: return "enabled"
		DisplayServer.VSYNC_ADAPTIVE: return "adaptive"
		DisplayServer.VSYNC_MAILBOX: return "mailbox"
	return "indisponível"


func _window_mode_name(mode: int) -> String:
	match mode:
		Window.MODE_WINDOWED: return "windowed"
		Window.MODE_MINIMIZED: return "minimized"
		Window.MODE_MAXIMIZED: return "maximized"
		Window.MODE_FULLSCREEN: return "fullscreen"
		Window.MODE_EXCLUSIVE_FULLSCREEN: return "exclusive_fullscreen"
	return "indisponível"


func _or_unavailable(value: String) -> String:
	return value if not value.is_empty() else "indisponível"


func _finish() -> void:
	var base := out_dir.path_join(tag)
	var ok := _write_csv(base + "-warmup.csv", warm)
	ok = _write_csv(base + "-frames.csv", meas) and ok

	var window_size := DisplayServer.window_get_size()
	var target_size := get_viewport().get_texture().get_size()
	var wet = lab.road.get_shader_parameter("wetness") if driver == null else driver.wetness()
	var observed := {
		"display_driver": _or_unavailable(DisplayServer.get_name()),
		"rendering_driver": _or_unavailable(RenderingServer.get_current_rendering_driver_name()),
		"rendering_method": _or_unavailable(RenderingServer.get_current_rendering_method()),
		"adapter_name": _or_unavailable(RenderingServer.get_video_adapter_name()),
		"adapter_vendor": _or_unavailable(RenderingServer.get_video_adapter_vendor()),
		"api_version": _or_unavailable(RenderingServer.get_video_adapter_api_version()),
		"godot_version": Engine.get_version_info().get("string", "indisponível"),
		"window_size": [window_size.x, window_size.y],
		"viewport_size": [int(target_size.x), int(target_size.y)],
		"window_mode": _window_mode_name(get_window().mode),
		"vsync_mode": _vsync_name(DisplayServer.window_get_vsync_mode()),
		"scale_3d": get_viewport().scaling_3d_scale,
		"focus_lost_count": focus_lost_count,
		"rain_emitting": lab.weather.emitting if driver == null else driver.raining(),
		"wetness": float(wet) if wet != null else null,
		"tour_starts": tour_starts if driver == null else driver.laps,
	}
	var memory := {
		"video_mem_used": int(Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED)),
		"texture_mem_used": int(Performance.get_monitor(Performance.RENDER_TEXTURE_MEM_USED)),
		"buffer_mem_used": int(Performance.get_monitor(Performance.RENDER_BUFFER_MEM_USED)),
		"static_mem": int(Performance.get_monitor(Performance.MEMORY_STATIC)),
	}
	var report := {
		"observed": observed,
		"phases_ms": phases,
		"memory_bytes": memory,
		"user_data_dir": OS.get_user_data_dir(),
		"rows": {"warmup": warm["count"], "measure": meas["count"]},
	}
	var file := FileAccess.open(base + "-adapter.json", FileAccess.WRITE)
	if file == null:
		push_error("bench: cannot write adapter json")
		ok = false
	else:
		file.store_string(JSON.stringify(report, "  "))
		file.close()
	get_tree().quit(0 if ok else 4)
