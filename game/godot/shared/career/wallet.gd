# How the career stands, in the top right corner of every menu: the balance, the day and
# the hour, the respect of the street and what the licence already has against it.
extends RefCounted

const Vao := preload("res://shared/ui/vao.gd")
const PlayerCareer := preload("res://shared/career/player_career.gd")
const LINE := "DIA %d, %s   RESPEITO %d"
const LICENCE := "CARTEIRA %d DE %d"


## Nothing in the free mode, which has no money.
static func paint(on: CanvasItem) -> void:
	var career := PlayerCareer.active()
	if career == null:
		return
	var life: RefCounted = career.get("life")
	var status: Dictionary = life.call("status")
	var line := LINE % [status["day"], status["clock"], status["respect"]]
	var points: int = status["licence"]
	var licence := LICENCE % [points, status["licence_limit"]] if points > 0 else ""
	Vao.corner(on, balance(life), line, licence, Vao.DANGER)


static func balance(life: RefCounted) -> String:
	return life.call("money", (life.call("status") as Dictionary)["balance_cents"])
