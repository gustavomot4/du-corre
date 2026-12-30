// The ground round the stadium of Itaquera: pale concrete in large squares, and the
// asphalt of the car parks with a line for each car. Where it lies is in
// tools/osm-import/src/arena.rs, in whose plan it is drawn. For ground.gdshader, after
// its `hash`, `noise` and `within`.
const vec2 ARENA_CORNER = vec2(18395.144, -1668.577);
const vec2 ARENA_EAST = vec2(0.999953, 0.009713);
// Of the two car parks: west, east, the first aisle and how far apart they are.
const vec4 ARENA_WEST_LOT = vec4(-97.0, -27.5, 0.6, 14.65);
const vec4 ARENA_EAST_LOT = vec4(304.0, 386.0, 95.0, 14.55);
// Two courts beside the northern end: middle and half of the size.
const vec4 ARENA_COURT = vec4(46.9, 241.5, 14.0, 7.5);
const vec4 ARENA_FUTSAL = vec4(81.8, 218.4, 9.0, 4.6);

float arena_court(vec2 q, vec2 half_size, float pixel) {
	vec2 a = abs(q);
	vec2 o = a - half_size;
	float line = within(abs(max(o.x, o.y)), 0.04, pixel);
	line = max(line, max(o.x, o.y) < 0.0 ? within(a.x, 0.04, pixel) : 0.0);
	line = max(line, within(abs(length(q) - 1.8), 0.04, pixel));
	vec2 key = vec2(half_size.x - a.x, a.y);
	line = max(line, key.x > 0.0 && key.x < 5.8 && key.y < 2.45 ? max(within(abs(key.x - 5.8), 0.04, pixel), within(abs(key.y - 2.45), 0.04, pixel)) : 0.0);
	return line * clamp(0.10 / max(pixel, 0.001), 0.0, 1.0);
}

// rgb = colour, a = shine.
vec4 arena_square(vec2 p, float pixel, inout float height) {
	vec2 d = p - ARENA_CORNER;
	vec2 q = vec2(dot(d, ARENA_EAST), dot(d, vec2(ARENA_EAST.y, -ARENA_EAST.x)));
	float seen = 1.0 - smoothstep(0.03, 0.15, pixel);
	bool west = q.x < -10.5;
	bool east = q.x > 300.6 && q.y > 84.0;
	if (west || east) {
		vec3 color = vec3(0.066, 0.066, 0.068) * (0.78 + 0.30 * noise(p * 0.22) + 0.22 * noise(p * 9.0) * seen);
		color *= 1.0 - 0.30 * smoothstep(0.70, 0.88, noise(p * 0.8 + 31.0));
		vec4 lot = west ? ARENA_WEST_LOT : ARENA_EAST_LOT;
		float back = west ? -10.0 : 84.0;
		float from_aisle = abs(fract((q.y - lot.z) / lot.w + 0.5) - 0.5) * lot.w;
		if (q.x > lot.x && q.x < lot.y && q.y > back) {
			float worn = 0.45 + 0.55 * smoothstep(0.25, 0.60, noise(p * 2.7));
			float side = abs(fract(q.x / 2.5) - 0.5) * 2.5;
			float line = from_aisle > 2.7 ? within(1.25 - side, 0.05, pixel) : 0.0;
			line = max(line, within(abs(from_aisle - lot.w * 0.5), 0.05, pixel));
			color = mix(color, vec3(0.460), 0.8 * worn * line * clamp(0.12 / max(pixel, 0.001), 0.0, 1.0));
		}
		return vec4(color, 0.88);
	}
	vec2 court = q - ARENA_COURT.xy;
	vec2 futsal = q - ARENA_FUTSAL.xy;
	bool on_court = all(lessThan(abs(court), ARENA_COURT.zw + 2.4));
	bool on_futsal = all(lessThan(abs(futsal), ARENA_FUTSAL.zw + 0.7));
	if (on_court || on_futsal) {
		vec3 color = on_court ? vec3(0.085, 0.150, 0.235) : vec3(0.080, 0.190, 0.105);
		float line = on_court ? arena_court(court, ARENA_COURT.zw, pixel) : arena_court(futsal, ARENA_FUTSAL.zw, pixel);
		color *= 0.90 + 0.16 * noise(p * 1.3);
		return vec4(mix(color, vec3(0.560), line), 0.72);
	}
	const float SLAB = 4.0;
	vec2 c = q / SLAB;
	vec2 edge = (0.5 - abs(fract(c) - 0.5)) * SLAB;
	float joint = seen * within(min(edge.x, edge.y), 0.012, pixel);
	vec3 color = mix(vec3(0.225, 0.221, 0.210), vec3(0.285, 0.280, 0.266), hash(floor(c)));
	color *= 0.80 + 0.26 * noise(p * 0.16) + 0.12 * noise(p * 2.4);
	// A darker band of slabs each sixteen metres.
	vec2 band = step(vec2(3.0), mod(floor(c), 4.0));
	color *= 1.0 - 0.16 * max(band.x, band.y);
	color *= 1.0 - 0.50 * joint;
	height -= 0.006 * joint;
	return vec4(color, 0.80);
}
