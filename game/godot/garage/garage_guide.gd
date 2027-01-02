# What the garage calls things, what it says about them and where the camera stands to
# show each one. Parts and colours have their own words in game/data/parts and dc-tuning.
extends RefCounted

const CARS := "cars"
const REPAIR := "repair"
## Before the name of what takes a colour, and of the regulations, in the name of a page.
const TINT := "tint:"
const KNOB_PAGE := "knobs:"
## The cards of the first page, in order, and the pages behind each one.
const GROUPS := {
	CARS: ["CARROS", [CARS]],
	"engine":
	[
		"MOTOR",
		[
			"engine",
			"turbo",
			"nitro",
			"ecu",
			"intake",
			"exhaust",
			"gearbox",
			"differential",
			"diet",
			"knobs:engine"
		]
	],
	"wheels": ["RODAS", ["wheels", "fitment", "tires", "brakes", "suspension", "knobs:wheels"]],
	"body":
	[
		"LATARIA",
		[
			"front",
			"rear",
			"skirts",
			"flares",
			"hood",
			"wing",
			"roof",
			"louver",
			"trunk",
			"film",
			"knobs:body"
		]
	],
	"paint":
	["PINTURA", ["tint:body", "finish", "wrap", "tint:second", "tint:wheels", "tint:calipers"]],
	"lights": ["LUZES", ["headlights", "taillights", "neon", "tint:neon"]],
	"cabin": ["INTERIOR", ["steering", "shifter", "gauges", "tint:dash"]],
	"upholstery":
	["TAPEÇARIA", ["seats", "tint:seats", "tint:bolsters", "trim", "tint:trim", "tint:stitch"]],
	REPAIR: ["CONSERTO", [REPAIR]],
}
## Where the camera goes for each of those cards: a key of SHOTS.
const GROUP_SHOTS := {
	CARS: CARS,
	"engine": "engine",
	"wheels": "wheels",
	"body": "front",
	"paint": "tint:body",
	"lights": "headlights",
	"cabin": "film",
	"upholstery": "film",
	REPAIR: REPAIR,
}
const TUNE := "tune"
const TUNE_TITLE := "ACERTO"
const KNOBS_OF := {
	"knobs:engine": ["boost", "final_drive", "diff_lock"],
	"knobs:wheels":
	[
		"height",
		"spring_front",
		"spring_rear",
		"damping",
		"bar_front",
		"bar_rear",
		"camber_front",
		"camber_rear",
		"brake_balance",
		"pressure"
	],
	"knobs:body": ["wing_angle"],
}
const SLOTS := {
	"engine": "MOTOR",
	"turbo": "TURBINA",
	"nitro": "NITRO",
	"ecu": "INJEÇÃO",
	"intake": "ADMISSÃO",
	"exhaust": "ESCAPE",
	"gearbox": "CÂMBIO",
	"differential": "DIFERENCIAL",
	"suspension": "SUSPENSÃO",
	"brakes": "FREIOS",
	"tires": "PNEUS",
	"diet": "DIETA",
	"front": "FRENTE",
	"rear": "TRASEIRA",
	"skirts": "SAIAS",
	"flares": "PARA-LAMAS",
	"hood": "CAPÔ",
	"wing": "AEROFÓLIO",
	"roof": "TETO",
	"trunk": "PORTA-MALAS",
	"louver": "PERSIANA",
	"wheels": "RODAS",
	"fitment": "TALA",
	"headlights": "FARÓIS",
	"taillights": "LANTERNAS",
	"film": "PELÍCULA",
	"neon": "NEON",
	"finish": "ACABAMENTO",
	"wrap": "ENVELOPAMENTO",
	"steering": "VOLANTE",
	"shifter": "MANOPLA",
	"seats": "BANCOS",
	"trim": "FORRAÇÃO",
	"gauges": "RELÓGIOS",
}
## What a slot is called on a car that has something else there.
const SLOTS_ON := {"trunk:saideira": "CAÇAMBA"}
const STOCK_ABOUT := {
	"engine": "O motor como saiu da fábrica.",
	"turbo": "Aspirado. Respira pelo nariz, igual todo mundo.",
	"nitro": "Sem garrafa. O porta-malas agradece.",
	"ecu": "Programa de fábrica, feito pra passar na vistoria.",
	"intake": "Caixa de ar de plástico, filtro de papel. Funciona.",
	"exhaust": "Um cano fino e silêncio. O síndico agradece.",
	"gearbox": "Cinco marchas pensadas para gastar pouco.",
	"differential": "Aberto. A roda que patina leva tudo.",
	"suspension": "Macia, alta e pronta para lombada.",
	"brakes": "Disco na frente e tambor atrás, do jeito que veio.",
	"tires": "Pneu comum, bom de tudo e ótimo de nada.",
	"diet": "Com tudo dentro: banco de trás, estepe e papel de bala.",
	"front": "Para-choque de fábrica. Já viu muita guia.",
	"rear": "Traseira de fábrica, lisa e comportada.",
	"skirts": "Sem saia. Perna de fora.",
	"flares": "Para-lama de fábrica, rente à lata.",
	"hood": "Capô liso, sem segredo.",
	"wing": "Do jeito que a fábrica deixou.",
	"roof": "Teto na cor do carro.",
	"trunk": "Vazio. Cabe compra, prancha e sonho.",
	"louver": "Vidro de trás livre, sol na nuca.",
	"wheels": "As que vieram da fábrica. Rodam, e só.",
	"fitment": "As quatro iguais, pretas e na medida do manual.",
	"headlights": "Farol de fábrica. Clareia o que dá.",
	"taillights": "Lanterna de fábrica, vermelha e âmbar.",
	"film": "Vidro limpo. Todo mundo vê quem tá dirigindo.",
	"neon": "Embaixo do carro, só asfalto.",
	"finish": "Verniz liso, brilho de concessionária.",
	"wrap": "Lata limpa, sem adesivo.",
	"steering": "Volante de fábrica, grosso e honesto.",
	"shifter": "Bolinha preta, gasta no lugar certo.",
	"seats": "O tecido da fábrica, gasto no lugar de sempre.",
	"trim": "Cinza de fábrica. Não suja e não anima.",
	"gauges": "Só o painel que veio.",
}
## What takes a colour: title and what it says with nothing on.
const TINTS := {
	"body": ["COR", ""],
	"second": ["SEGUNDA COR", "A cor que veio com o adesivo."],
	"wheels": ["COR DAS RODAS", "No metal, como saiu da caixa."],
	"calipers": ["PINÇAS", "Pinça crua. Ninguém repara."],
	"neon": ["COR DO NEON", "Branco de posto."],
	"dash": ["LUZ DO PAINEL", "Como veio de fábrica."],
	"seats": ["COR DO BANCO", "O miolo na cor do tecido que tá nele."],
	"bolsters": ["COR DAS ABAS", "As abas na cor em que o banco veio."],
	"trim": ["COR DO PAINEL", "Porta e painel na cor da forração."],
	"stitch": ["COSTURA", "Linha e cinto do jeito que vieram."],
}
## The slot that must have something on before its colour matters.
const TINT_NEEDS := {"second": "wrap", "neon": "neon"}
## Title, unit, decimals, and what each way does.
const KNOBS := {
	"height": ["ALTURA", "MM", 0, "Mais baixo gruda e raspa. Mais alto passa em tudo e balança."],
	"spring_front":
	["MOLA DA FRENTE", "N/MM", 0, "Mais dura responde rápido e escapa antes de frente."],
	"spring_rear":
	["MOLA DE TRÁS", "N/MM", 0, "Mais dura solta a traseira. Mais mole segura ela no chão."],
	"damping": ["AMORTECEDOR", "%", 0, "Mais firme para de balançar. Demais, quica no remendo."],
	"bar_front":
	["BARRA DA FRENTE", "N/MM", 0, "Mais grossa inclina menos e abre a frente na curva."],
	"bar_rear": ["BARRA DE TRÁS", "N/MM", 0, "Mais grossa ajuda a traseira a girar."],
	"camber_front":
	["CAMBAGEM FRENTE", "°", 1, "Roda deitada pega mais em curva e menos na freada."],
	"camber_rear": ["CAMBAGEM TRÁS", "°", 1, "Deitar a de trás segura a traseira na curva rápida."],
	"brake_balance":
	["FREIO NA FRENTE", "%", 0, "Pra frente, freia reto. Pra trás, a traseira vem junto."],
	"pressure": ["PRESSÃO DO PNEU", "PSI", 1, "Um pouco murcho gruda mais. Cheio rola solto."],
	"final_drive": ["RELAÇÃO FINAL", "", 2, "Mais curta arranca. Mais longa rende na reta."],
	"diff_lock": ["BLOQUEIO", "%", 0, "Mais travado puxa com as duas rodas e teima na curva."],
	"boost": ["TURBINA", "BAR", 2, "Mais pressão, mais força e mais demora pra encher."],
	"wing_angle": ["ÂNGULO DA ASA", "°", 0, "Mais asa cola na curva rápida e segura na reta."],
}
const LOCKED := "TRAVADO"
const LOCKED_ABOUT := "A peça que está no carro não regula. A que regula tá em %s."
const UNTUNE := "VOLTAR TUDO"
const UNTUNE_ABOUT := "Cada regulagem volta pra onde a peça veio."

