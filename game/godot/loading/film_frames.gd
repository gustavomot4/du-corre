# The pictures of the film of a loading, one after the other, without ever holding the
# game: each one is read and unfolded in another thread before its time, and the main
# thread only hands it to the graphics card. A jump costs nothing, because every picture
# stands by itself. (The video player of the engine works on the main thread, and a jump
# stopped the game for a quarter of a second.)
extends TextureRect

## At the start of the file, with how many pictures there are and where each one ends:
## tools/loading/make.py writes it.
const MARK := "DCF1"
const FPS := 30.0
## Pictures kept ready ahead of the one on the screen.
const AHEAD := 8


## One picture on its way from the disk.
class Coming:
	extends RefCounted
	var index := 0
	var is_done := false
	var image: Image


var _path := ""
var _ends := PackedInt64Array()
var _first := 0
var _coming: Array[Coming] = []
var _shown := -1
var _sheet: ImageTexture
var _reader := Thread.new()
var _asked: Array[Callable] = []
var _bell := Semaphore.new()
var _lock := Mutex.new()


## Whether there are pictures in this file.
static func is_film(path: String) -> bool:
	var file := FileAccess.open(path, FileAccess.READ)
	return file != null and file.get_buffer(MARK.length()).get_string_from_ascii() == MARK


func _init() -> void:
	expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func open(path: String) -> bool:
	if not is_film(path):
		return false
	var file := FileAccess.open(path, FileAccess.READ)
	file.seek(MARK.length())
	_path = path
	_ends.clear()
	for i in file.get_32():
		_ends.append(file.get_64())
	_first = file.get_position()
	return not _ends.is_empty()


func count() -> int:
	return _ends.size()


## Shows the picture of this moment, or the last one that is ready, and sends for the next.
func show_at(time_s: float) -> void:
	if _ends.is_empty():
		return
	var now := posmod(floori(time_s * FPS + 0.01), count())
	var best: Coming = null
	var kept: Array[Coming] = []
	for one in _coming:
		var late := posmod(now - one.index, count())
		var is_past := late < count() / 2.0
		if not one.is_done:
			kept.append(one)
			continue
		if is_past:
			if best == null or late < posmod(now - best.index, count()):
				best = one
		elif count() - late <= AHEAD:
			kept.append(one)
	_coming = kept
	if best != null and best.image != null and best.index != _shown:
		_put(best)
	for step in AHEAD:
		var index := posmod(now + step, count())
		if (
			index != _shown
			and not _coming.any(func(one: Coming) -> bool: return one.index == index)
		):
			_send_for(index)


## What is on the screen, for tests: -1 before the first.
func shown() -> int:
	return _shown


func _send_for(index: int) -> void:
	var one := Coming.new()
	one.index = index
	var from := _first + (_ends[index - 1] if index > 0 else 0)
	_coming.append(one)
	_lock.lock()
	_asked.append(_read.bind(one, _path, from, _first + _ends[index] - from))
	_lock.unlock()
	if not _reader.is_started():
		_reader.start(_read_all)
	_bell.post()


# A callable does not keep its object, but it keeps what is bound to it.
static func _read(one: Coming, path: String, from: int, size: int) -> void:
	var file := FileAccess.open(path, FileAccess.READ)
	if file != null:
		file.seek(from)
		var fresh := Image.new()
		if fresh.load_jpg_from_buffer(file.get_buffer(size)) == OK:
			# As the graphics card takes it, so that the main thread has nothing to turn.
			fresh.convert(Image.FORMAT_RGBA8)
			one.image = fresh
	one.is_done = true


# On the thread of its own: the ones of the engine are busy with shaders just then.
func _read_all() -> void:
	while true:
		_bell.wait()
		_lock.lock()
		var next: Callable = _asked.pop_front() if not _asked.is_empty() else Callable()
		_lock.unlock()
		if not next.is_valid():
			return
		next.call()


func _put(one: Coming) -> void:
	_shown = one.index
	if _sheet == null:
		_sheet = ImageTexture.create_from_image(one.image)
		texture = _sheet
	else:
		_sheet.update(one.image)


func _exit_tree() -> void:
	_lock.lock()
	_asked.clear()
	_lock.unlock()
	if _reader.is_started():
		_bell.post()
		_reader.wait_to_finish()
	_bell = Semaphore.new()
	_coming.clear()
