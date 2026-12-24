# Everything the big map says to the player, in one place, so that the voice of
# art/brand/MARCA.md can be reviewed together. The names of the kinds of point
# are in map_kinds.gd.
extends RefCounted

const TITLE := "MAPA"
const LEGEND := "O QUE TEM NA RUA"
const YOUR_POINTS := "SEUS PONTOS"
const STREET := "AQUI É"
const NOTHING := "FORA DA RUA"
const BY_CAR := "%s DE CARRO"
const HERE := "VOCÊ TÁ AQUI"
const NO_WAY := "CARRO NÃO CHEGA"
const WHAT_IS_IT := "QUE PONTO É ESSE?"

const DROPPED := "CAMINHO APAGADO"
const ARRIVED := "CHEGOU"
const ARRIVED_AT := "CHEGOU: %s"
const SAVED := "PONTO GUARDADO"
const REMOVED := "PONTO APAGADO"
const FULL := "JÁ TEM PONTO DEMAIS. APAGA UM"

const OFFER_ABOUT := "PAGA %s. ACEITA PELO BIPE"
const RACE_ABOUT := "APOSTA DE %s. ACEITA PELO BIPE"
const MEETING := "POSTO CARAMELO"
const MEETING_ABOUT := "DE NOITE É AQUI QUE SAI RACHA"
const POLICE := "BASE DOS HOME"

const SET_WAY := "TRAÇAR CAMINHO"
const ADD_POINT := "GUARDAR PONTO"
## Action, keyboard and mouse, controller.
const HINTS := [
	[SET_WAY, "CLIQUE", "A"],
	[ADD_POINT, "BOTÃO DIR.", "X"],
	["ANDAR", "W A S D", "ANALÓGICO"],
	["ZOOM", "RODA", "LT / RT"],
	["PRÓXIMO", "Q / E", "LB / RB"],
	["ONDE EU TÔ", "ESPAÇO", "Y"],
	["FECHAR", "M", "B"],
]
const DROP_WAY := "APAGAR CAMINHO"
const DROP_POINT := "APAGAR PONTO"


static func far(metres: float) -> String:
	if metres >= 1000.0:
		return "%s KM" % String.num(metres / 1000.0, 1).pad_decimals(1).replace(".", ",")
	return "%d M" % (roundi(metres / 10.0) * 10)
