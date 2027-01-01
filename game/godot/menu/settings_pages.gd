# The settings as strips of pictures, the same on the title screen and in the pause:
# which page has what, what each choice is called and what its card shows.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
const PhotoStrip := preload("res://shared/ui/photo_strip.gd")
const DialPhotos := preload("res://menu/dial_photos.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const Marks := preload("res://shared/ui/wanted_marks.gd")
const FrameCounter := preload("res://shared/frame_counter.gd")
const COMMANDS := "commands"
const TABS := {
	"image": "IMAGEM", "sound": "SOM", "panel": "PAINEL", "game": "JOGO", COMMANDS: "COMANDOS"
}
const KEYS := {
	"image":
	[GameSettings.GRAPHICS, GameSettings.WINDOW, GameSettings.REFLECTION, GameSettings.FRAMES],
	"sound": [GameSettings.VOLUME, GameSettings.MUSIC],
	"panel": [GameSettings.SPEEDOMETER, GameSettings.MAP, GameSettings.SIZE, GameSettings.WANTED],
	"game": [GameSettings.DAMAGE, GameSettings.POLICE],
}
const LEVELS := {
	"0": "MUDO", "20": "20 %", "40": "40 %", "60": "60 %", "80": "80 %", "100": "100 %"
}
const TITLES := {
	GameSettings.GRAPHICS: "GRÁFICOS",
	GameSettings.REFLECTION: "REFLEXO DA RUA",
	GameSettings.WINDOW: "TELA",
	GameSettings.FRAMES: "MOSTRAR FPS",
	GameSettings.SPEEDOMETER: "VELOCÍMETRO",
	GameSettings.MAP: "MAPA",
	GameSettings.SIZE: "TAMANHO",
	GameSettings.WANTED: "PROCURADO",
	GameSettings.VOLUME: "VOLUME",
	GameSettings.MUSIC: "MÚSICA",
	GameSettings.DAMAGE: "DANO",
	GameSettings.POLICE: "POLÍCIA",
}
const NAMES := {
	GameSettings.GRAPHICS: {"light": "LEVE", "normal": "NORMAL", "high": "ALTO", "top": "MÁXIMO"},
	GameSettings.REFLECTION: {"off": "DESLIGADO", "on": "LIGADO"},
	GameSettings.WINDOW: {"full": "CHEIA", "framed": "EM JANELA"},
	GameSettings.FRAMES: {"off": "DESLIGADO", "on": "LIGADO", "full": "DETALHADO"},
	GameSettings.SPEEDOMETER: {"cup": "COPO", "blade": "LÂMINA", "closing": "CERCO"},
	GameSettings.MAP: {"cup": "COPO", "blade": "LÂMINA", "closing": "CERCO"},
	GameSettings.SIZE: {"normal": "NORMAL", "large": "GRANDE"},
	GameSettings.WANTED: {"skulls": "CAVEIRAS", "stars": "ESTRELAS", "sirens": "GIROFLEX"},
	GameSettings.VOLUME: LEVELS,
	GameSettings.MUSIC: LEVELS,
	GameSettings.DAMAGE: {"full": "COMPLETO", "looks": "SÓ NA LATA", "off": "DESLIGADO"},
	GameSettings.POLICE: {"on": "NA RUA", "off": "DE FOLGA"},
}
const BARS := 10
const DIM := Color("4a5568")


## Fills the strip with a page. `scene` and `car` are pictures of what is behind.
static func fill(
	strip: PhotoStrip, page: String, dials: DialPhotos, scene: Texture2D, car: Texture2D
) -> void:
	dials.run(page == "panel")
	var settings := GameSettings.shared()
	for key: String in KEYS.get(page, []):
		var names: Dictionary = NAMES[key]
		var card := strip.add_choice(
			TITLES[key],
			func() -> String: return names[settings.call("value", key)],
			func(direction: int) -> void: settings.call("step", key, direction)
		)
		match key:
			GameSettings.GRAPHICS:
				card.picture = scene
			GameSettings.DAMAGE:
				card.picture = car
			GameSettings.SPEEDOMETER:
				card.picture = dials.gauge()
				card.glows = true
			GameSettings.MAP:
				card.picture = dials.map()
				card.glows = true
			GameSettings.REFLECTION:
				card.picture = _paint_mirror.bind(scene)
			GameSettings.WINDOW:
				card.picture = _paint_window.bind(scene)
			GameSettings.FRAMES:
				card.picture = _paint_frames.bind(scene)
			GameSettings.VOLUME:
				card.picture = _paint_volume
			GameSettings.MUSIC:
				card.picture = _paint_music
			GameSettings.SIZE:
				card.picture = _paint_size.bind(scene)
			GameSettings.WANTED:
				card.picture = _paint_wanted
			GameSettings.POLICE:
				card.picture = _paint_police


static func _value(key: String) -> String:
	return GameSettings.shared().call("value", key)


# A screen of 16:9 in the middle of `area`.
static func _screen_in(area: Rect2) -> Rect2:
	var tall := minf(area.size.y, area.size.x * 0.5625)
	var size := Vector2(tall / 0.5625, tall)
	return Rect2(area.get_center() - size * 0.5, size)


static func _paint_window(on: CanvasItem, area: Rect2, scene: Texture2D) -> void:
	var screen := _screen_in(area)
	on.draw_rect(screen.grow(4.0), Vao.BESIDE)
	on.draw_rect(screen, Color("20344f"))
	var full := _value(GameSettings.WINDOW) == "full"
	var game := screen if full else Rect2(screen.position + screen.size * 0.16, screen.size * 0.66)
	on.draw_rect(game, Vao.NIGHT)
	if scene != null:
		on.draw_texture_rect_region(scene, game, Rect2(0, 24, 720, 405))
	if not full:
		on.draw_rect(Rect2(game.position - Vector2(0, 9), Vector2(game.size.x, 9)), Vao.INK)


# The street above and, on the wet road below it, the same street upside down.
static func _paint_mirror(on: CanvasItem, area: Rect2, scene: Texture2D) -> void:
	var screen := _screen_in(area)
	on.draw_rect(screen.grow(4.0), Vao.BESIDE)
	on.draw_rect(screen, Vao.NIGHT)
	if scene == null:
		return
	var half := Vector2(screen.size.x, screen.size.y * 0.5)
	var part := Rect2(0, 24, 720, 202)
	on.draw_texture_rect_region(scene, Rect2(screen.position, half), part)
	var lit := 0.6 if _value(GameSettings.REFLECTION) == "on" else 0.14
	var turned := Rect2(part.position, part.size * Vector2(1, -1))
	var below := Rect2(screen.position + Vector2(0, half.y), half)
	on.draw_texture_rect_region(scene, below, turned, Color(lit, lit, lit * 1.1))


# The screen with the plate in its corner, big enough to be read on the card.
static func _paint_frames(on: CanvasItem, area: Rect2, scene: Texture2D) -> void:
	var screen := _screen_in(area)
	on.draw_rect(screen.grow(4.0), Vao.BESIDE)
	on.draw_rect(screen, Vao.NIGHT)
	var style := _value(GameSettings.FRAMES)
	if scene != null:
		var dim := Color.WHITE if style == "off" else Color(0.7, 0.7, 0.7)
		on.draw_texture_rect_region(scene, screen, Rect2(0, 24, 720, 405), dim)
	if style == "off":
		return
	var said := "60 FPS" if style == "on" else "60 FPS   PLACA 9.4 MS"
	var corner := Vector2(screen.end.x - 8.0, screen.position.y + 8.0)
	FrameCounter.paint(on, said, corner, screen.size.y / 190.0)


# How far a knob is turned: one bar more for each tenth, taller and taller.
static func _paint_volume(on: CanvasItem, area: Rect2) -> void:
	_paint_bars(on, area, GameSettings.VOLUME, func(i: int) -> float: return 0.2 + 0.08 * i)


static func _paint_music(on: CanvasItem, area: Rect2) -> void:
	var beat := [0.45, 0.8, 0.55, 1.0, 0.7, 0.9, 0.4, 0.75, 0.6, 0.85]
	_paint_bars(on, area, GameSettings.MUSIC, func(i: int) -> float: return beat[i])


static func _paint_bars(on: CanvasItem, area: Rect2, key: String, tall_of: Callable) -> void:
	var wide := minf(area.size.x, area.size.y * 1.9)
	var from := Vector2(area.get_center().x - wide * 0.5, area.end.y)
	var pitch := wide / BARS
	var lit := int(_value(key)) / 10
	for i in BARS:
		var tall := area.size.y * float(tall_of.call(i))
		var at := from + Vector2(pitch * i, -tall)
		Vao.plate(on, at, Vector2(pitch * 0.72 + tall * Vao.SLANT, tall), _bar_tone(i < lit))


static func _bar_tone(lit: bool) -> Color:
	return Vao.PRIMARY if lit else DIM


# The screen with the two instruments in its corners, as big as they will be.
static func _paint_size(on: CanvasItem, area: Rect2, scene: Texture2D) -> void:
	var screen := _screen_in(area)
	on.draw_rect(screen.grow(4.0), Vao.BESIDE)
	on.draw_rect(screen, Vao.NIGHT)
	if scene != null:
		var dim := Color(0.55, 0.55, 0.55)
		on.draw_texture_rect_region(scene, screen, Rect2(0, 24, 720, 405), dim)
	var share: float = DialPhotos.DrivingHud.SIZES[_value(GameSettings.SIZE)]
	var unit := screen.size.y / Vao.FRAME.y
	var edge := Vector2(96, 54) * unit
	for side: Array in [[1.0, 224.0], [-1.0, 168.0]]:
		var radius := float(side[1]) * unit * share * 1.25
		var at := Vector2(screen.end.x - edge.x - radius, screen.end.y - edge.y - radius)
		if float(side[0]) < 0.0:
			at.x = screen.position.x + edge.x + radius
		on.draw_circle(at, radius, Vao.NIGHT, true, -1.0, true)
		on.draw_circle(at, radius, Vao.SOFT, false, maxf(radius * 0.16, 2.0), true)
		on.draw_line(at, at + Vector2(0.5, -0.5) * radius, Vao.HOT, maxf(radius * 0.1, 1.5), true)


static func _paint_wanted(on: CanvasItem, area: Rect2) -> void:
	var pitch := minf(area.size.x / 3.0, area.size.y * 1.1)
	var half := minf(pitch * 0.38, area.size.y * 0.4)
	for i in 3:
		var at := area.get_center() + Vector2(pitch * (i - 1), half * 0.1)
		var light := [Vector2(0.9, 0.1), Vector2(0.15, 0.85), Vector2.ZERO][i] as Vector2
		Marks.paint(on, _value(GameSettings.WANTED), at, half, i < 2, 1.0, light)


static func _paint_police(on: CanvasItem, area: Rect2) -> void:
	var half := minf(area.size.y * 0.42, area.size.x * 0.2)
	var out := _value(GameSettings.POLICE) == "on"
	for i in 2:
		var at := area.get_center() + Vector2(half * (2.1 * i - 1.05), 0)
		var light := Vector2(0.95, 0.0) if i == 0 else Vector2(0.0, 0.95)
		Marks.paint(on, "sirens", at, half, out, 1.0, light if out else Vector2.ZERO)
