# Fotos do menu que o jogo tem hoje, para comparar com as propostas. Usa carreira, garagem
# e ajustes de mentira: nunca abre os arquivos do jogador.
extends SceneTree

const PG := preload("res://shared/garage/player_garage.gd")
const PC := preload("res://shared/career/player_career.gd")
const GS := preload("res://shared/settings/game_settings.gd")
const SAVE := (
	"version = 1\nbalance_cents = 248000\nrespect = 34\nday = 6\nclock_min = 1360\ndeliveries = 9\n"
	+ 'parts = ["wheels/rally"]\n[car]\nversion = 2\ncar = "gole"\npaint = "farol"\n'
	+ '[car.parts]\nwheels = "wheels/rally"\n'
)

var out := ""


func _initialize() -> void:
	# O controle do dono, que joga ao lado, não pode mexer nesta janela.
	Input.set("ignore_joypad_on_unfocused_application", true)
	for a in OS.get_cmdline_user_args():
		if a.begins_with("out="):
			out = a.trim_prefix("out=")
	PC.file = "user://menu_estudo.toml"
	var file := FileAccess.open(PC.file, FileAccess.WRITE)
	file.store_string(SAVE)
	file.close()
	GS.use(GS.new("user://menu_estudo.cfg"))
	GS.shared().call("choose", GS.GRAPHICS, "high")
	PG.use(PG.new(""))
	PC.follow_settings()
	run.call_deferred()


func run() -> void:
	var life: RefCounted = PC.active().get("life")
	var garage: RefCounted = PG.shared().get("garage")
	print("quadros grupos ", garage.call("groups"))
	print("quadros status ", life.call("status"), " carro ", garage.call("driving"))
	print("quadros agora ", garage.call("figures"))
	for id: String in ["steelies", "five-star", "snowflake", "deep-dish", "ten-spoke"]:
		print("quadros ", id, " ", garage.call("figures_if", "wheels", "wheels/" + id))
	change_scene_to_file("res://garage/garage.tscn")
	await wait(70)
	await shot("garagem")
	current_scene.call("open_tab", "body")
	await wait(50)
	await shot("garagem-visual")
	current_scene.call("open_page", "wheels")
	await wait(4)
	(current_scene.get("_list").get_child(7) as Button).grab_focus()
	await wait(80)
	await shot("rodas")
	change_scene_to_file("res://menu/title.tscn")
	await wait(5)
	var stage: Node = current_scene.get("_stage")
	while stage.has_method("is_covered") and bool(stage.call("is_covered")):
		await process_frame
	await wait(60)
	await shot("inicial")
	current_scene.call("play")
	await wait(130)
	var pause: Node = (current_scene.get("_hud") as Node).get_node("PauseMenu")
	pause.call("open")
	pause.call("_show", "settings")
	await wait(20)
	await shot("pausa")
	PC.close()
	for e: String in ["toml", "cfg"]:
		DirAccess.remove_absolute(ProjectSettings.globalize_path("user://menu_estudo." + e))
	quit()


func shot(name: String) -> void:
	await RenderingServer.frame_post_draw
	root.get_texture().get_image().save_jpg("%s/%s.jpg" % [out, name], 0.93)
	print("quadros foto ", name)


func wait(n: int) -> void:
	for _i in n:
		await process_frame
