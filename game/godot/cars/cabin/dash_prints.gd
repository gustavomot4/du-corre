# Draws, once, what is printed on the dashboard: the two dials and the radio's
# display. The needles are meshes and turn over the picture (cabin.gd).
extends SubViewport

signal drawn(texture: Texture2D)

const Vao := preload("res://shared/ui/vao.gd")
## Pixels per metre of dashboard.
const DENSITY := 6000.0
## Sizes in metres.
const FACE := Vector2(0.322, 0.118)
const RADIO := Vector2(0.104, 0.026)
const DIAL_RADIUS := 0.0535
## Dial centres from the middle of the face; +Y up.
const SPEED_AT := Vector2(0.066, 0.0)
const RPM_AT := Vector2(-0.066, 0.0)
## Needle at zero and at full scale, degrees clockwise from straight up.
const SWEEP := Vector2(-128.0, 128.0)
const TOP_KMH := 220.0
const TOP_RPM := 8000.0
const RED_RPM := 6400.0
const STATION := "GAROA FM"

var _canvas := Node2D.new()


## Turn of a needle for a share of the scale, radians, positive to the left.
static func needle_turn(share: float) -> float:
	return -deg_to_rad(lerpf(SWEEP.x, SWEEP.y, clampf(share, 0.0, 1.02)))


## Part of the picture that belongs to the dials and to the radio.
static func face_region() -> Vector4:
	return Vector4(0, 0, 1, FACE.y / (FACE.y + RADIO.y))


static func radio_region() -> Vector4:
	var tall := FACE.y + RADIO.y
	return Vector4(0, FACE.y / tall, RADIO.x / FACE.x, RADIO.y / tall)


func _init() -> void:
	size = Vector2i(Vector2(FACE.x, FACE.y + RADIO.y) * DENSITY)
	transparent_bg = false
	disable_3d = true
	msaa_2d = Viewport.MSAA_4X
	render_target_update_mode = SubViewport.UPDATE_ONCE


func _ready() -> void:
	_canvas.draw.connect(_draw_all)
	add_child(_canvas)
	if DisplayServer.get_name() == "headless":
		return
	await RenderingServer.frame_post_draw
	var image := get_texture().get_image()
	if image != null:
		image.convert(Image.FORMAT_RGB8)
		image.generate_mipmaps()
		drawn.emit(ImageTexture.create_from_image(image))
	queue_free()


func _draw_all() -> void:
	_canvas.draw_rect(Rect2(Vector2.ZERO, size), Color("0a0b0d"))
	_dial(SPEED_AT, TOP_KMH, 20.0, 10.0, 1.0, INF)
	_dial(RPM_AT, TOP_RPM, 1000.0, 250.0, 0.001, RED_RPM)
	_text("KM/H", _pixel(SPEED_AT + Vector2(0, -0.021)), 34, Vao.MUTED)
	_text("RPM X1000", _pixel(RPM_AT + Vector2(0, -0.021)), 30, Vao.MUTED)
	_radio()


func _dial(at: Vector2, top: float, step: float, fine: float, unit: float, red: float) -> void:
	var middle := _pixel(at)
	var edge := DIAL_RADIUS * DENSITY
	_canvas.draw_arc(middle, edge - 3.0, 0.0, TAU, 128, Color(Vao.MUTED, 0.5), 3.0, true)
	if red < top:
		var from := _angle(red / top)
		var to := _angle(1.0)
		_canvas.draw_arc(middle, edge - 17.0, from, to, 48, Vao.HOT, 11.0, true)
	var value := 0.0
	while value <= top + 0.5:
		var dir := Vector2.from_angle(_angle(value / top))
		var main := is_zero_approx(fposmod(value + 0.01, step) - 0.01)
		var tone := Vao.HOT if value >= red else Vao.INK
		var depth := 38.0 if main else 20.0
		var from := middle + dir * (edge - 11.0)
		_canvas.draw_line(
			from, middle + dir * (edge - 11.0 - depth), tone, 7.0 if main else 3.0, true
		)
		# Every other number, or they would touch.
		if main and (step < 100.0) == (roundi(value / step) % 2 == 0) or main and step > 100.0:
			var spot := middle + dir * (edge - 90.0)
			_text(str(roundi(value * unit)), spot + Vector2(0, 22), 60, tone)
		value += fine


func _radio() -> void:
	var top := FACE.y * DENSITY
	var box := Rect2(0, top, RADIO.x * DENSITY, RADIO.y * DENSITY)
	_canvas.draw_rect(box, Color("0a1c3a"))
	var left := HORIZONTAL_ALIGNMENT_LEFT
	Vao.text(_canvas, STATION, Vector2(34, top + 104), 74, Vao.SOFT, left)
	Vao.text(
		_canvas,
		"98.7",
		Vector2(box.size.x - 30, top + 70),
		50,
		Vao.SOFT,
		HORIZONTAL_ALIGNMENT_RIGHT
	)
	for bar in 9:
		var tall := 10.0 + 26.0 * absf(sin(bar * 1.7 + 0.6))
		var x := box.size.x - 158.0 + bar * 15.0
		_canvas.draw_rect(Rect2(x, top + 136.0 - tall, 9.0, tall), Color(Vao.SOFT, 0.7))


func _text(value: String, at: Vector2, font_size: int, color: Color) -> void:
	Vao.text(_canvas, value, at, font_size, color, HORIZONTAL_ALIGNMENT_CENTER)


func _pixel(at: Vector2) -> Vector2:
	return Vector2(FACE.x * 0.5 + at.x, FACE.y * 0.5 - at.y) * DENSITY


## Angle on the canvas, where Y points down.
func _angle(share: float) -> float:
	return deg_to_rad(lerpf(SWEEP.x, SWEEP.y, share) - 90.0)
