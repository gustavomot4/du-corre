# The asphalt photographs the lab already uses (Poly Haven, CC0, credited in
# CREDITOS.md), when `python art/lab/run.py --prepare` has fetched them. The
# materials work without them, only plainer.
extends RefCounted

const FOLDERS: Array[String] = [
	"res://../../generated/lab/materials/",
	"res://../../lab/materials/",
]
const FILES := {
	&"stone_map": "asphalt_02_diff_2k.jpg",
	&"rough_map": "asphalt_02_rough_2k.jpg",
	&"bump_map": "asphalt_02_nor_gl_2k.jpg",
}

var _images: Array[Image] = []
var _paths: Array[String] = []


## Shader parameter → texture. Empty when a file is missing.
func load_all() -> Dictionary[StringName, Texture2D]:
	var found: Dictionary[StringName, Texture2D] = {}
	for folder in FOLDERS:
		_paths.clear()
		for file: String in FILES.values():
			_paths.append(ProjectSettings.globalize_path(folder + file))
		if _paths.all(FileAccess.file_exists):
			break
		_paths.clear()
	if _paths.is_empty():
		return found
	# Decoding and mipmaps take most of a second in a row, so do them together.
	_images.resize(_paths.size())
	var task := WorkerThreadPool.add_group_task(_decode, _paths.size())
	WorkerThreadPool.wait_for_group_task_completion(task)
	for i in _paths.size():
		if _images[i] == null:
			return {}
		found[FILES.keys()[i]] = ImageTexture.create_from_image(_images[i])
	return found


func _decode(index: int) -> void:
	var image := Image.load_from_file(_paths[index])
	if image != null:
		image.generate_mipmaps()
	_images[index] = image
