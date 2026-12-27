# The colours of the finished picture, as film gives them: a table drawn by dc-surfaces
# (film.rs) that the environment looks every point up in.
extends RefCounted

## Tables between the day and the night. One step from the next cannot be told apart.
const STEPS := 16

static var _made: Dictionary[int, ImageTexture3D] = {}


## The table for a light between the day (0) and the night (1).
static func table(night: float) -> Texture3D:
	var step := roundi(clampf(night, 0.0, 1.0) * STEPS)
	if not _made.has(step):
		var squares: Array[Image] = DcFilm.table(float(step) / STEPS)
		var side := squares.size()
		var made := ImageTexture3D.new()
		made.create(Image.FORMAT_RGB8, side, side, side, false, squares)
		_made[step] = made
	return _made[step]
