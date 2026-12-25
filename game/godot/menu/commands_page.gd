# The table of commands, painted on the title screen and in the pause.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
## Command, keyboard, controller. The bindings live in dc-bridge/src/input.rs.
const COMMANDS := [
	["ACELERAR", "W", "RT"],
	["FREAR E DAR RÉ", "S", "LT"],
	["VIRAR", "A / D", "ANALÓGICO ESQ."],
	["FREIO DE MÃO", "ESPAÇO", "A"],
	["NITRO", "F", "B"],
	["MARCHAS", "Q / E", "LB / RB"],
	["CÂMBIO MANUAL", "T", "X"],
	["DESVIRAR O CARRO", "R", "BACK"],
	["FAROL ALTO E BAIXO", "L", "DIREC. ESQUERDA"],
	["MAPA DA CIDADE", "M", "DIREC. CIMA"],
	["BIPE, NA CARREIRA", "TAB", "DIREC. BAIXO"],
	["TROCAR DE MÚSICA", "N", "DIREC. DIREITA"],
	["BUZINA", "H", "CLIQUE ANALÓG. ESQ."],
	["OLHAR PARA TRÁS", "B", "CLIQUE ANALÓG. DIR."],
	["CÂMERA", "C", "Y"],
	["OLHAR EM VOLTA", "MOUSE, BOTÃO DIR.", "ANALÓGICO DIR."],
	["TELA CHEIA", "F11", ""],
]
const COLUMNS: Array[float] = [96.0, 1000.0]
const KEYBOARD := 330.0
const CONTROLLER := 570.0
const TOP := 262.0
const LOW := 960.0


## `extra` has rows of the same three columns.
static func paint(on: CanvasItem, extra: Array) -> void:
	var rows: Array = COMMANDS + extra
	var per_column := ceili(rows.size() / 2.0)
	var step := minf(68.0, (LOW - TOP) / per_column)
	for i in rows.size():
		var column := i / per_column
		var at := Vector2(COLUMNS[column], TOP + step * (i % per_column))
		var row: Array = rows[i]
		if i % per_column == 0:
			Vao.text(on, "TECLADO", at + Vector2(KEYBOARD, -34), 22, Vao.MUTED)
			Vao.text(on, "CONTROLE", at + Vector2(CONTROLLER, -34), 22, Vao.MUTED)
		Vao.text(on, row[0], at + Vector2(0, 27), 29, Vao.INK)
		Vao.key_cap(on, row[1], at + Vector2(KEYBOARD, 0))
		if not (row[2] as String).is_empty():
			Vao.key_cap(on, row[2], at + Vector2(CONTROLLER, 0), true)
