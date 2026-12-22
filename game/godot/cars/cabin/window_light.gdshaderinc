// How much light from outside reaches a point of the cabin, by hand: the
// windows of the hatch are a few flat openings, so following one ray to where
// it leaves the car is cheaper than a shadow map and lets street lamps sweep
// across the dashboard. Car space, metres, front at -Z. The openings follow
// shell() in art/cars/hatch-v3/cabin.cjs.

const vec4 WINDSHIELD = vec4(0.0, 0.901, -0.433, 1.236);
const vec4 REAR_GLASS = vec4(0.0, 0.630, 0.777, 1.938);
const vec4 SIDE_GLASS = vec4(0.960, 0.281, 0.0, 0.986);
const float ROOF = 1.43;

float opening(float value, float low, float high, float soft) {
	return smoothstep(low - soft, low + soft, value) * smoothstep(high + soft, high - soft, value);
}

float way_out(vec3 from, vec3 dir, vec4 plane) {
	float towards = dot(dir, plane.xyz);
	return towards > 1e-4 ? max((plane.w - dot(from, plane.xyz)) / towards, 0.0) : 1e4;
}

float through_windows(vec3 from, vec3 dir) {
	vec4 side_plane = vec4(SIDE_GLASS.x * sign(dir.x), SIDE_GLASS.yzw);
	float front = way_out(from, dir, WINDSHIELD);
	float rear = way_out(from, dir, REAR_GLASS);
	float side = way_out(from, dir, side_plane);
	float roof = way_out(from, dir, vec4(0.0, 1.0, 0.0, ROOF));
	float reach = min(min(front, rear), min(side, roof));
	vec3 at = from + dir * reach;
	// The edge of the light blurs with the distance to the window.
	float soft = 0.006 + 0.035 * reach;
	if (reach == front) {
		return opening(at.x, -0.585, 0.585, soft) * opening(at.y, 0.985, 1.405, soft);
	}
	if (reach == side) {
		float top = min(1.31, 1.31 + (at.z + 0.05) * 0.66) - max(at.z - 1.14, 0.0) * 1.7;
		float pillar = 1.0 - opening(at.z, 0.345, 0.435, soft);
		return opening(at.y, 0.905, top, soft) * opening(at.z, -0.62, 1.36, soft) * pillar;
	}
	if (reach == rear) {
		return opening(at.x, -0.55, 0.55, soft) * opening(at.y, 1.0, 1.39, soft);
	}
	return 0.0;
}