## How the player stands with each car.
const DRIVING := "NA MÃO"
const MISSING := "FALTAM %s"
const GIFT := "DE GRAÇA"
const SOUND := "EM ORDEM"
const YOURS := "SEU"
const SWAP := "TROCA DE GRAÇA"
const IN_YARD := "PÁTIO: %s"
const FIRST_CAR := "O PRIMEIRO É DE GRAÇA. DEPOIS DO PRIMEIRO CORRE, CARRO CUSTA"
const YARD_ABOUT := "Tá no pátio, tomando sol. Paga e ele volta."
const MADE_IN := "%s, %d"

## The two jobs of the workshop, by DcGarage.repair's names, and what they say
## about the car from this much harm up.
const REPAIRS := {"mechanical": "MECÂNICA", "bodywork": "LATARIA"}
const VERDICTS := {
	"mechanical":
	[
		[0.5, "Motor no osso e roda torta. Milagre ter chegado."],
		[0.15, "Anda, mas puxa de lado e falta força."],
		[0.0001, "Coisa pouca. Aperto e alinhamento."],
		[0.0, "Tá redondo. Ninguém mexe."],
	],
	"bodywork":
	[
		[0.5, "O poste ganhou essa."],
		[0.15, "Amassado de respeito. A rua inteira já reparou."],
		[0.0001, "Risco e amassadinho. Martelinho resolve."],
		[0.0, "Lisa. Por enquanto."],
	],
}

