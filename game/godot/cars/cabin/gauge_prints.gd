# Draws, once, the faces of the gauges the workshop sells, side by side. The needles
# are meshes and turn over the picture (gauges.gd).
extends SubViewport

signal drawn(texture: Texture2D)

const Vao := preload("res://shared/ui/vao.gd")
const DashPrints := preload("res://cars/cabin/dash_prints.gd")
const SIDE := 640.0
## Top of the scale, step of the numbers, small marks between two of them, where red
## starts, what one number is worth and the words.
const FACES := {
	"rpm": [10000.0, 1000.0, 4, 7000.0, 0.001, "RPM", "x1000"],
	"boost": [2.0, 0.5, 5, 1.6, 1.0, "BAR", "TURBINA"],
	"oil": [160.0, 40.0, 4, 130.0, 1.0, "°C", "ÓLEO"],
	"nitro": [100.0, 25.0, 5, INF, 1.0, "%", "NITRO"],
}

var _canvas := Node2D.new()


## Part of the picture with the face of a gauge.
static func region(dial: String) -> Vector4:
	var place := FACES.keys().find(dial)
	return Vector4(float(place) / FACES.size(), 0.0, 1.0 / FACES.size(), 1.0)


static func share(dial: String, value: float) -> float:
	return value / float(FACES[dial][0])


func _init() -> void:
	size = Vector2i(int(SIDE) * FACES.size(), int(SIDE))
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
	_canvas.draw_rect(Rect2(Vector2.ZERO, size), Color("08090b"))
	var place := 0
	for dial: String in FACES:
		_face(Vector2((place + 0.5) * SIDE, SIDE * 0.5), FACES[dial])
		place += 1


func _face(middle: Vector2, face: Array) -> void:
	var top: float = face[0]
	var step: float = face[1]
	var fine: int = face[2]
	var red: float = face[3]
	var edge := SIDE * 0.47
	if red < top:
		_canvas.draw_arc(
			middle, edge - 22.0, _angle(red / top), _angle(1.0), 48, Vao.HOT, 26.0, true
		)
	var marks := roundi(top / step) * fine
	for i in marks + 1:
		var value := top * i / marks
		var main := i % fine == 0
		var dir := Vector2.from_angle(_angle(value / top))
		var tone := Vao.HOT if value >= red else Vao.INK
		var depth := 66.0 if main else 34.0
		var from := middle + dir * (edge - 12.0)
		_canvas.draw_line(
			from, middle + dir * (edge - 12.0 - depth), tone, 13.0 if main else 6.0, true
		)
		if main:
			var number := value * float(face[4])
			var words := ("%.1f" % number).replace(".", ",") if step < 1.0 else str(roundi(number))
			_text(words, middle + dir * (edge - 122.0) + Vector2(0, 24), 68, tone)
	_text(face[5], middle + Vector2(0, 176), 62, Vao.INK)
	_text(face[6], middle + Vector2(0, 236), 44, Vao.MUTED)


func _text(value: String, at: Vector2, font_size: int, color: Color) -> void:
	Vao.text(_canvas, value, at, font_size, color, HORIZONTAL_ALIGNMENT_CENTER)


## Angle on the canvas, where Y points down.
func _angle(part: float) -> float:
	return deg_to_rad(lerpf(DashPrints.SWEEP.x, DashPrints.SWEEP.y, part) - 90.0)
