# Chase camera: three distances plus the views mounted on the car, hood and
# driver's seat (action dc_camera), free look with the right stick or the mouse
# (right button held), look back (dc_look_back), and a dynamic follow that dives
# in under hard braking, pulls back under acceleration, leans into corners and
# shakes on rough ground. While the nitrous flows the car runs a little away from
# it: it eases back, the view opens a bit and it trembles. Presentation only: it reads
# the car and never feeds anything back into the simulation. The per-step signals
# (acceleration, jolt, roughness) come from DcCar in Rust; this script only blends
# them.
extends Camera3D

const MotionBlur := preload("res://shared/graphics/motion_blur.gd")
const G := 9.81
const DYNAMICS_RATE := 5.0
const DIVE_OMEGA := 6.2
const ACCEL_FOR_FULL_LAG := 0.54 * G
const SHAKE_FROM_KMH := 90.0
const SHAKE_FULL_KMH := 180.0
const SPEED_SHAKE_M := 0.012
const ROUGH_SHAKE_M := 0.03
const JOLT_SHAKE_M := 0.05
const JOLT_FOR_FULL_SHAKE := 40.0
const JOLT_DECAY := 6.0
const SHAKE_HZ := 9.0
## The pull of the nitrous follows the gas through two filters in a row, 1/s: it leaves
## and arrives without a jerk, a tap hardly moves it, and pressing again before it is
## back goes on from where it is. The same pace both ways.
const NITRO_EASE := 5.0
const NITRO_OMEGA := 3.4
const NITRO_SHAKE_M := 0.006
const HALF_CAR_M := 2.4
const OUT_SLACK_M := 0.35

@export var target_path: NodePath
## Distance and height of each chase view, in the order dc_camera cycles
## them; the hood and the driver's seat come after the last one.
@export var views: Array[Vector2] = [Vector2(4.4, 1.55), Vector2(5.4, 1.9), Vector2(7.2, 2.5)]
@export var start_view := 1
@export var look_height := 0.88
## How fast the camera swings behind the car's trajectory, 1/s.
@export var yaw_rate := 6.5
## How fast the camera follows road pitch on climbs and descents, 1/s.
@export var pitch_rate := 4.5
## Vertical smoothing over kerbs and bumps, 1/s.
@export var vertical_rate := 18.0
## Blend towards velocity direction vs nose heading when moving forward (0..1).
@export var velocity_blend := 0.72
@export var base_fov := 68.0
## Extra field of view at speed, degrees per km/h, capped at max_extra_fov.
@export var fov_per_kmh := 0.10
@export var max_extra_fov := 16.0

@export_group("Free look")
## Stick fully to one side turns the view this far, degrees.
@export var stick_yaw_deg := 120.0
## Orbit height limits: below 0 the camera drops towards the road, above 0
## it climbs to look down on the car, degrees.
@export var look_pitch_min_deg := -10.0
@export var look_pitch_max_deg := 40.0
@export var mouse_deg_per_px := 0.25
## After the mouse lets go, the view waits this long, then swings back, s.
@export var look_return_delay := 1.2
@export var look_return_rate := 3.0

@export_group("Dynamics")
## How much closer the camera gets at 1 g of braking, m.
@export var brake_dive_m := 1.2
## How much further it falls back at 0.4 g of acceleration, m.
@export var accel_lag_m := 0.9
## Field of view added at full acceleration and removed at 1 g of braking.
@export var accel_fov_deg := 3.0
@export var brake_fov_deg := 2.0
## Roll into the corner at 1 g of sideways acceleration, degrees.
@export var corner_lean_deg := 2.5
## Overall shake; 0 turns it off for players who feel motion sick.
@export var shake_scale := 1.0

