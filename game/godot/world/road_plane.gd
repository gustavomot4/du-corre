# The plane of the road under a car, taken from where its tyres touch it: unlike the
# body, it does not lean in a curve nor dive when the car brakes.
extends RefCounted

const RATE := 10.0
## Further than this from one frame to the next, the car was put somewhere else, m.
const JUMP_M := 3.0

var plane := Plane(Vector3.UP, 0.0)
## The point of the road between the wheels.
var under := Vector3.ZERO


## Reads where the car stands in this frame. In the air the road stays as it was.
func follow(car: Node3D, delta: float) -> void:
	var at := car.get_global_transform_interpolated().origin
	var up := plane.normal
	var height := plane.distance_to(at)
	if int(car.call("wheels_in_contact")) == 4:
		# Front left, front right, rear left, rear right.
		var touch: Array[Vector3] = []
		for wheel in 4:
			touch.append(car.call("tyre_point", wheel))
		var along := touch[0] + touch[1] - touch[2] - touch[3]
		var across := touch[1] + touch[3] - touch[0] - touch[2]
		var seen := across.cross(along).normalized()
		if seen.y > 0.5:
			var middle := (touch[0] + touch[1] + touch[2] + touch[3]) * 0.25
			var jumped := absf(height) > JUMP_M or plane.d == 0.0
			var share := 1.0 if jumped else 1.0 - exp(-RATE * delta)
			up = up.lerp(seen, share).normalized()
			height = lerpf(height, Plane(seen, middle).distance_to(at), share)
	under = at - up * height
	plane = Plane(up, under)
