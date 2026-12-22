# Text files of the player's. Writing goes through a second file, so that a
# crash or a power cut leaves the old one whole.
extends RefCounted


## The text, or empty when there is no file.
static func read(path: String) -> String:
	if path.is_empty() or not FileAccess.file_exists(path):
		return ""
	return FileAccess.get_file_as_string(path)


## An empty path keeps nothing.
static func write(path: String, text: String) -> void:
	if path.is_empty() or text.is_empty():
		return
	var draft := path + ".new"
	var file := FileAccess.open(draft, FileAccess.WRITE)
	if file == null:
		push_warning("save: could not write %s" % draft)
		return
	file.store_string(text)
	file.close()
	var status := DirAccess.rename_absolute(_full(draft), _full(path))
	if status != OK:
		push_warning("save: could not replace %s (%s)" % [path, status])


## Keeps a file this version cannot read: it may still matter to the player.
static func set_aside(path: String) -> void:
	var kept := path + ".old"
	DirAccess.copy_absolute(_full(path), _full(kept))
	push_warning("save: %s could not be read; kept as %s" % [path, kept])


static func _full(path: String) -> String:
	return ProjectSettings.globalize_path(path)