@export_group("Nitro")
## How much of the pull of the nitrous there is; 0 leaves the camera as it was.
@export var nitro_pull := 1.0
## How much further the camera falls back while it flows, m.
@export var nitro_lag_m := 0.3
## Field of view it opens, degrees, in the chase views and in the ones on the car.
@export var nitro_fov_deg := 2.5
@export var nitro_mounted_fov_deg := 2.0
## How much lower the camera flies, m.
@export var nitro_drop_m := 0.06

@export_group("Several people")
## Who looks through it, as in `DcCar.sit`; empty for whoever plays alone.
@export var seat := ""
## On a screen of its own the camera copies the view of the bonnet instead of handing
## over to it, and leaves out the driver's seat, which hides the body for everybody.
@export var own_screen := false
## Another car counts as between the camera and its own up to this far to the side, and
## from this far short of its own, centre to centre, m.
@export var in_the_way_m := Vector2(1.9, 2.2)

## Cars that may stand between the camera and its own: the layer each one is alone on. This
## camera leaves out whoever is in the way, and the other screens go on seeing them.
var others: Dictionary[Node3D, int] = {}

var _car: Node3D
var _hood: Camera3D
var _cockpit: Camera3D
## Views that ride on the car, in the order dc_camera cycles them.
var _mounted: Array[Camera3D] = []
var _mounted_fov: Array[float] = []
var _hood_rest := Transform3D.IDENTITY
var _view := 0
var _yaw := 0.0
var _pitch := 0.0
var _cam_y := 0.0
var _dive := 0.0
var _dive_vel := 0.0
var _height_dip := 0.0
var _fov_kick := 0.0
var _fov_vel := 0.0
## Pull of the nitrous, 0..1, its speed, and where it is going.
var _pull := 0.0
var _pull_vel := 0.0
var _pull_to := 0.0
## How hard the gas flows, and how much the engine pushed before it did.
var _gas := 0.0
var _push_before := 0.0
var _lean := 0.0
var _jolt_shake := 0.0
var _look_yaw := 0.0
var _look_pitch := 0.0
var _mouse_look := false
var _mouse_idle := 0.0
var _looking_back := false
var _time := 0.0
var _noise := FastNoiseLite.new()
var _blur := MotionBlur.new()


func _ready() -> void:
	top_level = true
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	_car = get_node_or_null(target_path) as Node3D
	if _car == null:
		push_error("chase_camera: target_path does not point at a Node3D")
		set_process(false)
		return
	_hood = _car.get_node_or_null("HoodCamera") as Camera3D
	if _hood != null:
		_hood_rest = _hood.transform
		_mounted.append(_hood)
	var cabin := _car.get_node_or_null("Cabin")
	if cabin != null and not own_screen and bool(cabin.call("prepare")):
		_cockpit = cabin.get("eye")
		_mounted.append(_cockpit)
	_blur.watch(self)
	for mount in _mounted:
		_mounted_fov.append(mount.fov)
		_blur.watch(mount)
	_noise.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	_noise.frequency = 1.0
	_yaw = _heading(_car.global_transform)
	_pitch = _slope(_car.global_transform)
	_view = clampi(start_view, 0, views.size() - 1)
	_cam_y = _car.global_transform.origin.y + views[_view].y
	_place(_car.global_transform, 1.0, Vector3.ZERO)
	make_current()


## Number of views dc_camera cycles through: the chase distances, the hood
## and the driver's seat.
func view_count() -> int:
	return views.size() + _mounted.size()


func current_view() -> int:
	return _view


func set_view(index: int) -> void:
	_view = posmod(index, view_count())
	_blur.cut()
	var mount := _mount()
	if mount != null and not own_screen:
		mount.make_current()
	else:
		make_current()


func is_hood_view() -> bool:
	return _hood != null and _mount() == _hood


func is_cockpit_view() -> bool:
	return _cockpit != null and _mount() == _cockpit


# The camera on the car that the current view uses, or null when chasing.
func _mount() -> Camera3D:
	return _mounted[_view - views.size()] if _view >= views.size() else null


