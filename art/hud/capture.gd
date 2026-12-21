# HUD study capture: stands in for avenue_smoke.gd in the temporary avenue-drive
# project. Drives a fast night run and a short day run without HUD and logs one
# telemetry row per rendered frame.
extends RefCounted
const NIGHT_FRAMES := 400
const DAY_FRAMES := 130
var _host: Node3D
var _car: RigidBody3D
var _rows := []
var _frame := 0
var _seg := "night"
var _warm := 0


func attach(host: Node3D, car: RigidBody3D) -> void:
	_host = host
	_car = car
	_car.set("player_controlled", false)
	host.get_node("Hud").visible = false
	host.get_tree().process_frame.connect(_on_frame)


func step(_delta: float) -> void:
	pass


func _go(kmh: float) -> void:
	var r := PackedVector3Array(
		[
			Vector3(1.75, 0, 12),
			Vector3(1.75, 0, -12),
			Vector3(1.35, 0, -28),
			Vector3(2.2, 0, -38),
			Vector3(4.85, 0, -49),
			Vector3(4.85, 0, -60),
			Vector3(3.4, 0, -78),
			Vector3(2.2, 0, -96),
			Vector3(1.75, 0, -120),
			Vector3(1.75, 0, -196)
		]
	)
	print("route ", _car.call("follow_route", r, false))
	var l := float(_car.call("route_length"))
	_car.call("limit_route_speed", 0.0, l, kmh)


func _on_frame() -> void:
	_frame += 1
	if _frame == 12:
		_go(150.0)
	if _frame == NIGHT_FRAMES:
		_seg = "day"
		_host.get("lab").call("set_day", true)
		_host.call("set_surface_state", "dry")
		_car.call("stop_autopilot")
		_host.call("respawn_car", Vector3(1.75, 0.12, 12.0))
	if _frame == NIGHT_FRAMES + 12:
		_go(150.0)
	var p := _car.global_position
	_rows.append(
		[
			_seg,
			snappedf(_car.call("speed_kmh"), 0.01),
			roundi(_car.call("rpm")),
			String(_car.call("gear_label")),
			snappedf(_car.call("throttle_pedal"), 0.01),
			snappedf(_car.call("brake_pedal"), 0.01),
			snappedf(p.x, 0.01),
			snappedf(p.z, 0.01),
			snappedf(_car.global_rotation.y, 0.001)
		]
	)
	if _frame >= NIGHT_FRAMES + DAY_FRAMES:
		var f := FileAccess.open(OS.get_environment("HUD_LOG"), FileAccess.WRITE)
		f.store_string(JSON.stringify(_rows))
		f.close()
		print("OK: Paulista avenue drive capture")
		_host.get_tree().quit(0)
