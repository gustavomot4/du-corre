# Everything the career says to the player, in one place, so that the voice of
# art/brand/MARCA.md can be reviewed together. Names of cargo, customers and
# rivals live in game/data/career.
extends RefCounted

const PAGER := "BIPE"
const BALANCE := "SALDO"
const RESPECT := "RESPEITO"
const DAY := "DIA %d"
const WEATHER := "TEMPO"
const WEATHERS := {"dry": "SECO", "damp": "ASFALTO ÚMIDO", "wet": "CHUVA"}

const TRACK_DAY := "DIA DE PISTA"
const TRACK_ABOUT := "Três voltas valendo. Entrou no tempo, sai pago."
const WAIT_NIGHT := "ESPERAR ANOITECER"
const WAIT_MORNING := "ESPERAR AMANHECER"
const WAIT_NIGHT_ABOUT := "De dia é trampo, de noite é racha."
const WAIT_MORNING_ABOUT := "Dorme um pouco. Boleto acorda cedo."
const CARRY_ON := "VOLTAR PRO CORRE"
const DROP := "LARGAR O CORRE"
const DROP_ABOUT := "Desistir não paga nada. E o relógio anda."
const CLOSE := "FECHAR"
const RACE := "RACHA: %s"
const AGAIN := "REVANCHE: %s"
const CHOOSE := "ESCOLHER"
const ACCEPT := "ACEITAR"
const NEXT_RIVAL := "%s só corre com quem tem respeito %d. Você tem %d."
const NO_RIVALS := "Ninguém mais quer correr com você. Isso é bom."
const NO_JOBS := "Ninguém chamou por aqui. Roda mais."
const SHORT := "Tá duro? Vai fazer corre. Faltam %s."
const MISSING := "FALTAM %s"
const BROKE := "SEM GRANA"

const PICK_UP := "BUSCAR"
const TAKE := "LEVAR"
const TIP := "GORJETA"
const UP_TO := "ATÉ %s"
const STAKE := "APOSTA"
const BET := "APOSTA %s"
const START := "LARGADA"
const FINISH := "CHEGADA"
const YOU := "VOCÊ"
const KINDS := {
	"plain": "",
	"hot": "TEM PRESSA",
	"fragile": "FRÁGIL: FREADA E BURACO ESTRAGAM",
	"heavy": "PESADO: %d KG NO PORTA-MALAS",
}

const HINT := "TAB ABRE O BIPE"
const HINT_PAD := "DIRECIONAL PRA BAIXO: BIPE"
const FIXED_SKY := "NA CARREIRA O TEMPO CORRE SOZINHO"
const MEETING := "É AQUI QUE SAI RACHA. TAB ABRE O BIPE"
const MEETING_PAD := "É AQUI QUE SAI RACHA. PRA BAIXO: BIPE"
const STOP_HERE := "PARE NA MARCA"
const CARGO := "CARGA"
const LATE := "ATRASADO"
const MEET := "ENCONTRAR %s"
const AGAINST := "RACHA CONTRA %s"
const GO := "BORA"
const EVEN := "PAU A PAU"
const STRAY := "VOLTA PRA ROTA: %d"

const DELIVERED := "ENTREGUE"
const DELIVERED_LATE := "ENTREGUE, ATRASADO"
const RUINED := "VIROU PREJUÍZO"
const RUINED_ABOUT := "O que chegou, ninguém quis."
const GAVE_UP := "O CLIENTE DESISTIU"
const GAVE_UP_ABOUT := "Demorou tanto que ele foi buscar."
const JOB := "CORRE"
const TOTAL := "SALDO"
const WON := "LEVOU"
const LOST := "PERDEU"
const LOST_ABOUT := "Passa a grana. Na próxima, corre."
const STRAYED := "SAIU DA ROTA"
const STRAYED_ABOUT := "Sumiu no meio do racha? Conta como derrota."
const LEFT_RACE := "FUGIU DO RACHA"

# Who races around the city (career/racer_card.gd, career/street_race.gd).
const RACER := "RACHADOR"
const LEVEL := "NÍVEL %d"
const THEIRS := "RIVAL"
const YOURS := "SEU"
const FLASH := "PISCA O FAROL E CHAMA"
const FLASH_PAD := "DIRECIONAL À ESQUERDA: CHAMA"
const NOT_HERE := "AQUI A RUA É CURTA. VAI ATRÁS"
const PULLS_OVER := "VAI ENCOSTAR"
const QUEUE_AHEAD := "ESPERA A FILA ANDAR"
const BESIDE := "PARA AO LADO, %s"
const SIDES := {true: "À DIREITA", false: "À ESQUERDA"}
const TIRED_OF_WAITING := "CANSOU DE ESPERAR"
const TIME := "TEMPO"
const FOR_FUN := "SÓ A MORAL"
const FOR_RESPECT := "SÓ O RESPEITO"
const LOST_FOR_FUN := "Não valia nada. Ainda bem."
const BUSTED_RACE := "ENQUADRO NO MEIO DO RACHA. PERDEU"

const LAP := "VOLTA %d DE %d"
const OUT_LAP := "VOLTA DE SAÍDA"
const TRACK_WARM := "O tempo conta a partir da linha."
const BEST := "MELHOR"
const LAP_TIME := "VOLTA"
const PRIZE := "PRÊMIO"
const MEDALS := {"gold": "OURO", "silver": "PRATA", "bronze": "BRONZE"}
const NO_MEDAL := "SEM MEDALHA"
const NO_MEDAL_ABOUT := "Faltou %s para o bronze."

const OWNED := "SUA"
const ON_CAR := "NO CARRO"