func _unhandled_input(event: InputEvent) -> void:
	if seat.begins_with("pad"):
		return
	var button := event as InputEventMouseButton
	if button != null and button.button_index == MOUSE_BUTTON_RIGHT:
		_mouse_look = button.pressed
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED if button.pressed else Input.MOUSE_MODE_VISIBLE
		_mouse_idle = 0.0
		return
	var motion := event as InputEventMouseMotion
	if motion != null and _mouse_look:
		_look_yaw -= deg_to_rad(motion.relative.x * mouse_deg_per_px)
		# Mouse up lowers the camera to look up, as in most games.
		_look_pitch = clampf(
			_look_pitch + deg_to_rad(motion.relative.y * mouse_deg_per_px),
			deg_to_rad(look_pitch_min_deg),
			deg_to_rad(look_pitch_max_deg)
		)
		_look_yaw = wrapf(_look_yaw, -PI, PI)


func _process(delta: float) -> void:
	_time += delta
	if _pressed(_of_seat("dc_camera")):
		set_view(_view + 1)
	_update_look(delta)

	var car_transform := _car.get_global_transform_interpolated()
	var kmh := float(_car.call("speed_kmh"))
	_blur.frame(delta, _car, car_transform.origin)
	_update_nitro(delta)
	var shake := _update_dynamics(delta, kmh)

	if not _looking_back:
		if _view >= views.size():
			var own := _view - views.size()
			_mounted[own].fov = _mounted_fov[own] + nitro_mounted_fov_deg * _pull
		if is_hood_view():
			_pose_hood(shake)
			if own_screen:
				global_transform = car_transform * _hood.transform
				fov = _hood.fov
			return
		if is_cockpit_view():
			_cockpit.call("pose", _car, Vector2(_look_yaw, _look_pitch), shake, delta)
			return
	var target_yaw := _target_yaw(car_transform, kmh)
	_yaw = lerp_angle(_yaw, target_yaw, 1.0 - exp(-yaw_rate * delta))
	_pitch = lerpf(_pitch, _slope(car_transform), 1.0 - exp(-pitch_rate * delta))
	_place(car_transform, 1.0 - exp(-vertical_rate * delta), shake)
	fov = base_fov + minf(absf(kmh) * fov_per_kmh, max_extra_fov) + _fov_kick
	fov += nitro_fov_deg * _pull
	_leave_out(car_transform.origin)


func _update_look(delta: float) -> void:
	var back := _held(_of_seat("dc_look_back"))
	if back != _looking_back:
		_looking_back = back
		_blur.cut()
		# Looking back from the car borrows the chase camera.
		var mount := _mount()
		if mount != null and not own_screen:
			if back:
				make_current()
			else:
				mount.make_current()
	var stick := Vector2(
		_axis(_of_seat("dc_look_left"), _of_seat("dc_look_right")),
		_axis(_of_seat("dc_look_up"), _of_seat("dc_look_down"))
	)
	if stick.length() > 0.05:
		var pitch_limit := look_pitch_max_deg if stick.y > 0.0 else -look_pitch_min_deg
		var target := Vector2(
			-stick.x * deg_to_rad(stick_yaw_deg), stick.y * deg_to_rad(pitch_limit)
		)
		var k := 1.0 - exp(-12.0 * delta)
		_look_yaw = lerpf(_look_yaw, target.x, k)
		_look_pitch = lerpf(_look_pitch, target.y, k)
		_mouse_idle = look_return_delay
	elif _mouse_look:
		_mouse_idle = 0.0
	else:
		_mouse_idle += delta
		var stick_released := _mouse_idle >= look_return_delay
		if stick_released:
			var k := 1.0 - exp(-look_return_rate * delta)
			_look_yaw = lerp_angle(_look_yaw, 0.0, k)
			_look_pitch = lerpf(_look_pitch, 0.0, k)


