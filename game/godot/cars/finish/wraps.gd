# Vinyl for the body. Each design is an SVG in cars/wraps, drawn over the whole
# car on one sheet of 4 by 4 metres that auto_surface.gdshader folds around it.
# Red takes the second colour and green the ink of the letters; the rest is the
# paint underneath.
extends RefCounted

const Kept := preload("res://shared/kept.gd")
const FOLDER := "res://cars/wraps/%s.svg"
const SIDE_PX := 2048
## The drawings are this wide.
const DRAWN := 1000.0
## Where the sheet starts along the car and how much of it it covers, m, unless the car
## says otherwise.
const SHEET := Vector2(-2.1, 4.0)
## Designs with a number on the door: middle, along and up the car, and radius, m, with
## that sheet.
## It must not come out mirrored on the other side.
const NUMBERS := {"racer": Vector3(-0.1, 0.62, 0.254)}

static var _sheets := Kept.new()


## Null for a design that is not here.
static func sheet(style: String) -> Texture2D:
	return _sheets.take(style, _draw.bind(style))


## `laid` is the sheet of this car, or null.
static func number_of(style: String, laid: Variant = null) -> Vector3:
	var at: Vector3 = NUMBERS.get(style, Vector3.ZERO)
	if laid == null or at == Vector3.ZERO:
		return at
	var own: Vector2 = laid
	var size := own.y / SHEET.y
	return Vector3((at.x - SHEET.x) * size + own.x, 1.5 - (1.5 - at.y) * size, at.z * size)


static func _draw(style: String) -> Texture2D:
	var text := FileAccess.get_file_as_string(FOLDER % style)
	var image := Image.new()
	if text.is_empty() or image.load_svg_from_string(text, SIDE_PX / DRAWN) != OK:
		push_warning("Wraps: could not read %s" % style)
		return null
	# Two channels are all it needs, a quarter of the memory with the mipmaps.
	image.convert(Image.FORMAT_RG8)
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)
