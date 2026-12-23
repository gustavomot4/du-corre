# Leaves for every tree and bush: one texture with three cells, drawn once at
# start, and the flat pieces that show them. leaves.gdshader reads the cells by
# UV and how much sky each piece gets by UV2.
extends RefCounted

enum Cell { SPRIG, FROND, BROAD }

const CELLS := 3
const SIZE := 256


static func atlas() -> Texture2D:
	var image := Image.create(SIZE * CELLS, SIZE, false, Image.FORMAT_RGBA8)
	# Leaf-coloured everywhere, or the edges would turn dark in the mipmaps.
	image.fill(Color(0.6, 0.6, 0.6, 0.0))
	_sprig(image)
	_frond(image, SIZE)
	_broad(image, SIZE * 2)
	image.generate_mipmaps()
	return ImageTexture.create_from_image(image)


## One flat piece around `at`, lit as part of the volume it belongs to: `out`
## points away from the middle of the crown.
static func card(
	tool: SurfaceTool,
	at: Vector3,
	turn: Basis,
	size: Vector2,
	shade: float,
	out: Vector3,
	cell := Cell.SPRIG
) -> void:
	for corner: Vector2 in [
		Vector2(0, 0), Vector2(1, 0), Vector2(1, 1), Vector2(0, 0), Vector2(1, 1), Vector2(0, 1)
	]:
		var place := Vector3((corner.x - 0.5) * size.x, (0.5 - corner.y) * size.y, 0)
		_corner(tool, at + turn * place, corner, shade, out, cell)


## A long leaf that leaves `from` along `way` and bends under its own weight.
static func frond(
	tool: SurfaceTool, from: Vector3, way: Vector3, size: Vector2, droop: float, shade: float
) -> void:
	const PIECES := 4
	var side := way.cross(Vector3.UP).normalized() * size.x * 0.5
	var spine: Array[Vector3] = []
	for i in PIECES + 1:
		var t := float(i) / PIECES
		spine.append(
			from + way * size.y * t * (1.0 - 0.18 * droop * t) + Vector3.DOWN * droop * t * t
		)
	for i in PIECES:
		var ends := PackedFloat32Array([float(i) / PIECES, float(i + 1) / PIECES])
		var out: Vector3 = (Vector3.UP + way * (0.2 + 0.6 * ends[1])).normalized()
		for pick: Vector2i in [
			Vector2i(0, 0),
			Vector2i(1, 0),
			Vector2i(1, 1),
			Vector2i(0, 0),
			Vector2i(1, 1),
			Vector2i(0, 1)
		]:
			var place: Vector3 = spine[i + pick.y] + side * (pick.x * 2.0 - 1.0)
			_corner(tool, place, Vector2(pick.x, 1.0 - ends[pick.y]), shade, out, Cell.FROND)


static func _corner(
	tool: SurfaceTool, at: Vector3, uv: Vector2, shade: float, out: Vector3, cell: int
) -> void:
	tool.set_normal(out)
	tool.set_uv(Vector2((uv.x + cell) / CELLS, uv.y))
	tool.set_uv2(Vector2(shade, 0))
	tool.add_vertex(at)


# A leafy branch end: many small leaves around three twigs.
static func _sprig(image: Image) -> void:
	var rng := RandomNumberGenerator.new()
	rng.seed = 5
	var foot := Vector2(SIZE * 0.5, SIZE - 6)
	for twig: Vector2 in [Vector2(128, 24), Vector2(46, 84), Vector2(212, 78)]:
		for k in 60:
			var p := foot.lerp(twig, k / 60.0)
			image.fill_rect(Rect2i(int(p.x) - 1, int(p.y) - 1, 2, 2), Color(0.35, 0.3, 0.25))
		for i in 15:
			var t := 0.28 + 0.74 * i / 14.0
			var base := foot.lerp(twig, minf(t, 1.0))
			var side := 1.0 if i % 2 else -1.0
			var turn := side * rng.randf_range(0.5, 1.25) * (0.15 if i == 14 else 1.0)
			var way := (twig - foot).normalized().rotated(turn) * rng.randf_range(34, 48)
			_leaf(image, base, way, rng.randf_range(0.72, 1.0))


