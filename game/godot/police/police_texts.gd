# Everything the police brings to the screen, in one place, so that the voice of
# art/brand/MARCA.md can be reviewed together.
extends RefCounted

const WATCHED := "OS HOME TÃO DE OLHO"
const RUN := "VAZA"
const SEARCH := "PERDERAM VOCÊ DE VISTA"
const HIDE := "SEGUE O VERDE"
const OUT := "FORA DO CERCO"
const HOLD_ON := "SEGURA AÍ"
## By level: how bad it is, and what the street says about it.
const LEVELS := [
	["OS HOME TE VIRAM", "TÁ NA MIRA"],
	["CHAMARAM REFORÇO", "COLARAM"],
	["VEM DE TODO LADO", "CERCO"],
	["A CIDADE TODA ATRÁS", "TÁ LASCADO"],
	["NÃO TEM MAIS CONVERSA", "É CADEIA"],
]
const CARS := "VIATURAS"
const CAR := "VIATURA"
const SECONDS := "%d S"
const TO_GO := "PRA SUMIR"
const SPOTTED := "OUTRA VIATURA TE VIU E CAIU NO RÁDIO"
const PULLING_OVER := "ACELERA OU ENCOSTA"
const DOOR := "RENDIDO"
const GAP := "SUMIÇO"

const ESCAPED := "FUGIU"
const ESCAPED_ABOUT := "Os home ficaram no vácuo. A rua viu."
const RESPECT := "RESPEITO"
const CAUGHT := "RODOU"
const CAUGHT_ABOUT := "Encostou, levou papel. Na próxima, some mais cedo."
const CAUGHT_FREE_ABOUT := "No modo livre ninguém paga. O papel fica de lembrança."
const OTHERS := "OUTRAS"
const SUM := "MULTA"
const LET_OFF := "O QUE DAVA PRA PAGAR"
const TOTAL := "SALDO"

const BUSY := "PRIMEIRO, DESPISTA OS HOME"
const TOLD_ON := "ALGUÉM CHAMOU OS HOME"

## By dc_police::Offence::key().
const OFFENCES := {
	"speeding": "VELOCIDADE",
	"red_light": "SINAL VERMELHO",
	"wrong_way": "CONTRAMÃO",
	"reckless": "DIREÇÃO PERIGOSA",
	"crash": "BATIDA",
	"racing": "RACHA",
	"fleeing": "FUGA",
	"ramming": "BATER NA VIATURA",
}


## Times it happened, only when more than once.
static func offence(key: String, times: int) -> String:
	var title: String = OFFENCES.get(key, key)
	return title if times < 2 else "%s   ×%d" % [title, times]
