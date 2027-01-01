// The railways, for trim.gdshader: sleepers on crushed stone or on a slab, rails
// polished by the wheels, and the painted wall that keeps the street out. The
// numbers are those of tools/osm-import/src/tracks.rs. After building_style.gdshaderinc.

/// Middle of a rail from the middle of the track, m.
const float RAIL_AT = 0.835;
const float SLEEPERS_EVERY = 0.6;
/// How long and tall one picture of the wall is, m.
const vec2 MURAL = vec2(24.0, 2.6);

// Crushed granite, rusty from the brakes. `rust` is 1 where trains stop above it.
vec3 track_stones(vec2 p, float rust, float pixel) {
	float seen = 1.0 - smoothstep(0.03, 0.14, pixel);
	float stone = noise(p * 19.0) * 0.6 + noise(p * 41.0 + 7.0) * 0.4;
	float patch = noise(p * 0.35 + 3.0) * 0.6 + noise(p * 1.7) * 0.4;
	vec3 tone = mix(vec3(0.150, 0.138, 0.122), vec3(0.225, 0.205, 0.180), patch);
	tone = mix(tone, vec3(0.135, 0.082, 0.050), rust * (0.35 + 0.4 * patch));
	return tone * mix(1.0, 0.35 + 1.3 * stone, seen);
}

// Between the rails and a little past them. `m` is metres from the middle and along;
// `kind` has 1 on a viaduct and 2 on the metro.
vec3 track_bed(vec2 m, int kind, vec3 at, float pixel) {
	float side = abs(m.x);
	float place = fract(m.y / SLEEPERS_EVERY) - 0.5;
	float number = floor(m.y / SLEEPERS_EVERY);
	bool slab = (kind & 1) == 1;
	vec3 bed = slab ? vec3(0.205, 0.198, 0.184) * (0.75 + 0.45 * noise(at.xz * 0.9)) : track_stones(at.xz, 0.7, pixel);
	float half_wide = slab ? 0.17 : 0.125;
	float seen = 1.0 - smoothstep(0.15, 0.5, pixel);
	float on = within(abs(place) * SLEEPERS_EVERY, half_wide, pixel) * step(side, slab ? 1.20 : 1.32);
	// Concrete under the metro, and one in seven of the trains is still of wood.
	bool wood = (kind & 2) == 0 && !slab && hash(vec2(number, 5.0)) > 0.86;
	vec3 sleeper = wood ? vec3(0.092, 0.066, 0.046) : vec3(0.300, 0.286, 0.258) * (0.8 + 0.35 * hash(vec2(number, 9.0)));
	vec3 tone = mix(bed, sleeper, mix(half_wide * 2.0 / SLEEPERS_EVERY, on, seen));
	// Clips on both sides of the rail, grease and rust under it.
	float near = abs(side - RAIL_AT);
	float clip = within(near, 0.115, pixel) * within(abs(place) * SLEEPERS_EVERY, 0.06, pixel) * seen;
	tone = mix(tone, vec3(0.085, 0.048, 0.030), clip * 0.85);
	tone *= mix(vec3(1.0), vec3(0.62, 0.50, 0.42), 0.7 * (1.0 - smoothstep(0.04, 0.30, near)));
	return tone * mix(1.0, 0.70, 1.0 - smoothstep(0.0, 0.45, side));
}

vec3 mural_paint_paints(int i) {
	vec3 found = vec3(0.560, 0.060, 0.030);
	found = i == 1 ? vec3(0.720, 0.260, 0.012) : found;
	found = i == 2 ? vec3(0.760, 0.520, 0.020) : found;
	found = i == 3 ? vec3(0.030, 0.260, 0.130) : found;
	found = i == 4 ? vec3(0.010, 0.300, 0.330) : found;
	found = i == 5 ? vec3(0.020, 0.080, 0.330) : found;
	found = i == 6 ? vec3(0.190, 0.030, 0.270) : found;
	found = i == 7 ? vec3(0.640, 0.120, 0.260) : found;
	found = i == 8 ? vec3(0.720, 0.680, 0.570) : found;
	found = i == 9 ? vec3(0.020, 0.020, 0.030) : found;
	return found;
}

