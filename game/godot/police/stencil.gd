# The word on the doors of the police, cut as a stencil: white on black. The
# letters are Codex's, from the V07 (art/lab/night_traffic.gd), on a grid of
# 20 x 28; the cuts in P, A and R hold the middle of the letter to the mask.
extends RefCounted

const WORD := "PATRULHA"
const STEM := [0, 0, 6, 0, 6, 28, 0, 28]
const BOWL := [8, 0, 16, 0, 20, 4, 20, 14, 16, 18, 8, 18, 8, 13, 13, 13, 14, 12, 14, 6, 13, 5, 8, 5]
const ROOF := [
	0, 28, 4, 0, 9, 0, 7, 17, 13, 17, 11, 0, 16, 0, 20, 28, 14, 28, 13.5, 22, 6.5, 22, 6, 28
]
const LEG := [
	8,
	0,
	16,
	0,
	20,
	4,
	20,
	13,
	16,
	17,
	21,
	28,
	14,
	28,
	9,
	17,
	8,
	17,
	8,
	12,
	13,
	12,
	14,
	11,
	14,
	6,
	13,
	5,
	8,
	5
]
const GLYPHS := {
	"P": [STEM, BOWL],
	"A": [ROOF],
	"T": [[0, 0, 20, 0, 20, 6, 13, 6, 13, 28, 7, 28, 7, 6, 0, 6]],
	"R": [STEM, LEG],
	"U": [[0, 0, 6, 0, 6, 21, 7, 22, 13, 22, 14, 21, 14, 0, 20, 0, 20, 24, 16, 28, 4, 28, 0, 24]],
	"L": [[0, 0, 6, 0, 6, 22, 19, 22, 19, 28, 0, 28]],
	"H": [[0, 0, 6, 0, 6, 11, 14, 11, 14, 0, 20, 0, 20, 28, 14, 28, 14, 17, 6, 17, 6, 28, 0, 28]],
}
## The livery on the doors of the minivan: `livery_fit` in livery.gdshaderinc.
const MINIVAN_FIT := Vector3(1.2, -0.072, -0.043)
## Samples per unit of the grid, and the margin around the word, samples.
const FINE := 4
const MARGIN := 16
const PITCH := 96
const LETTER := Vector2i(84, 112)

static var _made: ImageTexture


static func texture() -> ImageTexture:
	if _made == null:
		_made = _cut()
	return _made


static func _cut() -> ImageTexture:
	var size := Vector2i(PITCH * WORD.length() + MARGIN, LETTER.y + 2 * MARGIN)
	var mask := Image.create(size.x, size.y, false, Image.FORMAT_L8)
	for index in WORD.length():
		var column := MARGIN + PITCH * index
		for outline: Array in GLYPHS[WORD[index]]:
			var shape := PackedVector2Array()
			for i in range(0, outline.size(), 2):
				shape.append(Vector2(outline[i], outline[i + 1]) * FINE)
			_fill(mask, column, shape)
	mask.generate_mipmaps()
	return ImageTexture.create_from_image(mask)


# Row by row between the edges it crosses, which is far quicker than asking of
# every pixel whether it is inside.
static func _fill(mask: Image, column: int, shape: PackedVector2Array) -> void:
	for y in LETTER.y:
		var level := y + 0.5
		var crossings: Array[float] = []
		for i in shape.size():
			var a := shape[i]
			var b := shape[(i + 1) % shape.size()]
			if (a.y <= level) != (b.y <= level):
				crossings.append(a.x + (b.x - a.x) * (level - a.y) / (b.y - a.y))
		crossings.sort()
		for pair in range(0, crossings.size() - 1, 2):
			var from := int(round(crossings[pair]))
			var wide := int(round(crossings[pair + 1])) - from
			mask.fill_rect(Rect2i(column + from, MARGIN + y, wide, 1), Color.WHITE)
