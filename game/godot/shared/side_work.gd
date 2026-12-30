# Work for a few threads of our own, for what makes meshes, textures and materials. Such a
# thread may have to wait for the main one, the only that talks to the graphics card. In
# the WorkerThreadPool that can lock the game for good: the physics runs there too, and the
# main thread waits for it. Here nobody waits but whoever asked, with `wait`.
extends Node

const MOST_THREADS := 3
const NAP_USEC := 200

static var _keeper: Node
static var _threads: Array[Thread] = []
static var _waiting: Array[Work] = []
static var _lock := Mutex.new()
static var _bell := Semaphore.new()
static var _closing := false


## Something on its way.
class Work:
	extends RefCounted
	var _what: Callable
	var _done := false

	func is_done() -> bool:
		return _done


## Sends a thread off to do `what`. Only on the main thread.
static func begin(what: Callable) -> Work:
	var work := Work.new()
	work._what = what
	if _closing:
		return work
	if not is_instance_valid(_keeper):
		_keeper = new()
		_keeper.name = "SideWork"
		(Engine.get_main_loop() as SceneTree).root.add_child.call_deferred(_keeper)
	_lock.lock()
	_waiting.append(work)
	_lock.unlock()
	if _threads.size() < clampi(OS.get_processor_count() / 3, 2, MOST_THREADS):
		var thread := Thread.new()
		_threads.append(thread)
		thread.start(_labour)
	_bell.post()
	return work


## Holds the main thread until a work is done.
static func wait(work: Work) -> void:
	while not work.is_done():
		RenderingServer.force_sync()
		OS.delay_usec(NAP_USEC)


static func _labour() -> void:
	while true:
		_bell.wait()
		_lock.lock()
		var work: Work = _waiting.pop_front()
		var over := _closing
		_lock.unlock()
		if over:
			return
		if work != null:
			work._what.call()
			work._what = Callable()
			work._done = true


# The game is leaving: whoever is in the middle of something ends it, and the rest is off.
func _exit_tree() -> void:
	_lock.lock()
	_closing = true
	_waiting.clear()
	_lock.unlock()
	for thread in _threads:
		_bell.post()
	for thread in _threads:
		while thread.is_alive():
			RenderingServer.force_sync()
			OS.delay_usec(NAP_USEC)
		thread.wait_to_finish()
	_threads.clear()
