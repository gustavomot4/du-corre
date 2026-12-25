# The rows of the settings page, the same on the title screen and in the pause.
extends RefCounted

const MenuList := preload("res://shared/ui/menu_list.gd")
const GameSettings := preload("res://shared/settings/game_settings.gd")
const LEVELS := {
	"0": "MUDO", "20": "20 %", "40": "40 %", "60": "60 %", "80": "80 %", "100": "100 %"
}
const TITLES := {
	GameSettings.GRAPHICS: "GRÁFICOS",
	GameSettings.WINDOW: "TELA",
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
	GameSettings.WINDOW: {"full": "CHEIA", "framed": "EM JANELA"},
	GameSettings.SPEEDOMETER: {"cup": "COPO", "blade": "LÂMINA", "closing": "CERCO"},
	GameSettings.MAP: {"cup": "COPO", "blade": "LÂMINA", "closing": "CERCO"},
	GameSettings.SIZE: {"normal": "NORMAL", "large": "GRANDE"},
	GameSettings.WANTED: {"skulls": "CAVEIRAS", "stars": "ESTRELAS", "sirens": "GIROFLEX"},
	GameSettings.VOLUME: LEVELS,
	GameSettings.MUSIC: LEVELS,
	GameSettings.DAMAGE: {"full": "COMPLETO", "looks": "SÓ NA LATA", "off": "DESLIGADO"},
	GameSettings.POLICE: {"on": "NA RUA", "off": "DE FOLGA"},
}


static func fill(list: MenuList) -> void:
	var settings := GameSettings.shared()
	for key: String in TITLES:
		var names: Dictionary = NAMES[key]
		list.add_choice(
			TITLES[key],
			func() -> String: return names[settings.call("value", key)],
			func(direction: int) -> void: settings.call("step", key, direction)
		)
