# Both doors lead to the same courses. Changing tabs keeps the road in focus.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
const StripMenu := preload("res://shared/ui/strip_menu.gd")
const TrackPicture := preload("res://menu/track_picture.gd")
const UrbanTrack := preload("res://party/urban_track.gd")
const TABS := {"quick": "CORRIDA RÁPIDA", "split": "TELA DIVIDIDA"}
const MINT := Color("54fadb")
const COLORS := {
	"se": MINT,
	"paulista": Color("d7ff48"),
	"brasilandia": Color("ff9360"),
	"itaquera": Color("4ed4ff"),
	"liberdade": Color("ff739c"),
	"luz": Color("b699ff"),
}
const LANDMARKS := {
	"se": "Praça da Sé, Pátio do Colégio e Viaduto do Chá",
	"paulista": "Museu do Vão, Rua Augusta e Praça 14 Bis",
	"brasilandia": "Rua do Outono, Antônio de Almeida Viana e Parapuã",
	"itaquera": "Volta ao redor do estádio de Itaquera",
	"liberdade": "Viaduto Cidade de Osaka, Rua da Glória e Galvão Bueno",
	"luz": "Estação da Luz, Avenida São João e Santa Ifigênia",
}

var _courses: Array[Dictionary] = []
var _selected := 0


static func chevrons(on: CanvasItem, area: Rect2) -> void:
	var unit := minf(area.size.x / 3.6, area.size.y / 1.8)
	Vao.glow(on, area, Color(MINT, 0.2))
	for i in [-1, 0, 1]:
		var middle := area.get_center() + Vector2(i * unit, 0)
		var arrow := PackedVector2Array()
		for point: Vector2 in [
			Vector2(-0.5, -0.6),
			Vector2(-0.06, -0.6),
			Vector2(0.5, 0),
			Vector2(-0.06, 0.6),
			Vector2(-0.5, 0.6),
			Vector2(0.06, 0)
		]:
			arrow.append(middle + point * unit)
		Vao.fill(on, arrow, MINT)


func fill(menu: StripMenu, start: Callable, restored: String) -> void:
	if _courses.is_empty():
		for course: Dictionary in UrbanTrack.catalog():
			var line := PackedVector2Array()
			for point: Vector3 in course["points"]:
				line.append(Vector2(point.x, point.z))
			if line.size() < 3:
				continue
			if line[0] != line[-1]:
				line.append(line[0])
			var row := course.duplicate()
			row["line"] = line
			_courses.append(row)
		_courses.append(TrackPicture.test_track())
	for i in _courses.size():
		var row := _courses[i]
		var key: String = row["id"]
		var card := menu.strip.add_action(str(row["title"]).to_upper(), start.bind(key))
		card.picture = TrackPicture.route.bind(row["line"], COLORS.get(key, Vao.PRIMARY))
		card.focus_entered.connect(_select.bind(i, menu))
		if key == restored:
			_selected = i
	menu.strip.focus_row(_selected)


func _select(index: int, menu: StripMenu) -> void:
	_selected = index
	menu.queue_redraw()


func paint(on: Control, page: String) -> void:
	var row := _courses[_selected]
	var key: String = row["id"]
	var tone: Color = COLORS.get(key, Vao.PRIMARY)
	var distance := ("%.2f KM" % (float(row["length"]) / 1000.0)).replace(".", ",")
	var detail := "%s   /   %d VOLTAS" % [distance, row["laps"]]
	Vao.corner(on, detail, "ATÉ 4 PESSOAS" if page == "split" else "1 JOGADOR")
	var area := Rect2(-180, -85, 1450, 750)
	Vao.glow(on, area, Color(Vao.SHADE, 0.9))
	Vao.text(on, str(row["zone"]).to_upper(), Vector2(96, 252), 44, tone)
	Vao.text(on, str(row["title"]).to_upper(), Vector2(96, 343), 84, Vao.INK)
	var note := "Treine na pista fechada."
	if _courses.size() == 1:
		note = "O mapa da cidade não está disponível. A pista de teste está livre."
	Vao.paragraph(on, LANDMARKS.get(key, note), Vector2(98, 377), 770, 32, Vao.INK)