func _update_nitro(delta: float) -> void:
	_gas = float(_car.call("nitro_flow")) if _car.has_method("nitro_flow") else 0.0
	_pull_to = lerpf(_pull_to, _gas * nitro_pull, 1.0 - exp(-NITRO_EASE * delta))
	var step := _spring_step(_pull, _pull_vel, _pull_to, NITRO_OMEGA, delta)
	_pull = step.x
	_pull_vel = step.y


# Blends the car's acceleration into dive, lean and FOV with an ease-in G curve
# and a critically-damped second-order spring (zero initial snap, faster mid
# travel, no overshoot), and returns this frame's shake offset in camera axes.
func _update_dynamics(delta: float, kmh: float) -> Vector3:
	var accel: Vector3 = _car.call("acceleration")
	var forward := -accel.z
	var raw_brake := clampf(-forward / G, 0.0, 1.2)
	var raw_push := clampf(forward / ACCEL_FOR_FULL_LAG, 0.0, 1.0)
	var braking := raw_brake * (0.35 + 0.65 * minf(raw_brake, 1.0))
	var pushing := raw_push * (0.30 + 0.70 * raw_push)
	# The harder push of the nitrous has a pull of its own, so it does not count here too.
	if _gas > 0.02:
		pushing = minf(pushing, _push_before)
	else:
		_push_before = lerpf(_push_before, pushing, 1.0 - exp(-DYNAMICS_RATE * delta))

	var dive_step := _spring_step(
		_dive, _dive_vel, accel_lag_m * pushing - brake_dive_m * braking, DIVE_OMEGA, delta
	)
	_dive = dive_step.x
	_dive_vel = dive_step.y

	var fov_step := _spring_step(
		_fov_kick, _fov_vel, accel_fov_deg * pushing - brake_fov_deg * braking, DIVE_OMEGA, delta
	)
	_fov_kick = fov_step.x
	_fov_vel = fov_step.y

	var k := 1.0 - exp(-DYNAMICS_RATE * delta)
	_height_dip = lerpf(_height_dip, -0.15 * braking, k)
	_lean = lerpf(_lean, clampf(accel.x / G, -1.0, 1.0), k)

	var jolt := float(_car.call("jolt"))
	_jolt_shake = maxf(
		_jolt_shake * exp(-JOLT_DECAY * delta), clampf(jolt / JOLT_FOR_FULL_SHAKE, 0.0, 1.0)
	)
	if shake_scale <= 0.0:
		return Vector3.ZERO
	var speed_t := clampf(
		(absf(kmh) - SHAKE_FROM_KMH) / (SHAKE_FULL_KMH - SHAKE_FROM_KMH), 0.0, 1.0
	)
	var rolling := clampf(absf(kmh) / 60.0, 0.0, 1.0)
	var rough := float(_car.call("surface_roughness")) * rolling
	var trembling := NITRO_SHAKE_M * _pull
	var amplitude := SPEED_SHAKE_M * speed_t + ROUGH_SHAKE_M * rough + JOLT_SHAKE_M * _jolt_shake
	amplitude = (amplitude + trembling) * shake_scale
	var t := _time * SHAKE_HZ
	return Vector3(
		_noise.get_noise_2d(t, 0.0) * amplitude,
		_noise.get_noise_2d(0.0, t) * amplitude,
		_noise.get_noise_2d(t, 37.0) * amplitude * 0.6
	)


func _pose_hood(shake: Vector3) -> void:
	var basis := Basis.from_euler(Vector3(-_look_pitch, clampf(_look_yaw, -1.75, 1.75), 0.0))
	_hood.transform = Transform3D(
		_hood_rest.basis * basis, _hood_rest.origin + Vector3(shake.x, shake.y, 0.0) * 0.5
	)


func _target_yaw(car_transform: Transform3D, kmh: float) -> float:
	var nose_yaw := _heading(car_transform)
	var body := _car as RigidBody3D
	if body == null or kmh < 12.0:
		return nose_yaw
	var vel := body.linear_velocity
	var horiz := Vector2(vel.x, vel.z).length()
	if horiz < 3.0:
		return nose_yaw
	var vel_yaw := atan2(-vel.x, -vel.z)
	var blend := velocity_blend * clampf((kmh - 12.0) / 25.0, 0.0, 1.0)
	return lerp_angle(nose_yaw, vel_yaw, blend)


