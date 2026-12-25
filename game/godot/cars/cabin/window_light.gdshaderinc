// How much light from outside reaches a point of the cabin, by hand: the
// windows of a car are a few flat openings, so following one ray to where
// it leaves the car is cheaper than a shadow map and lets street lamps sweep
// across the dashboard. Car space, metres, front at -Z. The numbers are the ones of
// the Hatch 03, shell() in art/cars/hatch-v3/cabin.cjs; other cars bring theirs in the
// extras of their mesh.

/// Planes of the glass, and the height of the roof.
uniform vec4 windshield = vec4(0.0, 0.901, -0.433, 1.236);
uniform vec4 rear_glass = vec4(0.0, 0.630, 0.777, 1.938);
uniform vec4 side_glass = vec4(0.960, 0.281, 0.0, 0.986);
uniform float roof = 1.43;
/// Half width, bottom and top.
uniform vec3 front_opening = vec3(0.585, 0.985, 1.405);
uniform vec3 rear_opening = vec3(0.55, 1.0, 1.39);
/// Bottom and top, front and back.
uniform vec4 side_opening = vec4(0.905, 1.31, -0.62, 1.36);
/// The top falls towards the front before x, by y, and towards the back after z, by w.
uniform vec4 side_slopes = vec4(-0.05, 0.66, 1.14, 1.7);
/// The pillar between the doors, from front to back.
uniform vec2 side_post = vec2(0.345, 0.435);

float opening(float value, float low, float high, float soft) {
	return smoothstep(low - soft, low + soft, value) * smoothstep(high + soft, high - soft, value);
}

float way_out(vec3 from, vec3 dir, vec4 plane) {
	float towards = dot(dir, plane.xyz);
	return towards > 1e-4 ? max((plane.w - dot(from, plane.xyz)) / towards, 0.0) : 1e4;
}

float through_windows(vec3 from, vec3 dir) {
	vec4 side_plane = vec4(side_glass.x * sign(dir.x), side_glass.yzw);
	float front = way_out(from, dir, windshield);
	float rear = way_out(from, dir, rear_glass);
	float side = way_out(from, dir, side_plane);
	float up = way_out(from, dir, vec4(0.0, 1.0, 0.0, roof));
	float reach = min(min(front, rear), min(side, up));
	vec3 at = from + dir * reach;
	// The edge of the light blurs with the distance to the window.
	float soft = 0.006 + 0.035 * reach;
	if (reach == front) {
		return opening(at.x, -front_opening.x, front_opening.x, soft) * opening(at.y, front_opening.y, front_opening.z, soft);
	}
	if (reach == side) {
		float top = side_opening.y + min((at.z - side_slopes.x) * side_slopes.y, 0.0);
		top -= max(at.z - side_slopes.z, 0.0) * side_slopes.w;
		float pillar = 1.0 - opening(at.z, side_post.x, side_post.y, soft);
		return opening(at.y, side_opening.x, top, soft) * opening(at.z, side_opening.z, side_opening.w, soft) * pillar;
	}
	if (reach == rear) {
		return opening(at.x, -rear_opening.x, rear_opening.x, soft) * opening(at.y, rear_opening.y, rear_opening.z, soft);
	}
	return 0.0;
}
