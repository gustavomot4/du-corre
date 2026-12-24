# Text files of the player's. Writing goes through a second file, so that a
# crash or a power cut leaves the old one whole, and through a thread: the disk,
# or an antivirus on it, can take a quarter of a second, in the middle of a chase.
extends RefCounted

static var _thread: Thread
static var _lock := Mutex.new()
## Full path of each file still to write, and what goes in it. The last one wins.
static var _waiting: Dictionary[String, String] = {}
static var _writing := false


## The text, or empty when there is no file.
static func read(path: String) -> String:
	flush()
	if path.is_empty() or not FileAccess.file_exists(path):
		return ""
	return FileAccess.get_file_as_string(path)


## An empty path keeps nothing.
static func write(path: String, text: String) -> void:
	if path.is_empty() or text.is_empty():
		return
	_lock.lock()
	_waiting[_full(path)] = text
	var idle := not _writing
	_writing = true
	_lock.unlock()
	if not idle:
		return
	flush()
	_flush_on_exit()
	_thread = Thread.new()
	_thread.start(_work)


## Waits until everything is on the disk.
static func flush() -> void:
	if _thread != null:
		_thread.wait_to_finish()
		_thread = null


## Keeps a file this version cannot read: it may still matter to the player.
static func set_aside(path: String) -> void:
	var kept := path + ".old"
	DirAccess.copy_absolute(_full(path), _full(kept))
	push_warning("save: %s could not be read; kept as %s" % [path, kept])


static func _work() -> void:
	while true:
		_lock.lock()
		if _waiting.is_empty():
			_writing = false
			_lock.unlock()
			return
		var path: String = _waiting.keys()[0]
		var text := _waiting[path]
		_waiting.erase(path)
		_lock.unlock()
		_store(path, text)


static func _store(path: String, text: String) -> void:
	var draft := path + ".new"
	var file := FileAccess.open(draft, FileAccess.WRITE)
	if file == null:
		push_warning("save: could not write %s" % draft)
		return
	file.store_string(text)
	file.close()
	var status := DirAccess.rename_absolute(draft, path)
	if status != OK:
		push_warning("save: could not replace %s (%s)" % [path, status])


static func _flush_on_exit() -> void:
	var tree := Engine.get_main_loop() as SceneTree
	if tree != null and not tree.root.tree_exiting.is_connected(flush):
		tree.root.tree_exiting.connect(flush)


static func _full(path: String) -> String:
	return ProjectSettings.globalize_path(path)
