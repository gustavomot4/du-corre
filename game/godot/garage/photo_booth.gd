# Takes the pictures on the cards of the garage: the player's own car with each part, the
# wheels cut out, the inside and the cars of the shop. A second car poses for them in a
# world of its own, one picture per frame at most, and the copy stays on the graphics
# card, so nothing waits for it. Nothing of this touches the car in the room.
#
# Whoever asks gets an empty texture at once, and it fills in by itself.
extends Node

## A picture that was asked for is ready.
signal developed(picture: Texture2D)

const Shots := preload("res://garage/photo_booth_shots.gd")
const Stage := preload("res://garage/photo_booth_stage.gd")
const Workshop := preload("res://garage/workshop.gd")
const ShaderQueue := preload("res://shared/graphics/shader_queue.gd")
const Poser := preload("res://garage/photo_booth_car.gd")
## Pixels of a picture on a screen of 1080 lines; a bigger window gets more of them. What
## matters is in the upper part: the name of the card covers the rest.
const CARD := Vector2i(540, 340)
const WHEEL := Vector2i(330, 330)
const LINES := 1080.0
const SHARPEST := 2.0
## How far above the middle the subject comes out, in heights of the picture.
const LIFT := 0.11
## Pictures that stay, the last ones asked for. One takes 0.7 MB at 1080 lines.
const KEPT := 160
## Work that took longer than this leaves the picture for the next frame, µs.
const PATIENCE_US := 2500
## A picture is taken again until it comes out whole, but not forever.
const MOST_TRIES := 6


class Order:
	var shot := ""
	var look := {}
	var key := ""
	var picture: DrawableTexture2D
	## The frame it was asked for in: a page asks for all of its cards at once.
	var page := 0


var _garage: RefCounted
## By what each one shows; the last ones used at the end.
var _album := {}
var _queue: Array[Order] = []
var _on_film: Order
var _posers := {}
## What each poser has on, by car.
var _worn := {}
var _room: Stage
var _table: Stage
var _table_shows := ""
var _wheel: Node3D
var _paste := BlitMaterial.new()
var _sharp := 1.0
var _tries := 0
var _shaders := ShaderQueue.new()
var _is_building := false
## The cars and the ways to see them that were already glanced at.
var _met := {}


func _init() -> void:
	name = "PhotoBooth"
	_paste.blend_mode = BlitMaterial.BLEND_MODE_DISABLED
	set_process(false)


## `garage` is the DcGarage. Call it once, after add_child.
func setup(garage: RefCounted) -> void:
	_garage = garage
	_sharp = clampf(get_viewport().get_visible_rect().size.y / LINES, 1.0, SHARPEST)


## False for the slots with nothing to see.
func has_picture(slot: String) -> bool:
	var known := slot in Shots.CABIN or Shots.OUTSIDE.has(slot) or Shots.LAID.has(slot)
	return slot not in Shots.UNSEEN and known


## Whether the picture of a part is only the part, with nothing behind it.
func is_cut_out(slot: String, id: String) -> bool:
	var look: Dictionary = _garage.call("look_if", slot, id)
	return Shots.kind_of(Shots.of_part(slot, look)) == Shots.Kind.WHEEL


## The player's car with this part; an empty `id` is the one it left the factory with.
## Null for a slot without a picture.
func of_part(slot: String, id: String) -> Texture2D:
	if not has_picture(slot):
		return null
	var look: Dictionary = _garage.call("look_if", slot, id)
	return _ask(Shots.of_part(slot, look), look)


## A car of the shop, as the player has it or as it comes.
func of_car(car: String) -> Texture2D:
	return _ask("cars", _garage.call("look_of", car))


## A car that is not in the shop, such as a rival's: `look` as DcGarage.look gives it.
func of_look(look: Dictionary) -> Texture2D:
	return _ask("cars", look)


## A picture for a group of cards: a key of Shots.GROUPS.
func of_group(group: String) -> Texture2D:
	return _ask(Shots.GROUPS[group], _garage.call("look"))


## Drops what is still waiting. What is ready stays.
func forget() -> void:
	_queue.clear()


## Pictures still to be taken.
func waiting() -> int:
	return _queue.size() + int(_on_film != null)


func _exit_tree() -> void:
	_shaders.leave()


func _ask(shot: String, look: Dictionary) -> Texture2D:
	var key := Shots.seen(shot, look)
	var order: Order = _album.get(key)
	if order == null:
		order = Order.new()
		order.shot = shot
		order.look = look
		order.key = key
		order.picture = _blank(WHEEL if Shots.kind_of(shot) == Shots.Kind.WHEEL else CARD)
	order.page = Engine.get_process_frames()
	_keep(order)
	if not order.look.is_empty() and order != _on_film and order not in _queue:
		_queue.append(order)
		set_process(true)
	return order.picture


func _blank(design: Vector2i) -> DrawableTexture2D:
	var pixels := Vector2i(Vector2(design) * _sharp)
	var out := DrawableTexture2D.new()
	out.setup(pixels.x, pixels.y, DrawableTexture2D.DRAWABLE_FORMAT_RGBA8, Color.TRANSPARENT, false)
	return out


func _keep(order: Order) -> void:
	_album.erase(order.key)
	_album[order.key] = order
	for key: String in _album.keys():
		if _album.size() <= KEPT:
			break
		if _album[key] not in _queue:
			_album.erase(key)