func _place(car_transform: Transform3D, y_weight: float, shake: Vector3) -> void:
	var view: Vector2 = views[_view] if _view < views.size() else views[views.size() - 1]
	var distance := view.x
	var yaw := _yaw + (PI if _looking_back else _look_yaw)
	var pitch_offset := 0.0 if _looking_back else _look_pitch
	var back := Vector3(sin(yaw), 0.0, cos(yaw))
	var slope_lift := -sin(_pitch) * distance * 0.65
	var desired_y := (
		car_transform.origin.y + view.y + slope_lift + _height_dip - nitro_drop_m * _pull
	)
	_cam_y = lerpf(_cam_y, desired_y, y_weight)
	# The dive and lag only make sense looking along the car.
	var dist := distance + (0.0 if _looking_back else _dive + nitro_lag_m * _pull)
	var orbit_lift := sin(pitch_offset) * dist
	global_position = Vector3(
		car_transform.origin.x + back.x * dist * cos(pitch_offset),
		_cam_y + orbit_lift,
		car_transform.origin.z + back.z * dist * cos(pitch_offset),
	)
	var look_target := (
		car_transform.origin + Vector3.UP * (look_height + sin(_pitch) * 0.8) - back * 2.2
	)
	look_at(look_target, Vector3.UP)
	# Positive lateral acceleration points right; roll the top towards it.
	rotate_object_local(Vector3.BACK, -deg_to_rad(corner_lean_deg) * _lean + shake.z * 0.5)
	global_position += global_basis.x * shake.x + global_basis.y * shake.y


# Stops drawing the cars that sit between the lens and this one.
func _leave_out(own: Vector3) -> void:
	var sight := Vector2(own.x - global_position.x, own.z - global_position.z)
	var reach := sight.length()
	for other in others:
		var gap := other.global_position - global_position
		var along := Vector2(gap.x, gap.z).dot(sight / maxf(reach, 0.01))
		var aside := absf(Vector2(gap.x, gap.z).cross(sight / maxf(reach, 0.01)))
		# Whoever is out comes back a little later than they left, so as not to flicker.
		var out := cull_mask & others[other] == 0
		var slack := OUT_SLACK_M if out else 0.0
		var hides := aside < in_the_way_m.x + slack and along < reach - in_the_way_m.y + slack
		if hides and along > -HALF_CAR_M - slack:
			cull_mask &= ~others[other]
		else:
			cull_mask |= others[other]


# Heading of the car's forward (-Z) around +Y, in radians.
func _heading(car_transform: Transform3D) -> float:
	var forward := -car_transform.basis.z
	return atan2(-forward.x, -forward.z)


func _slope(car_transform: Transform3D) -> float:
	var forward := -car_transform.basis.z
	return asin(clampf(forward.y, -0.5, 0.5))


func _spring_step(current: float, vel: float, target: float, omega: float, dt: float) -> Vector2:
	var decay := exp(-omega * dt)
	var err := current - target
	var temp := (vel + omega * err) * dt
	return Vector2(target + (err + temp) * decay, (vel - omega * temp) * decay)


# Each seat has its own copy of every action: `dc_camera@pad1`.
func _of_seat(action: String) -> String:
	return action if seat.is_empty() else "%s@%s" % [action, seat]


func _pressed(action: String) -> bool:
	return InputMap.has_action(action) and Input.is_action_just_pressed(action)


func _held(action: String) -> bool:
	return InputMap.has_action(action) and Input.is_action_pressed(action)


func _axis(negative: String, positive: String) -> float:
	if not (InputMap.has_action(negative) and InputMap.has_action(positive)):
		return 0.0
	return Input.get_axis(negative, positive)
