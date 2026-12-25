# Everything the police brings to the screen, in one place, so that the voice of
# art/brand/MARCA.md can be reviewed together.
extends RefCounted

const WATCHED := "OS HOME TÃO DE OLHO"
const RUN := "VAZA"
const SEARCH := "PERDERAM VOCÊ DE VISTA"
const HIDE := "SEGUE O VERDE"
const OUT := "FORA DO CERCO"
const HOLD_ON := "SEGURA AÍ"
## By level: how bad it is, and what being caught costs now (dc_career::law).
const LEVELS := [
	["OS HOME TE VIRAM", "DÁ MULTA"],
	["TÃO FECHANDO RUA", "MULTA E PONTO"],
	["VEM DE TODO LADO", "LEVAM A CARGA"],
	["A TÁTICA CHEGOU", "DÁ CADEIA"],
	["NÃO TEM MAIS CONVERSA", "CADEIA EM DOBRO"],
]
const CARS := "VIATURAS"
const CAR := "VIATURA"
const SECONDS := "%d S"
const TO_GO := "PRA SUMIR"
const SPOTTED := "OUTRA VIATURA TE VIU E CAIU NO RÁDIO"
const CLOSED := "FECHARAM A RUA NA FRENTE"
const PULLING_OVER := "ACELERA OU ENCOSTA"
const DOOR := "RENDIDO"
const GAP := "SUMIÇO"

const ESCAPED := "FUGIU"
const ESCAPED_ABOUT := "Os home ficaram no vácuo. A rua viu."
const RESPECT := "RESPEITO"
const CAUGHT := "RODOU"
const CAUGHT_ABOUT := "Encostou, levou papel. Na próxima, some mais cedo."
const CAUGHT_FREE_ABOUT := "No modo livre ninguém paga. O papel fica de lembrança."
const SEIZED_ABOUT := "Encostou, e a carga ficou com os home."
const JAILED := "EM CANA"
const JAILED_ABOUT := "Passou a noite na delegacia. De manhã, soltaram."
const JAILED_LONG_ABOUT := "Foram %d noites na delegacia. A quebrada perguntou de você."
const IMPOUNDED_ABOUT := "Soltaram você. O carro ficou no pátio. A garagem paga e busca."
const MISSED := "O RACHA CORREU SEM VOCÊ"
const OTHERS := "OUTRAS"
const SUM := "MULTA"
const LET_OFF := "O QUE DAVA PRA PAGAR"
const TOTAL := "SALDO"
## The record makes the ticket dearer.
const RECORD := "CARTEIRA CHEIA"
const TIMES := "×%s"
const BAIL := "FIANÇA"
const COURSE := "RECICLAGEM"
const LICENCE := "CARTEIRA"
const POINTS := "+%d   %d DE %d"
const SUSPENDED := "SUSPENSA, ZEROU"
const DAY := "DIA %d"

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
