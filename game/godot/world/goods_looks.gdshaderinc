// What the shops put out by their doors, in the order of `Good` in
// tools/osm-import/src/storefront.rs. For trim.gdshader.
const int GOOD_FRUIT = 0;
const int GOOD_SHIRTS = 1;
const int GOOD_STEEL = 2;
const int GOOD_PLASTIC = 3;
const int GOOD_TYRE = 4;
const int GOOD_EASEL = 5;
const int GOOD_FREEZER = 6;
const int GOOD_LANTERN = 7;
const int GOOD_BOXES = 8;
const int GOOD_SPEAKER = 9;
const int GOOD_TOYS = 10;
const int GOOD_ROLLS = 11;
const int GOOD_PLANTS = 12;

vec3 candy_dyes(int i) {
	vec3 found = vec3(0.330, 0.032, 0.026);
	found = i == 1 ? vec3(0.030, 0.085, 0.240) : found;
	found = i == 2 ? vec3(0.420, 0.270, 0.030) : found;
	found = i == 3 ? vec3(0.040, 0.170, 0.075) : found;
	found = i == 4 ? vec3(0.420, 0.410, 0.390) : found;
	found = i == 5 ? vec3(0.035, 0.035, 0.040) : found;
	found = i == 6 ? vec3(0.400, 0.120, 0.160) : found;
	found = i == 7 ? vec3(0.060, 0.210, 0.260) : found;
	found = i == 8 ? vec3(0.380, 0.130, 0.020) : found;
	found = i == 9 ? vec3(0.150, 0.075, 0.190) : found;
	return found;
}

/// A strong colour for whatever is made of plastic or cloth.
vec3 candy(float luck) {
	return candy_dyes(int(fract(luck) * 9.99));
}

vec3 goods_look_fruit(int i) {
	vec3 found = vec3(0.480, 0.185, 0.015);
	found = i == 1 ? vec3(0.330, 0.025, 0.018) : found;
	found = i == 2 ? vec3(0.110, 0.240, 0.030) : found;
	found = i == 3 ? vec3(0.500, 0.360, 0.030) : found;
	found = i == 4 ? vec3(0.060, 0.160, 0.030) : found;
	found = i == 5 ? vec3(0.420, 0.250, 0.110) : found;
	found = i == 6 ? vec3(0.150, 0.020, 0.055) : found;
	found = i == 7 ? vec3(0.480, 0.420, 0.150) : found;
	return found;
}

