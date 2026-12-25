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
	["MAPA DA CIDADE", "M", "DIRECIONAL PRA CIMA"],
	["CÂMERA", "C", "Y"],
	["OLHAR EM VOLTA", "BOTÃO DIR. DO MOUSE", "ANALÓGICO DIR."],
	["OLHAR PARA TRÁS", "B", "CLIQUE DO ANALÓGICO DIR."],
	["DESVIRAR O CARRO", "R", "BACK"],
	["BUZINA", "H", "CLIQUE DO ANALÓGICO ESQ."],
	["FAROL ALTO E BAIXO", "L", "DIRECIONAL PRA ESQUERDA"],
	["TROCAR DE MÚSICA", "N", "DIRECIONAL PRA DIREITA"],
	["BIPE, NA CARREIRA", "TAB", "DIRECIONAL PRA BAIXO"],
	["TELA CHEIA", "F11", ""],
]


## `extra` has rows of the same three columns. The table starts at `y`.
static func paint(on: CanvasItem, extra: Array, y: float) -> void:
	var rows: Array = COMMANDS + extra
	var step := minf(46.0, 700.0 / rows.size())
	Vao.text(on, "TECLADO", Vector2(500, y), 24, Vao.MUTED)
	Vao.text(on, "CONTROLE", Vector2(810, y), 24, Vao.MUTED)
	for row: Array in rows:
		y += step
		Vao.text(on, row[0], Vector2(124, y), 28, Vao.INK)
		Vao.text(on, row[1], Vector2(500, y), 28, Vao.INK)
		Vao.text(on, row[2], Vector2(810, y), 28, Vao.INK)
