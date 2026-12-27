# Draws the reel, frame by frame, for tools/loading to make the film of the loading screen
# with them. It needs a window, and one tick of 1/120 s for each moment it draws:
#
#   godot --path godot --script res://loading/reel_film.gd --fixed-fps 120
#       -- frames=<folder> [from=<beat> to=<beat>]
extends SceneTree

const Reel := preload("res://loading/reel.gd")
const ShaderQueue := preload("res://shared/graphics/shader_queue.gd")
const SIZE := Vector2i(1280, 720)
const FPS := 30
## Moments of each frame, laid one over the other: what moves leaves its trace.
const TRACES := 4
const QUALITY := 0.97
## Frames for the first pictures of a shot, and the longest wait for its shaders.
const SETTLE := 3
const LONGEST_WAIT_MS := 120000

## Light adds up, and the numbers of a picture do not: they are bent for the eye. A precise
## viewport straightens what it reads by itself, and DEVELOP bends the sum again.
const LAY := "shader_type canvas_item;
render_mode unshaded;
uniform float share = 1.0;
void fragment() { COLOR = vec4(texture(TEXTURE, UV).rgb, share); }"
const DEVELOP := "shader_type canvas_item;
render_mode unshaded;
void fragment() { COLOR = vec4(pow(texture(TEXTURE, UV).rgb, vec3(1.0 / 2.2)), 1.0); }"

var _picture: SubViewport
var _trace: ShaderMaterial


func _initialize() -> void:
	# Every moment is placed by hand: nothing has to be smoothed between two of them.
	physics_interpolation = false
	var words := {}
	for word in OS.get_cmdline_user_args():
		words[word.get_slice("=", 0)] = word.substr(word.find("=") + 1)
	var from := float(words.get("from", 0.0))
	_draw.call_deferred(words["frames"], from, float(words.get("to", Reel.LENGTH)))


static func _frame_at(beat: float) -> int:
	return roundi(beat * Reel.BEAT_S * FPS)


func _draw(folder: String, from: float, to: float) -> void:
	DirAccess.make_dir_recursive_absolute(folder)
	var reel := _set_up()
	reel.bring(from, to)
	await reel.rehearse(from, to)
	await _wait_for_shaders(reel, from, to)
	var step := 1.0 / (FPS * TRACES)
	var last := _frame_at(to)
	for index in range(_frame_at(from), last):
		for trace in TRACES:
			var now := (index * TRACES + trace) * step
			_trace.set_shader_parameter("share", 1.0 / (trace + 1))
			# A hair later, for a cut to fall on its own frame.
			reel.show_at(now / Reel.BEAT_S + 0.0001, step)
			await RenderingServer.frame_post_draw
		var image := _picture.get_texture().get_image()
		if image.save_jpg("%s/%04d.jpg" % [folder, index], QUALITY) != OK:
			push_error("reel_film: could not write in " + folder)
			quit(1)
			return
		if index % FPS == 0:
			print("  %d of %d" % [index, last])
	print("OK: frames in ", folder)
	quit()


# The reel is drawn in the first viewport, the second adds its moments up in linear light
# and the third gives the sum back as a picture. The inner one is always drawn first.
func _set_up() -> Reel:
	_picture = _viewport(false)
	root.add_child(_picture)
	# For whoever is waiting to see how far it is.
	var window := TextureRect.new()
	window.texture = _picture.get_texture()
	window.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	window.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.add_child(window)
	var sum := _viewport(true)
	sum.render_target_clear_mode = SubViewport.CLEAR_MODE_NEVER
	_picture.add_child(sum)
	var set_of := _viewport(false)
	set_of.own_world_3d = true
	set_of.msaa_3d = root.msaa_3d
	set_of.screen_space_aa = root.screen_space_aa
	set_of.positional_shadow_atlas_size = 0
	sum.add_child(set_of)
	var reel := Reel.new()
	set_of.add_child(reel)
	_trace = _sheet(sum, set_of, LAY)
	_sheet(_picture, sum, DEVELOP)
	return reel


func _viewport(precise: bool) -> SubViewport:
	var made := SubViewport.new()
	made.size = SIZE
	made.use_hdr_2d = precise
	made.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	return made


func _sheet(onto: SubViewport, of: SubViewport, code: String) -> ShaderMaterial:
	var sheet := TextureRect.new()
	sheet.texture = of.get_texture()
	sheet.size = SIZE
	var material := ShaderMaterial.new()
	material.shader = Shader.new()
	material.shader.code = code
	sheet.material = material
	onto.add_child(sheet)
	return material


# The graphics card draws a thing late the first time: every shot is shown once before.
func _wait_for_shaders(reel: Reel, from: float, to: float) -> void:
	for shot: Dictionary in Reel.SHOTS:
		if shot["from"] >= to or shot["from"] + shot["beats"] <= from:
			continue
		for share: float in [0.02, 0.5, 0.98]:
			reel.show_at(float(shot["from"]) + share * float(shot["beats"]), 1.0 / FPS)
			for i in SETTLE:
				await process_frame
	var queue := ShaderQueue.new()
	var until := Time.get_ticks_msec() + LONGEST_WAIT_MS
	while not queue.is_empty() and Time.get_ticks_msec() < until:
		await process_frame
	queue.leave()
	reel.rewind()
