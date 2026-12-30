# The files that only some areas of the map have, such as the timetable of the trains.
# The game opens one area, and `city.toml` beside it names those that go with it.
extends RefCounted

const CITY := "city.toml"


## Where `file` is, in the folder of the map and in the areas beside it.
static func find(folder: String, file: String) -> PackedStringArray:
	var own := ProjectSettings.globalize_path(folder).trim_suffix("/")
	var places := PackedStringArray([own])
	var beside := own.get_base_dir()
	var city := ConfigFile.new()
	if city.load(beside.path_join(CITY)) == OK:
		var areas: Array = city.get_value("", "areas", [])
		if areas.has(own.get_file()):
			for area: String in areas:
				if area != own.get_file():
					places.append(beside.path_join(area))
	var found := PackedStringArray()
	for place in places:
		var path := place.path_join(file)
		if FileAccess.file_exists(path):
			found.append(path)
	return found
