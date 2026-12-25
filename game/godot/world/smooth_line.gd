# A curve through points that never swings past them (Steffen's monotone cubic),
# for shapes given by a few measures. `x` has to grow.
extends RefCounted

var _x: PackedFloat32Array
var _y: PackedFloat32Array
var _slope := PackedFloat32Array()


func _init(x: PackedFloat32Array, y: PackedFloat32Array) -> void:
	_x = x
	_y = y
	var last := x.size() - 1
	for i in x.size():
		var before := _rise(maxi(i - 1, 0))
		var after := _rise(mini(i, last - 1))
		if i == 0 or i == last:
			_slope.append(after if i == 0 else before)
			continue
		var h0 := x[i] - x[i - 1]
		var h1 := x[i + 1] - x[i]
		var middle := absf(before * h1 + after * h0) / (h0 + h1) * 0.5
		var least := minf(minf(absf(before), absf(after)), middle)
		_slope.append((signf(before) + signf(after)) * least)


func at(x: float) -> float:
	var i := clampi(_x.bsearch(x) - 1, 0, _x.size() - 2)
	var wide := _x[i + 1] - _x[i]
	var t := clampf((x - _x[i]) / wide, 0.0, 1.0)
	return _hermite(_y[i], _y[i + 1], _slope[i] * wide, _slope[i + 1] * wide, t)


static func _hermite(from: float, to: float, leaves: float, arrives: float, t: float) -> float:
	var t2 := t * t
	var t3 := t2 * t
	return (
		from * (2.0 * t3 - 3.0 * t2 + 1.0)
		+ leaves * (t3 - 2.0 * t2 + t)
		+ to * (3.0 * t2 - 2.0 * t3)
		+ arrives * (t3 - t2)
	)


func _rise(i: int) -> float:
	return (_y[i + 1] - _y[i]) / (_x[i + 1] - _x[i])
