# Whether the graphics card still has shaders to build. The engine builds them in the
# threads it keeps for unhurried work, tells how many it asked for but not how many are
# ready, and draws the big ones black until they are. So this takes a place in the same
# queue: once it holds every one of those threads at the same time, nobody else does.
extends RefCounted

const COUNTERS := [
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_MESH,
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SURFACE,
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_DRAW,
	RenderingServer.RENDERING_INFO_PIPELINE_COMPILATIONS_SPECIALIZATION,
]
const QUIET_FRAMES := 12
## The longest a thread is held waiting for the others, ms.
const HELD_MS := 400
const NAP_MS := 2
const THREADS := "threading/worker_pool/max_threads"
const UNHURRIED := "threading/worker_pool/low_priority_thread_ratio"

# Places of whoever left before their turn.
static var _left: Array[int] = []

## Frames without a new request before the queue is worth looking at.
var quiet_frames := QUIET_FRAMES

var _asked := -1
var _quiet := 0
var _tasks: Array[int] = []
var _round: Round


## One try at holding every thread.
class Round:
	extends RefCounted
	var wanted := 1
	var full := false
	var _inside := 0
	var _lock := Mutex.new()

	func hold() -> void:
		_step(1)
		var until := Time.get_ticks_msec() + HELD_MS
		while not full and Time.get_ticks_msec() < until:
			OS.delay_msec(NAP_MS)
		_step(-1)

	func _step(by: int) -> void:
		_lock.lock()
		_inside += by
		full = full or _inside >= wanted
		_lock.unlock()


## How many shaders the engine asked for since the game opened.
static func asked_so_far() -> int:
	var asked := 0
	for counter: RenderingServer.RenderingInfo in COUNTERS:
		asked += RenderingServer.get_rendering_info(counter)
	return asked


## Call once per frame until it answers true.
func is_empty() -> bool:
	var asked := asked_so_far()
	_quiet = _quiet + 1 if asked == _asked else 0
	_asked = asked
	_sweep()
	if not _tasks.is_empty():
		if not _tasks.all(WorkerThreadPool.is_task_completed):
			return false
		var free := _round.full
		leave()
		if free and _quiet >= quiet_frames:
			return true
	if _quiet >= quiet_frames and _left.is_empty():
		_round = Round.new()
		_round.wanted = _unhurried_threads()
		for i in _round.wanted:
			_tasks.append(WorkerThreadPool.add_task(_round.hold))
	return false


## Gives the threads back. Whoever stops asking before the end has to call it. The places
## still behind some shader are let go when their turn comes: waiting for them here would
## freeze the game until every shader is ready.
func leave() -> void:
	if _round != null:
		_round.full = true
	_left.append_array(_tasks)
	_tasks.clear()
	_sweep()


static func _sweep() -> void:
	var still: Array[int] = []
	for task in _left:
		if WorkerThreadPool.is_task_completed(task):
			WorkerThreadPool.wait_for_task_completion(task)
		else:
			still.append(task)
	_left = still


# As the engine counts them.
func _unhurried_threads() -> int:
	var all: int = ProjectSettings.get_setting(THREADS, -1)
	if all < 1:
		all = OS.get_processor_count()
	var share: float = ProjectSettings.get_setting(UNHURRIED, 0.3)
	return clampi(int(all * share), 1, maxi(all - 1, 1))