## Where the class of a rating starts, its letter and what the street says.
const CLASSES := [
	[0, "D", "MANSO"],
	[380, "C", "ESPERTO"],
	[500, "B", "BRABO"],
	[640, "A", "NERVOSO"],
	[780, "S", "FORA DA LEI"],
]

## Which picture goes with a part or a regulation.
const CHARTS := {
	"engine": "dyno",
	"turbo": "dyno",
	"ecu": "dyno",
	"intake": "dyno",
	"exhaust": "dyno",
	"boost": "dyno",
	"gearbox": "gears",
	"final_drive": "gears",
}

## Target, yaw, pitch and distance of each shot from outside.
const SHOTS := {
	"": [Vector3(0, 0.62, 0.0), 212.0, 7.0, 5.9],
	"engine": [Vector3(0, 0.70, -0.8), 203.0, 11.0, 4.8],
	"turbo": [Vector3(0, 0.62, -1.0), 196.0, 8.0, 4.6],
	"ecu": [Vector3(0, 0.70, -0.6), 232.0, 12.0, 5.0],
	"intake": [Vector3(0, 0.66, -1.0), 162.0, 12.0, 4.2],
	"exhaust": [Vector3(-0.1, 0.42, 1.5), -26.0, 7.0, 3.0],
	"gearbox": [Vector3(0, 0.60, 0.0), 292.0, 6.0, 5.5],
	"differential": [Vector3(0, 0.45, -0.9), 214.0, 3.0, 4.6],
	"suspension": [Vector3(0, 0.55, 0.0), 252.0, 3.0, 5.6],
	"brakes": [Vector3(-0.7, 0.34, -1.2), 244.0, 6.0, 1.9],
	"tires": [Vector3(-0.7, 0.34, -1.24), 226.0, 6.0, 2.3],
	"front": [Vector3(0, 0.46, -1.5), 204.0, 6.0, 3.7],
	"rear": [Vector3(0, 0.52, 1.5), 24.0, 7.0, 3.7],
	"skirts": [Vector3(-0.6, 0.36, 0.0), 258.0, 4.0, 4.4],
	"flares": [Vector3(-0.5, 0.5, -0.7), 236.0, 7.0, 4.0],
	"hood": [Vector3(0, 0.85, -1.1), 199.0, 24.0, 3.7],
	"wing": [Vector3(0, 0.98, 1.4), 33.0, 15.0, 2.9],
	"roof": [Vector3(0, 1.1, 0.2), 215.0, 26.0, 4.6],
	"trunk": [Vector3(0, 0.95, 1.0), 28.0, 14.0, 4.8],
	"louver": [Vector3(0, 1.05, 1.0), 26.0, 20.0, 4.4],
	"wheels": [Vector3(-0.4, 0.42, -0.7), 244.0, 5.0, 3.6],
	"fitment": [Vector3(-0.3, 0.45, 0.6), 312.0, 6.0, 4.6],
	"headlights": [Vector3(0, 0.6, -1.6), 197.0, 5.0, 3.3],
	"taillights": [Vector3(0, 0.72, 1.7), 16.0, 7.0, 3.3],
	"film": [Vector3(0, 0.85, 0.2), 246.0, 8.0, 4.8],
	"neon": [Vector3(0, 0.4, 0.0), 230.0, 12.0, 5.8],
	"finish": [Vector3(0, 0.66, -0.2), 224.0, 12.0, 5.2],
	"wrap": [Vector3(0, 0.62, 0.0), 250.0, 9.0, 5.6],
	"tint:body": [Vector3(0, 0.62, 0.0), 222.0, 9.0, 5.7],
	"tint:second": [Vector3(0, 0.62, 0.0), 250.0, 9.0, 5.6],
	"tint:wheels": [Vector3(-0.4, 0.42, -0.7), 244.0, 5.0, 3.6],
	"tint:calipers": [Vector3(-0.7, 0.34, -1.24), 252.0, 5.0, 1.9],
	"tint:neon": [Vector3(0, 0.4, 0.0), 230.0, 12.0, 5.8],
	CARS: [Vector3(0, 0.62, 0.0), 218.0, 6.0, 6.2],
	TUNE: [Vector3(0, 0.55, 0.0), 246.0, 4.0, 5.8],
	REPAIR: [Vector3(0, 0.6, -0.5), 214.0, 8.0, 5.2],
}
## Where the head is and what it looks at, for what is inside, measured from where
## Cabin.view_origin says.
const INSIDE := {
	"nitro": [Vector3(0.05, 1.22, 0.0), Vector3(0.36, 0.44, -0.42)],
	"steering": [Vector3(-0.3, 1.2, 0.21), Vector3(-0.35, 0.93, -0.4)],
	"shifter": [Vector3(-0.12, 0.43, 0.2), Vector3(0.0, 0.225, 0.02)],
	"shifter:pistol": [Vector3(-0.24, 0.5, 0.24), Vector3(0.0, 0.25, 0.01)],
	"brakes:hydraulic-handbrake": [Vector3(0.09, 0.60, -0.50), Vector3(0.0, 0.24, 0.0)],
	"seats": [Vector3(0.38, 1.3, -0.42), Vector3(-0.08, 0.95, 0.45)],
	"trim": [Vector3(0.24, 1.2, 0.1), Vector3(0.0, 0.86, -0.5)],
	"gauges": [Vector3(-0.32, 1.28, 0.14), Vector3(-0.24, 1.02, -0.55)],
	"diet": [Vector3(0.17, 1.2, -0.48), Vector3(0.11, 0.95, 0.17)],
	"tint:dash": [Vector3(-0.33, 1.16, 0.14), Vector3(-0.3, 1.0, -0.5)],
	"tint:seats": [Vector3(0.38, 1.3, -0.42), Vector3(-0.08, 0.95, 0.45)],
	"tint:bolsters": [Vector3(0.38, 1.3, -0.42), Vector3(-0.08, 0.95, 0.45)],
	"tint:trim": [Vector3(0.24, 1.2, 0.1), Vector3(0.0, 0.86, -0.5)],
	"tint:stitch": [Vector3(0.38, 1.3, -0.42), Vector3(-0.08, 0.95, 0.45)],
}
## Pages that take a wheel off, by the name of its place, or turn the front ones to show
## the tread, from -1 to 1 as the steering.
const WHEEL_OFF := {"brakes": "WheelFL", "tint:calipers": "WheelFL"}
const TURNED := {"tires": 0.6}
## A lamp beside the camera, for what is black and under the car, and how strong it is.
const FILL := {
	"wing": 0.7,
	"tires": 1.4,
	"brakes": 1.1,
	"tint:calipers": 1.1,
	"brakes:hydraulic-handbrake": 0.7
}
## What is shown with the lamps on, and with how much of the room's light.
const LIT := {
	"headlights": 0.3,
	"taillights": 0.3,
	"neon": 0.12,
	"gauges": 0.8,
	"tint:neon": 0.12,
	"tint:dash": 0.3,
}


## Letter, nickname and share of the way to the next class.
static func class_of(rating: int) -> Array:
	var found: Array = CLASSES[0]
	var next := 1000
	for i in CLASSES.size():
		if rating >= int(CLASSES[i][0]):
			found = CLASSES[i]
			next = CLASSES[i + 1][0] if i + 1 < CLASSES.size() else 1000
	var from: int = found[0]
	return [found[1], found[2], float(rating - from) / float(next - from)]


## Title of a slot on a car.
static func slot_title(slot: String, car: String) -> String:
	return SLOTS_ON.get("%s:%s" % [slot, car], SLOTS[slot])