static func _leaf(image: Image, start: Vector2, way: Vector2, tone: float) -> void:
	var box := Rect2(start, Vector2.ZERO).expand(start + way).grow(12)
	box = box.intersection(Rect2(1, 1, SIZE - 2, SIZE - 2))
	for y in range(int(box.position.y), int(box.end.y)):
		for x in range(int(box.position.x), int(box.end.x)):
			var v := Vector2(x, y) - start
			var t := way.dot(v) / way.length_squared()
			if t < 0.0 or t > 1.0:
				continue
			var across := way.cross(v) / way.length()
			if absf(across) > pow(sin(t * PI), 0.8) * 10.0 * (1.15 - 0.4 * t):
				continue
			# One half catches more light; the rib is a thin line.
			var shade := tone * (0.62 + 0.2 * t + (0.13 if across > 0.0 else 0.0))
			if absf(across) < 0.8:
				shade *= 0.8
			image.set_pixel(x, y, Color(shade, shade, shade))


# A palm leaf: narrow leaflets on both sides of a stem that goes up the cell.
static func _frond(image: Image, left: int) -> void:
	const LEAFLETS := 30
	var rng := RandomNumberGenerator.new()
	rng.seed = 11
	for i in LEAFLETS * 2:
		var t := (i / 2 + 0.5) / LEAFLETS
		var side := 1.0 if i % 2 else -1.0
		var length := 118.0 * pow(sin(PI * (0.1 + 0.86 * t)), 0.6) * rng.randf_range(0.88, 1.0)
		var start := Vector2(SIZE * 0.5, SIZE - 10 - t * (SIZE - 34))
		var way := Vector2(side, -0.62 - 0.7 * t).normalized()
		var tone := rng.randf_range(0.7, 1.0)
		for k in int(length):
			var p := start + way * k + Vector2(0, 0.0016 * k * k)
			var half := 2.6 * (1.0 - pow(k / length, 3.0)) + 0.4
			for across in range(-3, 4):
				if absf(across) <= half:
					var shade := tone * (0.95 if across < 0 else 0.76)
					_dot(image, left, p + Vector2(0, across), shade)
	for y in range(12, SIZE - 1):
		for across in range(-2, 2):
			_dot(image, left, Vector2(SIZE * 0.5 + across, y), 1.05)


# A heart as large as the cell, split between its ribs like a philodendron's.
static func _broad(image: Image, left: int) -> void:
	var foot := Vector2(SIZE * 0.5, SIZE * 0.72)
	for y in range(2, SIZE - 2):
		for x in range(2, SIZE - 2):
			var v := (Vector2(x, y) - foot) / SIZE
			var angle := absf(atan2(v.x, -v.y))
			var reach := lerpf(0.68, 0.27, pow(angle / PI, 0.62))
			if angle > 2.5:
				reach *= 1.0 - (angle - 2.5) * 1.1
			# Cuts between the ribs, deeper towards the rim.
			var cut := pow(absf(sin(angle * 4.6 + 0.35)), 0.35)
			var away := v.length() / reach
			if away > lerpf(0.66, 1.0, cut):
				continue
			var rib := smoothstep(0.93, 1.0, absf(cos(angle * 4.6 + 0.35)))
			var shade := (0.74 + 0.12 * away) * (1.0 if v.x > 0.0 else 0.86)
			_dot(image, left, Vector2(x, y), shade + 0.2 * rib * (1.0 - away))
	for y in range(int(foot.y), SIZE - 1):
		for across in range(-3, 3):
			_dot(image, left, Vector2(foot.x + across, y), 0.8)


static func _dot(image: Image, left: int, p: Vector2, shade: float) -> void:
	if p.x >= 1.0 and p.y >= 1.0 and p.x < SIZE - 1 and p.y < SIZE - 1:
		image.set_pixel(left + int(p.x), int(p.y), Color(shade, shade, shade))