// One flat colour of the picture, a little worn.
vec3 mural_paint(int number) {
	return mural_paint_paints(number % 10);
}

float mural_ring(vec2 p, float radius, float wide, float pixel) {
	return within(abs(length(p) - radius), wide, pixel);
}

// Eight pictures made of plain shapes. `m` is metres along the wall and up.
vec3 track_mural(int which, vec2 m, float pixel) {
	float along = mod(m.x, MURAL.x);
	float number = floor(m.x / MURAL.x);
	float s = float(which) * 7.0 + number;
	int first = int(hash(vec2(s, 1.0)) * 5.0);
	vec3 a = mural_paint(first);
	vec3 b = mural_paint(first + 3 + int(hash(vec2(s, 2.0)) * 3.0));
	vec3 light = mural_paint(8);
	vec3 dark = mural_paint(9);
	vec2 p = vec2(along, m.y);
	vec3 tone = a;
	if (which == 0) {
		// The sun over towers.
		tone = mix(mural_paint(1), mural_paint(2), smoothstep(0.2, 2.2, p.y));
		vec2 sun = p - vec2(MURAL.x * 0.5, 1.0);
		tone = mix(tone, mural_paint(0), within(length(sun), 1.25, pixel));
		tone = mix(tone, light, mural_ring(sun, 1.45, 0.05, pixel));
		float tower = floor(p.x / 0.85);
		float high = 0.35 + 1.25 * hash(vec2(tower, s));
		float wall = within(p.y, high, pixel) * within(abs(fract(p.x / 0.85) - 0.5) * 0.85, 0.40, pixel);
		vec2 pane = abs(fract(vec2(p.x / 0.17, p.y / 0.22)) - 0.5);
		float lit = step(max(pane.x, pane.y), 0.26) * step(0.55, hash(floor(vec2(p.x / 0.17, p.y / 0.22)) + s));
		tone = mix(tone, mix(dark, mural_paint(2), lit * (1.0 - smoothstep(0.05, 0.2, pixel))), wall);
	} else if (which == 1) {
		// Waves, one colour behind the other.
		tone = light;
		for (int k = 0; k < 6; k++) {
			float f = float(k);
			float crest = 2.35 - f * 0.40 + 0.22 * sin(p.x * (0.9 + 0.13 * f) + f * 2.1 + s);
			tone = mix(tone, mural_paint(first + k), within(p.y, crest, pixel));
			tone = mix(tone, light, within(abs(p.y - crest), 0.022, pixel));
		}
	} else if (which == 2) {
		// Triangles.
		vec2 cell = vec2(p.x / 1.3, p.y / 1.3);
		vec2 id = floor(cell);
		vec2 f = fract(cell);
		float half_ = step(mod(id.x + id.y, 2.0) < 0.5 ? f.x : 1.0 - f.x, f.y);
		tone = mural_paint(int(hash(id + half_ * 17.0 + s) * 9.0));
		float edge = abs((mod(id.x + id.y, 2.0) < 0.5 ? f.x : 1.0 - f.x) - f.y) * 0.92;
		tone = mix(tone, dark, within(edge, 0.025, pixel));
	} else if (which == 3) {
		// Big leaves over a dark ground.
		tone = mural_paint(3) * 0.45;
		for (int k = 0; k < 3; k++) {
			float f = float(k);
			vec2 q = vec2(mod(p.x + f * 0.73, 2.2) - 1.1, p.y - 0.25 - f * 0.45);
			float turn = 0.5 * sin(floor((p.x + f * 0.73) / 2.2) * 2.7 + f);
			q = mat2(vec2(cos(turn), sin(turn)), vec2(-sin(turn), cos(turn))) * q;
			float leaf = within(abs(q.x), 0.62 * sqrt(max(sin(clamp(q.y / 1.7, 0.0, 1.0) * 3.14159), 0.0)), pixel) * step(0.0, q.y) * step(q.y, 1.7);
			vec3 green = k == 1 ? mural_paint(4) : (k == 2 ? mural_paint(2) : mural_paint(3));
			float vein = min(abs(q.x), abs(fract((q.y - abs(q.x) * 0.8) / 0.24) - 0.5) * 0.24);
			tone = mix(tone, mix(green, light, 0.6 * within(vein, 0.012, pixel)), leaf);
		}
	} else if (which == 4) {
		// Rings inside rings.
		vec2 cell = vec2(floor(p.x / 2.4), 0.0);
		vec2 q = vec2(p.x - (cell.x + 0.5) * 2.4, p.y - 1.3);
		float r = length(q);
		tone = mural_paint(int(hash(cell + s) * 8.0));
		for (int k = 5; k > 0; k--) {
			tone = mix(tone, mural_paint(int(hash(cell + s + float(k)) * 9.0)), within(r, float(k) * 0.23, pixel));
		}
	} else if (which == 5) {
		// A face from the side every six metres, and stripes between.
		tone = mix(a, b, step(0.5, fract((p.x + p.y) / 1.1)));
		vec2 q = vec2(mod(p.x, 6.0) - 3.0, p.y - 1.15);
		vec3 face = mix(vec3(0.330, 0.150, 0.075), vec3(0.150, 0.070, 0.036), hash(vec2(floor(p.x / 6.0), s)));
		float head = max(within(length(q * vec2(1.0, 0.82)), 0.92, pixel), within(length(q - vec2(0.88, -0.10)), 0.18, pixel));
		tone = mix(tone, mural_paint(2), within(length(q - vec2(-0.25, 0.45)), 1.22, pixel));
		tone = mix(tone, face, head);
		tone = mix(tone, dark, within(length((q - vec2(-0.45, 0.45)) * vec2(1.0, 0.95)), 0.80, pixel));
		tone = mix(tone, light, within(length((q - vec2(0.52, 0.10)) * vec2(0.6, 1.0)), 0.075, pixel));
		tone = mix(tone, dark, within(length(q - vec2(0.55, 0.10)), 0.045, pixel));
		tone = mix(tone, mural_paint(0), within(length((q - vec2(0.72, -0.48)) * vec2(0.6, 1.0)), 0.07, pixel));
	} else if (which == 6) {
		// Bands that rise and fall in steps, as on old pavements.
		float step_ = abs(mod(floor(p.x / 0.4), 8.0) - 4.0) * 0.16;
		float band = floor((p.y + step_) / 0.36);
		tone = mural_paint(int(hash(vec2(band, s)) * 9.0));
		tone = mix(tone, dark, within(abs(fract((p.y + step_) / 0.36) - 0.5) * 0.36, 0.0, pixel));
	} else {
		// Letters nobody can read, fat and with a shadow.
		tone = mix(light, b, smoothstep(0.0, 2.6, p.y));
		float at = floor(p.x / 1.15);
		vec2 q = vec2(p.x - (at + 0.5) * 1.15, p.y - 1.2 - 0.12 * sin(at * 2.3));
		for (int k = 0; k < 2; k++) {
			vec2 o = k == 0 ? q + vec2(-0.09, 0.10) : q;
			vec2 d = abs(o) - vec2(0.42, 0.72);
			float body = length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - 0.12;
			vec2 hole = o - vec2(0.0, 0.30 * (hash(vec2(at, s)) > 0.5 ? 1.0 : -1.0));
			float gap = max(within(length(hole), 0.17, pixel), within(abs(o.x - 0.30), 0.22, pixel) * within(abs(o.y + 0.05), 0.07, pixel) * step(0.4, hash(vec2(at, s + 4.0))));
			float ink = within(body, 0.0, pixel) * (1.0 - gap);
			tone = mix(tone, k == 0 ? dark : mix(a, light, 0.25 * smoothstep(-0.6, 0.7, o.y)), ink);
			tone = mix(tone, dark, k == 1 ? within(abs(body), 0.030, pixel) : 0.0);
		}
	}
	// Bare concrete below, weather on top.
	tone = mix(tone, vec3(0.205, 0.198, 0.184), 1.0 - smoothstep(0.10, 0.14, m.y));
	// Sun and soot take a little of every colour.
	tone = mix(tone, vec3(0.24, 0.23, 0.21), 0.16);
	return tone * (0.78 + 0.26 * noise(m * vec2(1.3, 2.1) + s)) * mix(1.0, 0.75, smoothstep(0.62, 0.9, noise(vec2(m.x * 3.0, m.y * 0.4))));
}
