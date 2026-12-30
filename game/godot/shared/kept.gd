# Things that are made once and then shared, such as a wheel drawn by code. Several
# threads may ask: whoever is getting a car ready in the background and the main one.
extends RefCounted

var _all := {}
var _lock := Mutex.new()


## What was kept under this key, or what `make` gives, which is kept from now on. Two
## threads that ask at once may both make it, and get the same one.
func take(key: Variant, make: Callable) -> Variant:
	_lock.lock()
	var is_there := _all.has(key)
	var found: Variant = _all.get(key)
	_lock.unlock()
	if is_there:
		return found
	var fresh: Variant = make.call()
	_lock.lock()
	if not _all.has(key):
		_all[key] = fresh
	found = _all[key]
	_lock.unlock()
	return found


func has(key: Variant) -> bool:
	_lock.lock()
	var is_there := _all.has(key)
	_lock.unlock()
	return is_there
