# Which cars the computer brings to a race with friends: around the level of the people,
# one a bit below, one the same and one a bit above, and round again. The level of a car is
# the number the garage gives it (`rating`), here the average of the cars of the people.
extends RefCounted

## Share of the level each one gets, and how hard they drive (`pace` of
## `DcCar.race_laps`), in the order they are handed out.
const STEPS := {
	"below": {"level": 0.86, "pace": 1.0},
	"same": {"level": 1.0, "pace": 1.12},
	"above": {"level": 1.14, "pace": 1.24},
}
const ORDER: Array[String] = ["same", "above", "below"]
## Close enough to what was asked for, as a share of it.
const CLOSE := 0.035
## What makes a car faster or slower, tried in this order.
const PARTS: Array[String] = ["tires", "brakes", "exhaust", "suspension", "engine", "turbo"]
const TRIES := 14
## Whoever the draw left short looks at every part, at most this many times.
const LOOKS := 6


## Rivals for people whose cars average `level`, as `{step, id, name, rating, pace, garage}`.
static func choose(level: float, count: int, chance: RandomNumberGenerator) -> Array[Dictionary]:
	var shop := ClassDB.instantiate(&"DcGarage") as RefCounted
	var stock: Array[Dictionary] = []
	for model: Dictionary in shop.call("cars"):
		var rating := int(shop.call("figures_of", model["id"])["rating"])
		stock.append({"id": model["id"], "name": model["name"], "rating": rating})
	var taken := {}
	var out: Array[Dictionary] = []
	for i in count:
		var step := ORDER[i % ORDER.size()]
		var wanted: float = level * STEPS[step]["level"]
		var model := _nearest(stock, wanted, taken, chance)
		taken[model["id"]] = int(taken.get(model["id"], 0)) + 1
		var garage := ClassDB.instantiate(&"DcGarage") as RefCounted
		garage.call("drive", model["id"])
		var paints: Array = garage.call("paints")
		garage.call("set_paint", paints[chance.randi() % paints.size()]["id"])
		var rating := _tune(garage, model["rating"], wanted, chance)
		(
			out
			. append(
				{
					"step": step,
					"id": model["id"],
					"name": model["name"],
					"rating": rating,
					"pace": STEPS[step]["pace"],
					"garage": garage,
				}
			)
		)
	return out


# One of the three cars that need the least work to get there, and not the same for
# everybody.
static func _nearest(
	stock: Array[Dictionary], wanted: float, taken: Dictionary, chance: RandomNumberGenerator
) -> Dictionary:
	var far := func(model: Dictionary) -> float:
		var gap := wanted - float(model["rating"])
		# Parts bring a car up much further than down.
		var work := gap if gap >= 0.0 else -gap * 4.0
		return work + 150.0 * float(taken.get(model["id"], 0))
	var order := stock.duplicate()
	order.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return far.call(a) < far.call(b))
	var least: float = far.call(order[0])
	var fit := order.slice(0, 3).filter(
		func(model: Dictionary) -> bool: return far.call(model) <= maxf(least, wanted * 0.3)
	)
	# The workshop can raise a rating but cannot always undo a powerful stock engine.
	var close := fit.filter(
		func(model: Dictionary) -> bool: return model.rating <= wanted * (1.0 + CLOSE)
	)
	if not close.is_empty():
		fit = close
	return fit[chance.randi() % fit.size()]


# Puts parts on until the car is close to the level, never far over it.
static func _tune(
	garage: RefCounted, from: int, wanted: float, chance: RandomNumberGenerator
) -> int:
	var rating := from
	for i in TRIES:
		if absf(rating - wanted) <= wanted * CLOSE:
			break
		var slot := PARTS[i % PARTS.size()]
		var shelf: Array = garage.call("shelf", slot).filter(
			func(part: Dictionary) -> bool: return part["suits"]
		)
		if shelf.is_empty():
			continue
		var part: String = shelf[chance.randi() % shelf.size()]["id"]
		var then := int(garage.call("figures_if", slot, part)["rating"])
		if then <= wanted * (1.0 + CLOSE) and absf(then - wanted) < absf(rating - wanted):
			garage.call("install", slot, part)
			rating = then
	for i in LOOKS:
		if absf(rating - wanted) <= wanted * CLOSE:
			break
		var best := _best(garage, rating, wanted)
		if best.is_empty():
			break
		garage.call("install", best["slot"], best["part"])
		rating = best["rating"]
	return rating


# The part that brings the car closest to the level: {slot, part, rating}, or nothing.
static func _best(garage: RefCounted, rating: int, wanted: float) -> Dictionary:
	var best := {}
	var gap := absf(rating - wanted)
	for slot: String in PARTS:
		for part: Dictionary in garage.call("shelf", slot):
			if not part["suits"]:
				continue
			var then := int(garage.call("figures_if", slot, part["id"])["rating"])
			if then <= wanted * (1.0 + CLOSE) and absf(then - wanted) < gap:
				gap = absf(then - wanted)
				best = {"slot": slot, "part": part["id"], "rating": then}
	return best
