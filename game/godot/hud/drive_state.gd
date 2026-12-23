# What the HUD shows about the car, read once per frame from DcCar. Gauges only
# read this object and never talk to the car (the view model of the HUD).
extends RefCounted

## Fraction of the redline where the gauges ask for the next gear.
const WARN_AT := 0.89

var kmh := 0
var rpm := 0.0
var gear := "N"
var automatic := true
var redline := 6400.0
## Top of the dial: the first whole thousand clear of the redline.
var dial_max := 7000.0
var warn_rpm := 5700.0
var hot := false
var high_beam := false
## 1 right after a gear change, fading to 0.
var shift_flash := 0.0


func read(car: Node, delta: float) -> void:
	kmh = roundi(absf(float(car.call("speed_kmh"))))
	rpm = maxf(float(car.call("rpm")), 0.0)
	automatic = bool(car.call("is_automatic"))
	var limit := float(car.call("redline_rpm"))
	if limit > 0.0:
		redline = limit
	dial_max = ceilf((redline + 400.0) / 1000.0) * 1000.0
	warn_rpm = redline * WARN_AT
	hot = rpm >= warn_rpm
	high_beam = bool(car.call("is_high_beam"))
	var now := String(car.call("gear_label"))
	shift_flash = maxf(shift_flash - delta / 0.25, 0.0)
	if now != gear:
		gear = now
		shift_flash = 1.0
