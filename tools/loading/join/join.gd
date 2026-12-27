# Shows the frames of a folder one by one, for the engine to write them down as a film:
#   godot --path . --script res://join.gd --write-movie <film.ogv> --fixed-fps 30 -- <folder>
extends SceneTree


func _initialize() -> void:
	_run.call_deferred(OS.get_cmdline_user_args()[0])


func _run(folder: String) -> void:
	var sheet := TextureRect.new()
	sheet.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.add_child(sheet)
	var names := Array(DirAccess.get_files_at(folder))
	names.sort()
	# The film only begins on the second one: without this, the picture would run ahead.
	names.push_front(names.front())
	for file: String in names:
		sheet.texture = ImageTexture.create_from_image(Image.load_from_file(folder.path_join(file)))
		await process_frame
	print("OK: %d frames" % (names.size() - 1))
	quit()