/// `m` is metres along and above the pavement, or down the slope of a crate; `dice`
/// tells one lot from the next.
vec3 goods_look(int what, int dice, vec2 m, float pixel, float up, inout vec3 glow, inout float shine) {
	float d = float(dice);
	float near = 1.0 - smoothstep(0.02, 0.09, pixel);
	shine = 0.8;
	if (what == GOOD_FRUIT) {
		// Each crate has one kind, heaped: round and light on top.
		float crate = floor(m.x / 0.42);
		vec3 kind = goods_look_fruit(int(hash(vec2(crate, d)) * 7.99));
		vec2 q = m / 0.075;
		q.x += 0.5 * mod(floor(q.y), 2.0);
		float ball = length(fract(q) - 0.5);
		vec3 heap = kind * (0.75 + 0.5 * hash(floor(q) + d)) * mix(1.0, 1.25 - 1.1 * smoothstep(0.2, 0.62, ball), near);
		float rim = max(within(abs(fract(m.x / 0.42) - 0.5) * 0.42 - 0.21, -0.018, pixel), 0.0);
		rim = 1.0 - step(abs(fract(m.x / 0.42) - 0.5) * 0.42, 0.192);
		return mix(heap, vec3(0.255, 0.165, 0.085), rim * near);
	}
	if (what == GOOD_SHIRTS) {
		float each = m.x / 0.12;
		vec3 cloth = candy(hash(vec2(floor(each), d)));
		cloth = mix(cloth, vec3(dot(cloth, vec3(0.333))), 0.45 * hash(vec2(floor(each), d + 3.0)));
		// Not all as long.
		float length_m = 0.88 - 0.42 * hash(vec2(floor(each), d + 7.0));
		if (m.y < 0.88 - length_m) {
			discard;
		}
		return cloth * mix(0.85, 0.55 + 0.75 * sin(3.1416 * fract(each)), near);
	}
	if (what == GOOD_STEEL) {
		shine = 0.55;
		return vec3(0.075, 0.075, 0.078);
	}
	if (what == GOOD_PLASTIC) {
		// Buckets one inside the other.
		shine = 0.4;
		return candy(d * 0.137) * mix(1.0, 0.72 + 0.4 * smoothstep(0.2, 0.5, fract(m.y / 0.11)), near);
	}
	if (what == GOOD_TYRE) {
		if (up > 0.5) {
			return vec3(0.018);
		}
		float groove = abs(fract(m.y / 0.2) - 0.5);
		return vec3(0.026) * mix(1.0, 1.5 - 2.4 * smoothstep(0.34, 0.5, groove), near) * (0.8 + 0.4 * step(0.5, fract(m.x / 0.05 + floor(m.y / 0.2))));
	}
	if (what == GOOD_EASEL) {
		// A blackboard in a frame of wood, with a title, lines and a price.
		vec2 p = vec2(fract(m.x), m.y);
		float ink = 0.0;
		float row = floor(m.y / 0.12);
		float line = step(0.3, fract(m.y / 0.12)) * step(fract(m.y / 0.12), 0.72);
		ink = line * step(1.0, row) * step(row, 6.0) * step(0.42, noise(vec2(m.x * 34.0, row * 7.0 + d)));
		vec3 chalk = row > 5.5 ? vec3(0.480, 0.360, 0.060) : vec3(0.420);
		return mix(mix(vec3(0.020, 0.030, 0.026), chalk, ink * near + ink * 0.25 * (1.0 - near)), vec3(0.200, 0.105, 0.048), step(0.93, m.y) + step(m.y, 0.07));
	}
	if (what == GOOD_FREEZER) {
		// Ice cream: white above, a stripe and a picture in strong colours.
		shine = 0.3;
		if (up > 0.5) {
			glow = vec3(0.70, 0.85, 1.0) * night * 0.25;
			return vec3(0.220, 0.260, 0.280);
		}
		vec3 paint_tone = d < 128.0 ? vec3(0.330, 0.020, 0.030) : vec3(0.020, 0.090, 0.310);
		float wave = 0.40 + 0.07 * sin(m.x * 7.0 + d);
		vec3 tone = mix(paint_tone, vec3(0.480, 0.485, 0.490), smoothstep(wave - pixel, wave + pixel, m.y));
		return mix(tone, vec3(0.500, 0.360, 0.030), within(abs(m.y - wave), 0.018, pixel));
	}
	if (what == GOOD_LANTERN) {
		vec3 paper = d < 200.0 ? vec3(0.420, 0.016, 0.012) : vec3(0.480, 0.300, 0.040);
		float hoop = mix(1.0, 0.7 + 0.5 * step(0.25, fract(m.y / 0.045)), near);
		glow = paper * mix(0.10, 2.2, night) * hoop;
		return paper * hoop;
	}
	if (what == GOOD_BOXES) {
		vec3 board = vec3(0.285, 0.185, 0.100) * (0.82 + 0.3 * hash(vec2(d, floor(m.y / 0.42))));
		float tape = within(abs(fract(m.x / 0.5) - 0.5) * 0.5, 0.03, pixel);
		float mark = step(hash(floor(m / 0.05) + d), 0.4) * step(abs(fract(m.y / 0.42) - 0.4), 0.10) * near;
		return mix(mix(board, vec3(0.360, 0.280, 0.170), tape), vec3(0.060, 0.045, 0.040), mark * 0.6);
	}
	if (what == GOOD_SPEAKER) {
		vec2 q = vec2(fract(m.x / 0.62) - 0.5, fract(m.y / 0.45) - 0.5) * vec2(0.62, 0.45);
		float r = length(q);
		float ring = within(abs(r - 0.17), 0.02, pixel);
		float cone = within(r, 0.16, pixel);
		shine = 0.5;
		vec3 tone = mix(vec3(0.022), vec3(0.085) * (0.4 + r * 4.0), cone);
		glow = candy(d * 0.01 + TIME * 0.12) * ring * mix(0.1, 1.1, night);
		return mix(tone, vec3(0.200), ring);
	}
	if (what == GOOD_TOYS) {
		// Bags with something in them, from a bar.
		vec2 cell = vec2(m.x / 0.21, m.y / 0.26);
		vec2 id = floor(cell);
		vec2 q = (fract(cell) - 0.5) * vec2(0.21, 0.26);
		float size = 0.055 + 0.045 * hash(id + d);
		if (length(q * vec2(1.0, 0.85)) > size || m.y > 0.26 * (1.5 + floor(hash(vec2(id.x, d)) * 2.0))) {
			discard;
		}
		shine = 0.3;
		return candy(hash(id + d + 5.0)) * (1.25 - 5.0 * length(q));
	}
	if (what == GOOD_ROLLS) {
		vec3 cloth = candy(d * 0.093);
		float print = step(0.6, noise(m * 21.0 + d));
		return up > 0.5 ? vec3(0.300, 0.220, 0.130) : mix(cloth, cloth.brg, print * 0.6 * near);
	}
	if (what == GOOD_PLANTS) {
		float leaf = noise(vec2(m.x * 30.0, m.y * 17.0 + d));
		vec3 flower = candy(d * 0.31);
		return mix(mix(vec3(0.020, 0.050, 0.014), vec3(0.075, 0.150, 0.035), leaf), flower, step(0.84, leaf) * step(0.4, fract(d * 0.37)) * near);
	}
	// Sacks: seams, and a stamp in one colour.
	float seam = lines(m.y, 0.17, 0.010, pixel);
	vec3 bag = d < 90.0 ? vec3(0.330, 0.310, 0.265) : (d < 170.0 ? vec3(0.420, 0.330, 0.120) : vec3(0.340, 0.350, 0.360));
	float stamp = step(abs(fract(m.x / 0.55) - 0.5), 0.26) * step(abs(fract(m.y / 0.34) - 0.5), 0.22);
	return mix(bag * (0.85 + 0.3 * noise(m * 9.0 + d)), candy(d * 0.21), stamp * 0.7) * (1.0 - 0.4 * seam);
}
