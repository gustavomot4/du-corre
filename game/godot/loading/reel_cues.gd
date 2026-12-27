# Writes what every engine of the loading reel does, frame by frame, for whoever makes its
# sound: godot --headless --path godot --script res://loading/reel_cues.gd -- <file.csv>
extends SceneTree

const Reel := preload("res://loading/reel.gd")
const FRAME_S := 1.0 / 60.0


func _initialize() -> void:
	var path: String = OS.get_cmdline_user_args()[0]
	var file := FileAccess.open(path, FileAccess.WRITE)
	for shot: Dictionary in Reel.SHOTS:
		var who: String = shot.get("cars", ["gole"])[0]
		var spec: Dictionary = Reel.LOOKS[who]
		file.store_line("# %.2f %s %s" % [shot["from"], spec["car"], " ".join(spec["parts"])])
		var frames := roundi(float(shot["beats"]) * Reel.BEAT_S / FRAME_S)
		for i in frames:
			file.store_line(_line(shot, float(i) / frames))
	file.close()
	print("OK: cues in ", path)
	quit()


func _line(shot: Dictionary, share: float) -> String:
	var pair := func(key: String, otherwise: float) -> float:
		return lerpf(shot[key][0], shot[key][1], share) if shot.has(key) else otherwise
	var beats: float = share * float(shot["beats"])
	var speed: float = pair.call("speed", 0.0)
	var foot := 1.0
	if shot.has("blips"):
		foot = 1.0 if fposmod(beats, shot["blips"]) < 0.6 else 0.0
	if shot.has("bass"):
		foot = 0.15
	var shifting := false
	if shot.has("gears"):
		shifting = absf(share - float(shot["gears"][2])) < 0.09
		foot = 0.0 if shifting else 1.0
	var pops: int = shot.get("pops", []).filter(func(at: float) -> bool: return at <= beats).size()
	var line := [
		minf(Reel.revs_at(shot, share), 1.0),
		foot,
		0 if speed < 0.5 else int(shot.get("gear", 3)),
		int(shifting),
		speed,
		pair.call("front", speed),
		pair.call("rear", speed),
		clampf(pair.call("bar", 0.6) / 1.5, 0.0, 1.0),
		pair.call("gas", 0.0),
		pops,
	]
	return ",".join(line.map(func(value: Variant) -> String: return "%.4f" % float(value)))
