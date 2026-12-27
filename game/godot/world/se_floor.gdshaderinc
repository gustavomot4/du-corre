// The paving of Praça da Sé: dark granite slabs with the star of the winds round
// the zero mark, pink stones under the palms, and red panels between bands of
// granite in the rest. The plan is in tools/osm-import/src/se_square.rs: change both
// together. From photographs that were only looked at (docs/mapa.md).
// For ground.gdshader, after its `hash`, `noise` and `within`.
const vec2 SE_DOORS = vec2(2222.0, -1173.0);
const vec2 SE_AHEAD = vec2(0.41, -0.912);
/// The zero mark, ahead of the doors and across.
const vec2 SE_ZERO = vec2(52.4, -2.0);
/// The esplanade, across and ahead, and how far the pink stones go on each side.
const vec4 SE_SLABS = vec4(-12.5, 8.5, 17.0, 104.0);
const float SE_PINK_M = 6.4;

// How far inside a star of the winds `q` is, m: `points` of them out to `tip`, from
// a waist of `waist` between two.
float se_star(vec2 q, float points, float turn, float tip, float waist) {
	float step_a = TAU / points;
	float a = abs(mod(atan(q.x, q.y) + turn + step_a * 0.5, step_a) - step_a * 0.5);
	vec2 v = length(q) * vec2(cos(a), sin(a));
	vec2 low = waist * vec2(cos(step_a * 0.5), sin(step_a * 0.5));
	vec2 edge = normalize(low - vec2(tip, 0.0));
	return dot(v - vec2(tip, 0.0), vec2(-edge.y, edge.x));
}

// rgb = colour, a = shine.
vec4 se_square(vec2 p, float pixel, inout float height) {
	vec2 d = p - SE_DOORS;
	// Across and ahead.
	vec2 q = vec2(dot(d, vec2(-SE_AHEAD.y, SE_AHEAD.x)), dot(d, SE_AHEAD));
	float seen = 1.0 - smoothstep(0.02, 0.10, pixel);
	float far = 1.0 - smoothstep(0.10, 0.60, pixel);
	bool long_way = q.y > SE_SLABS.z && q.y < SE_SLABS.w;
	float beside = max(SE_SLABS.x - q.x, q.x - SE_SLABS.y);
	if (long_way && beside < 0.0) {
		vec2 size = vec2(1.2, 0.6);
		vec2 c = q / size;
		c.y += 0.5 * mod(floor(c.x), 2.0);
		float slab = mix(hash(floor(c)), 0.5, 1.0 - far);
		vec3 color = mix(vec3(0.074, 0.072, 0.070), vec3(0.118, 0.114, 0.108), slab);
		vec2 edge = (0.5 - abs(fract(c) - 0.5)) * size;
		vec2 w = q - SE_ZERO.yx;
		float r = length(w);
		if (r < 10.4) {
			// Slate, a pale ring in it, and the star in white marble to the edge.
			// North on the map is up here.
			vec2 n = p - (SE_DOORS + SE_AHEAD * SE_ZERO.x + vec2(-SE_AHEAD.y, SE_AHEAD.x) * SE_ZERO.y);
			vec3 slate = mix(vec3(0.034, 0.035, 0.037), vec3(0.060, 0.061, 0.062), slab);
			// Every slab has its own veins, grey and never straight.
			vec2 grain = p * 1.7 + 9.0 * vec2(hash(floor(c)), hash(floor(c) + 7.0));
			float vein = abs(noise(grain * vec2(0.8, 2.3) + 1.7 * noise(grain * 1.3)) - 0.5) * 2.0;
			vec3 marble = mix(vec3(0.120, 0.123, 0.128), vec3(0.262, 0.257, 0.246), smoothstep(0.02, 0.38, vein));
			marble *= 0.86 + 0.24 * slab;
			color = mix(slate, color * 1.25, within(abs(r - 8.3), 0.62, pixel));
			float eight = se_star(n, 4.0, 0.0, 10.2, 2.6);
			float four = se_star(n, 4.0, TAU / 8.0, 7.4, 2.9);
			float star = max(within(-four, 0.0, pixel), within(-eight, 0.0, pixel));
			color = mix(color, marble, star);
			// Each point is cut along its middle.
			float a = mod(atan(n.x, n.y) + TAU / 16.0, TAU / 8.0) - TAU / 16.0;
			edge.x = min(edge.x, max(abs(a) * r, 1.0 - star));
			color = mix(color, vec3(0.074, 0.076, 0.080) * (0.9 + 0.2 * slab), within(r - 2.05, 0.0, pixel));
			edge.y = min(edge.y, abs(r - 2.05));
		}
		float joint = seen * within(min(edge.x, edge.y), 0.004, pixel);
		height -= 0.004 * joint;
		color *= 0.90 + 0.2 * noise(p * 0.7);
		return vec4(color * (1.0 - 0.5 * joint), 0.52);
	}
	if (long_way && beside < SE_PINK_M) {
		// Rough stones round the palms, a kerb on both sides, moss by the trunks.
		vec2 c = q / 0.09 + 0.25 * vec2(noise(q * 5.0), noise(q * 5.0 + 3.0));
		float one = mix(hash(floor(c)), 0.5, 1.0 - seen);
		vec3 color = mix(vec3(0.082, 0.062, 0.052), vec3(0.158, 0.122, 0.104), one);
		vec2 edge = 0.5 - abs(fract(c) - 0.5);
		float joint = seen * within(min(edge.x, edge.y), 0.09, pixel / 0.09);
		color *= 1.0 - 0.5 * joint;
		height -= 0.006 * joint;
		float trunk = length(vec2(beside - 3.2, mod(q.y - 23.0 + 2.86, 5.72) - 2.86));
		color = mix(color, vec3(0.040, 0.052, 0.020), smoothstep(1.25, 0.5, trunk + 0.5 * noise(q * 3.0)));
		float kerb = within(min(beside, SE_PINK_M - beside), 0.16, pixel);
		return vec4(mix(color, vec3(0.170, 0.162, 0.148), kerb), 0.86);
	}
	// Panels of small red stones, a band of granite every five metres.
	vec2 cell = abs(mod(q + vec2(2.6, 0.0), 5.2) - 2.6);
	float band = max(within(2.6 - cell.x, 0.30, pixel), within(2.6 - cell.y, 0.30, pixel));
	vec2 c = q / 0.07;
	c.x += 0.5 * mod(floor(c.y), 2.0);
	float one = mix(hash(floor(c)), 0.5, 1.0 - seen);
	vec3 color = mix(vec3(0.082, 0.049, 0.041), vec3(0.150, 0.097, 0.081), one);
	color = mix(color, vec3(0.118, 0.094, 0.077), smoothstep(0.35, 0.75, noise(floor((q + vec2(2.6, 0.0)) / 5.2) * 1.7)) * 0.7);
	color *= 0.82 + 0.34 * noise(q * 0.45);
	vec2 edge = 0.5 - abs(fract(c) - 0.5);
	float joint = seen * within(min(edge.x, edge.y), 0.10, pixel / 0.07) * (1.0 - band);
	height -= 0.005 * joint;
	float slab = hash(floor(q / vec2(1.3, 1.3)) + 3.0);
	vec3 granite = vec3(0.158, 0.148, 0.133) * (0.86 + 0.26 * slab);
	return vec4(mix(color * (1.0 - 0.5 * joint), granite, band), mix(0.88, 0.72, band));
}