func _process(_delta: float) -> void:
	if _on_film != null:
		return
	if _is_building:
		_is_building = not _shaders.is_empty()
		return
	var order := _next()
	if order == null:
		set_process(not _queue.is_empty())
		return
	if not _pose(order):
		return
	var subject := "%s %s" % [order.look["car"], Shots.kind_of(order.shot)]
	if not _met.has(subject) and DisplayServer.get_name() != "headless":
		_met[subject] = true
		_stage_of(order).glance()
		_is_building = true
		return
	_queue.erase(order)
	_on_film = order
	if DisplayServer.get_name() == "headless":
		# Nothing is drawn, and nobody would say when.
		_develop.call_deferred()
		return
	_stage_of(order).shoot()
	RenderingServer.frame_post_draw.connect(_develop, CONNECT_ONE_SHOT)


# The first card of the newest page whose car was already read. Asking starts reading
# all the others.
func _next() -> Order:
	var found: Order = null
	for order in _queue:
		var inside := Shots.kind_of(order.shot) == Shots.Kind.INSIDE
		if Poser.is_at_hand(order.look, inside) and (found == null or order.page > found.page):
			found = order
	return found


func _stage_of(order: Order) -> Stage:
	return _table if Shots.kind_of(order.shot) == Shots.Kind.WHEEL else _room


# Gets the car and the camera ready, a step in each frame. True when only the picture is
# missing.
func _pose(order: Order) -> bool:
	var kind := Shots.kind_of(order.shot)
	if _room == null:
		_open_studio()
		return false
	if _table == null and kind == Shots.Kind.WHEEL:
		_table = Stage.new("Table", Vector2i(Vector2(WHEEL) * _sharp), true)
		add_child(_table)
		return false
	var car: String = order.look["car"]
	if not _posers.has(car):
		_posers[car] = Poser.new(car)
		_room.add_child(_posers[car])
		return false
	var began := Time.get_ticks_usec()
	var poser: Poser = _posers[car]
	_dress(poser, order)
	if kind == Shots.Kind.WHEEL:
		_lay_wheel(poser, order)
	else:
		for other: String in _posers:
			(_posers[other] as Node3D).visible = other == car
		if not poser.open(kind == Shots.Kind.INSIDE):
			return false
		_aim(poser, order)
	return Time.get_ticks_usec() - began < PATIENCE_US


func _open_studio() -> void:
	_room = Stage.new("Room", Vector2i(Vector2(CARD) * _sharp), false)
	add_child(_room)
	var workshop := get_parent().get_node_or_null("Workshop") as Node3D
	if workshop != null:
		_room.borrow(workshop)
		return
	# Out of the garage there is no room to copy, so the studio builds one. It stays, out
	# of sight, because the sign on the wall is drawn by it.
	workshop = Workshop.new()
	_room.add_child(workshop)
	_room.borrow(workshop)
	workshop.hide()


func _dress(poser: Poser, order: Order) -> void:
	var lit := Shots.LIT.has(order.shot.get_slice(":", 0))
	var steer: float = Shots.setting(Shots.STEER, order.shot, 0.0)
	poser.revs = Shots.setting(Shots.REVS, order.shot, 0.0)
	var wanted := str([order.look, lit, steer])
	if _worn.get(poser, "") != wanted:
		_worn[poser] = wanted
		poser.wear(order.look, lit, steer)


func _lay_wheel(poser: Poser, order: Order) -> void:
	if _table_shows == order.key:
		return
	_table_shows = order.key
	if _wheel != null:
		_wheel.queue_free()
		_wheel.hide()
	_wheel = poser.bare_brake() if order.shot == "brake" else poser.bare_wheel()
	_table.add_child(_wheel)
	var eye: Array = Shots.TABLE[order.shot]
	_table.aim(eye[0], Vector3.ZERO, eye[1], 0.0, false)


func _aim(poser: Poser, order: Order) -> void:
	_room.dim(Shots.setting(Shots.LIT, order.shot, 1.0))
	_room.fill(Shots.setting(Shots.FILL, order.shot, 0.0))
	if Shots.kind_of(order.shot) == Shots.Kind.INSIDE:
		var by_dials := Shots.DIALS.has(order.shot)
		var seat: Array = Shots.DIALS[order.shot] if by_dials else Shots.INSIDE[order.shot]
		var from := poser.dials() if by_dials else poser.view_origin(order.shot)
		var side := Vector3.ONE if by_dials else poser.view_side(order.shot)
		_room.aim(from + seat[0] * side, from + seat[1] * side, seat[2], LIFT, true)
		poser.get_node("Cabin").set("work_light", Shots.setting(Shots.LIT, order.shot, 1.0))
		return
	var shot: Array = Shots.OUTSIDE[order.shot]
	var target: Vector3 = shot[1]
	var yaw := deg_to_rad(shot[2])
	if not (shot[0] as String).is_empty():
		var spot := poser.spot(shot[0])
		if shot[0] in Shots.MIRRORED and spot.x > 0.0:
			target.x = -target.x
			yaw = -yaw
		target += spot
	var pitch := deg_to_rad(shot[3])
	var back := Vector3(sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch))
	# A longer car fits in the same picture from further back.
	var away: float = shot[4] * (poser.stretch() if shot[0] == "Middle" else 1.0)
	_room.aim(target + back * away, target, Shots.FOV, LIFT, false)


# The copy happens on the graphics card.
func _develop() -> void:
	var order := _on_film
	_on_film = null
	if DisplayServer.get_name() != "headless":
		_tries += 1
		if not _stage_of(order).is_whole() and _tries < MOST_TRIES:
			_queue.push_front(order)
			_is_building = true
			return
		var whole := Rect2i(Vector2i.ZERO, order.picture.get_size())
		var film := _stage_of(order).get_texture()
		order.picture.blit_rect(whole, film, Color.WHITE, 0, _paste)
	_tries = 0
	order.look = {}
	developed.emit(order.picture)
