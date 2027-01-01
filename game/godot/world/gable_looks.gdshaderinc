// Murals that fill the blind wall of a building, painted for the game. `m` is metres
// from the left corner and from the foot of the painting, `size` the wall it has
// (tools/osm-import/src/gables.rs).

const int GABLES = 5;

vec3 gable_ink(float hue, float light) {
	return light * (0.5 + 0.5 * cos(6.283 * (hue + vec3(0.0, 0.33, 0.67))));
}

// 1 inside a shape whose distance is `d`.
float gable_in(float d, float pixel) {
	return 1.0 - smoothstep(-pixel, pixel, d);
}

float gable_oval(vec2 p, vec2 r) {
	return (length(p / r) - 1.0) * min(r.x, r.y);
}

vec2 gable_turn(vec2 p, float a) {
	return vec2(p.x * cos(a) - p.y * sin(a), p.x * sin(a) + p.y * cos(a));
}

// A leaf from the origin up, `long` and `wide`, with its middle vein in y of the answer.
vec2 gable_leaf(vec2 p, float long_m, float wide) {
	float t = clamp(p.y / long_m, 0.0, 1.0);
	float half_m = wide * sin(3.1416 * pow(t, 0.75));
	float d = max(abs(p.x) - half_m, max(-p.y, p.y - long_m));
	float veins = min(abs(p.x), abs(fract((p.y - abs(p.x) * 0.8) / (long_m * 0.14)) - 0.5) * long_m * 0.14 + 0.02);
	return vec2(d, veins);
}

vec3 gable_garden_greens(int i) {
	vec3 found = vec3(0.03, 0.20, 0.13);
	found = i == 1 ? vec3(0.05, 0.34, 0.20) : found;
	found = i == 2 ? vec3(0.02, 0.24, 0.27) : found;
	found = i == 3 ? vec3(0.32, 0.42, 0.10) : found;
	return found;
}

// Leaves in front of a low sun.
vec3 gable_garden(vec2 p, float tall, float pixel) {
	vec3 color = mix(vec3(0.80, 0.24, 0.10), vec3(0.86, 0.46, 0.14), clamp(p.y / tall * 0.5 + 0.5, 0.0, 1.0));
	float ring = length(p - vec2(0.12, tall * 0.42));
	color = mix(color, vec3(0.88, 0.60, 0.20), gable_in(abs(fract(ring * 3.0) - 0.5) / 3.0 - 0.05, pixel) * step(ring, 1.5) * 0.6);
	color = mix(color, vec3(0.90, 0.78, 0.42), gable_in(ring - 0.42, pixel));
	for (int k = 0; k < 11; k++) {
		float f = float(k);
		float foot = -tall - 0.2 + f * 0.11 * tall;
		float side = k % 2 == 0 ? 1.0 : -1.0;
		vec2 q = gable_turn(p - vec2(-side * (0.55 + 0.3 * sin(f * 2.1)), foot), side * (0.35 + 0.35 * sin(f * 1.7 + 1.0)));
		vec2 leaf = gable_leaf(q, 1.25 + 0.35 * sin(f * 3.1), 0.26 + 0.08 * cos(f * 1.3));
		color = mix(color, vec3(0.010, 0.030, 0.030), gable_in(leaf.x - 0.022, pixel));
		vec3 green = gable_garden_greens(k % 4) * (q.x > 0.0 ? 1.0 : 0.75);
		green = mix(green, green * 1.9 + 0.03, gable_in(leaf.y - 0.010, pixel));
		color = mix(color, green, gable_in(leaf.x, pixel));
	}
	return color;
}

vec3 gable_sea_water(int i) {
	vec3 found = vec3(0.02, 0.14, 0.34);
	found = i == 1 ? vec3(0.02, 0.30, 0.44) : found;
	found = i == 2 ? vec3(0.05, 0.46, 0.50) : found;
	found = i == 3 ? vec3(0.42, 0.66, 0.58) : found;
	found = i == 4 ? vec3(0.78, 0.78, 0.66) : found;
	return found;
}

// A night sea, wave over wave, under a moon.
vec3 gable_sea(vec2 p, float tall, float pixel) {
	vec3 color = mix(vec3(0.05, 0.06, 0.22), vec3(0.25, 0.08, 0.30), clamp(0.5 + 0.5 * p.y / tall, 0.0, 1.0));
	vec2 cell = floor(p * 5.0);
	vec2 star = fract(p * 5.0) - 0.5 - 0.3 * (vec2(hash(cell), hash(cell + 3.0)) - 0.5);
	color = mix(color, vec3(0.85, 0.80, 0.60), gable_in(abs(star.x) + abs(star.y) - 0.12, pixel * 5.0) * step(0.72, hash(cell + 9.0)));
	vec2 moon = p - vec2(-0.25, tall * 0.60);
	color = mix(color, vec3(0.88, 0.80, 0.58), gable_in(max(length(moon) - 0.40, 0.33 - length(moon - vec2(0.20, 0.10))), pixel));
	for (int k = 0; k < 9; k++) {
		float f = float(k);
		float crest = tall * 0.22 - f * 0.17 * tall + 0.13 * sin(p.x * (3.4 - f * 0.12) + f * 2.3) + 0.05 * sin(p.x * 9.0 + f);
		float under = p.y - crest;
		color = mix(color, vec3(0.80, 0.80, 0.72), gable_in(under - 0.03, pixel));
		vec3 deep = mix(gable_sea_water(k % 4), gable_sea_water((k + 1) % 4) * 0.6, clamp(-under * 1.4, 0.0, 1.0));
		float comb = abs(fract((under + 0.02 * sin(p.x * 14.0)) / 0.085) - 0.5) * 0.085;
		deep = mix(deep, deep * 1.7, gable_in(comb - 0.010, pixel) * step(-0.32, under));
		color = mix(color, deep, gable_in(under, pixel));
	}
	// A small boat of paper.
	vec2 q = gable_turn(p - vec2(0.38, tall * 0.22 + 0.16), 0.10);
	float hull = max(abs(q.x) - 0.26 - q.y * 0.6, abs(q.y) - 0.07);
	float sail = max(abs(q.x) * 1.3 + q.y - 0.36, 0.07 - q.y);
	color = mix(color, vec3(0.84, 0.82, 0.76), gable_in(sail, pixel));
	return mix(color, vec3(0.86, 0.26, 0.12), gable_in(hull, pixel));
}

// A cat that looks down at the street.
vec3 gable_cat(vec2 p, float tall, float pixel) {
	vec3 color = vec3(0.82, 0.52, 0.10);
	float rays = atan(p.x, p.y - tall * 0.25);
	color = mix(color, vec3(0.80, 0.36, 0.08), gable_in(abs(fract(rays * 12.0 / 6.283) - 0.5) - 0.25, pixel * 2.0));
	vec2 q = p - vec2(0.0, tall * 0.25);
	float body = gable_oval(p - vec2(0.0, -tall * 0.75), vec2(0.74, tall * 0.95));
	float ears = max(abs(abs(q.x) - 0.42) * 1.9 + (q.y - 0.42) * 0.9 - 0.42, 0.2 - q.y);
	float head = min(gable_oval(q, vec2(0.72, 0.60)), ears);
	vec3 fur = vec3(0.030, 0.034, 0.060);
	float coat = min(body, head);
	color = mix(color, vec3(0.80, 0.74, 0.62), gable_in(coat - 0.035, pixel));
	float stripes = abs(fract((p.y + 0.10 * cos(p.x * 5.0)) / 0.34) - 0.5) * 0.34;
	fur = mix(fur, vec3(0.10, 0.12, 0.26), gable_in(stripes - 0.05, pixel) * step(p.y, tall * 0.25 - 0.55));
	color = mix(color, fur, gable_in(coat, pixel));
	float inner = max(abs(abs(q.x) - 0.42) * 2.3 + (q.y - 0.46) * 1.0 - 0.24, 0.36 - q.y);
	color = mix(color, vec3(0.62, 0.16, 0.20), gable_in(inner, pixel));
	vec2 eye = vec2(abs(q.x) - 0.30, q.y - 0.06);
	float lid = gable_oval(gable_turn(eye, 0.25), vec2(0.20, 0.125));
	color = mix(color, vec3(0.30, 0.62, 0.26), gable_in(lid, pixel));
	color = mix(color, vec3(0.74, 0.76, 0.20), gable_in(max(lid + 0.03, length(eye) - 0.09), pixel));
	color = mix(color, vec3(0.005), gable_in(gable_oval(eye, vec2(0.032, 0.105)), pixel));
	color = mix(color, vec3(0.85), gable_in(length(vec2(q.x - 0.34 * sign(q.x), q.y - 0.10)) - 0.022, pixel));
	float nose = max(abs(q.x) * 1.2 + -(q.y + 0.15) - 0.075, q.y + 0.13);
	color = mix(color, vec3(0.72, 0.24, 0.26), gable_in(nose, pixel));
	for (int k = -1; k <= 1; k++) {
		vec2 w = vec2(abs(q.x) - 0.16, q.y + 0.20 - float(k) * 0.05 - (abs(q.x) - 0.16) * float(k) * 0.22);
		color = mix(color, vec3(0.80, 0.78, 0.72), gable_in(max(abs(w.y) - 0.008, max(-w.x, w.x - 0.60)), pixel));
	}
	// Flowers round its feet.
	for (int k = 0; k < 7; k++) {
		float f = float(k);
		vec2 c = p - vec2(-0.9 + 0.3 * f, -tall + 0.24 + 0.16 * sin(f * 2.4));
		float petals = length(c) - 0.13 - 0.045 * cos(atan(c.x, c.y) * 6.0 + f);
		color = mix(color, vec3(0.02, 0.03, 0.05), gable_in(petals - 0.018, pixel));
		color = mix(color, k % 2 == 0 ? vec3(0.76, 0.14, 0.30) : vec3(0.12, 0.42, 0.56), gable_in(petals, pixel));
		color = mix(color, vec3(0.86, 0.68, 0.20), gable_in(length(c) - 0.05, pixel));
	}
	return color;
}

vec3 gable_mosaic_paints(int i) {
	vec3 found = vec3(0.82, 0.20, 0.16);
	found = i == 1 ? vec3(0.86, 0.50, 0.12) : found;
	found = i == 2 ? vec3(0.88, 0.76, 0.34) : found;
	found = i == 3 ? vec3(0.05, 0.40, 0.46) : found;
	found = i == 4 ? vec3(0.05, 0.16, 0.40) : found;
	found = i == 5 ? vec3(0.50, 0.14, 0.42) : found;
	return found;
}

// Triangles of many colours, darker on one side.
vec3 gable_mosaic(vec2 p, float tall, float seed, float pixel) {
	const float SIDE = 0.42;
	vec2 q = vec2(p.x - p.y * 0.57735, p.y * 1.1547) / SIDE;
	vec2 cell = floor(q);
	vec2 f = q - cell;
	float upper = step(1.0, f.x + f.y);
	vec2 id = cell + upper * 0.5;
	float field = sin(id.x * 0.9 + seed) + cos(id.y * 0.7 + id.x * 0.35);
	int pick = int(mod(floor((field + 2.0) * 1.6 + hash(id + seed) * 1.8), 6.0));
	vec3 color = gable_mosaic_paints(pick) * (0.72 + 0.34 * hash(id + 5.0)) * mix(1.0, 0.80, upper);
	vec3 bary = upper > 0.5 ? vec3(1.0 - f.x, 1.0 - f.y, f.x + f.y - 1.0) : vec3(f.x, f.y, 1.0 - f.x - f.y);
	float edge = min(bary.x, min(bary.y, bary.z)) * SIDE;
	return mix(color, vec3(0.86, 0.84, 0.78), gable_in(edge - 0.012, pixel));
}

// A bird with a great beak on a branch.
vec3 gable_bird(vec2 p, float tall, float pixel) {
	vec3 color = mix(vec3(0.06, 0.40, 0.44), vec3(0.42, 0.66, 0.54), clamp(0.5 + 0.5 * p.y / tall, 0.0, 1.0));
	vec2 dots = fract(p * 4.0) - 0.5;
	color = mix(color, color * 1.35, gable_in(length(dots) - 0.16, pixel * 4.0));
	vec2 b = gable_turn(p - vec2(0.0, -tall * 0.52), -0.12);
	float branch = abs(b.y + 0.03 * sin(b.x * 6.0)) - 0.075;
	vec2 q = p - vec2(-0.12, -tall * 0.52 + 0.80);
	float tail = max(abs(gable_turn(q - vec2(-0.24, -0.72), -0.28).x) - 0.13, abs(q.y + 0.95) - 0.55);
	float body = gable_oval(gable_turn(q, 0.30), vec2(0.40, 0.72));
	float head = length(q - vec2(0.12, 0.62)) - 0.33;
	vec3 line = vec3(0.010, 0.014, 0.022);
	color = mix(color, line, gable_in(tail - 0.02, pixel));
	color = mix(color, vec3(0.10, 0.12, 0.30), gable_in(tail, pixel));
	color = mix(color, vec3(0.16, 0.085, 0.045), gable_in(branch, pixel));
	float coat = min(body, head);
	color = mix(color, vec3(0.88, 0.84, 0.74), gable_in(coat - 0.028, pixel));
	color = mix(color, line * 1.6, gable_in(coat, pixel));
	vec2 wing = gable_turn(q - vec2(-0.10, -0.06), 0.34);
	float feather = gable_oval(wing, vec2(0.24, 0.50));
	float rows = abs(fract(wing.y / 0.13 + 0.25 * cos(wing.x * 14.0)) - 0.5) * 0.13;
	color = mix(color, mix(vec3(0.05, 0.10, 0.34), vec3(0.10, 0.44, 0.62), gable_in(rows - 0.018, pixel)), gable_in(feather, pixel));
	float bib = gable_oval(q - vec2(0.22, 0.40), vec2(0.20, 0.27));
	color = mix(color, vec3(0.88, 0.80, 0.52), gable_in(max(bib, coat + 0.02), pixel));
	vec2 k = q - vec2(0.36, 0.66);
	float bend = k.y + 0.55 * k.x * k.x;
	float beak = max(max(abs(bend) - 0.17 * sqrt(clamp(1.0 - k.x / 0.72, 0.0, 1.0)), -k.x), k.x - 0.72);
	color = mix(color, line, gable_in(beak - 0.022, pixel));
	vec3 horn = mix(vec3(0.86, 0.36, 0.06), vec3(0.88, 0.66, 0.12), clamp(k.x * 1.6, 0.0, 1.0));
	horn = mix(horn, line, step(0.56, k.x));
	horn = mix(horn, vec3(0.50, 0.12, 0.04), gable_in(abs(bend + 0.02) - 0.010, pixel));
	color = mix(color, horn, gable_in(beak, pixel));
	vec2 e = q - vec2(0.17, 0.70);
	color = mix(color, vec3(0.10, 0.44, 0.66), gable_in(length(e) - 0.105, pixel));
	color = mix(color, vec3(0.86), gable_in(length(e) - 0.058, pixel));
	color = mix(color, line, gable_in(length(e) - 0.042, pixel));
	for (int n = 0; n < 9; n++) {
		float f = float(n);
		float right = n % 2 == 0 ? 1.0 : -1.0;
		vec2 at_leaf = p - vec2(right * (0.95 - 0.07 * f), n < 4 ? -tall * 0.62 - 0.12 * f : tall * (0.35 + 0.13 * (f - 4.0)));
		vec2 leaf = gable_leaf(gable_turn(at_leaf, right * (1.0 + 0.3 * sin(f * 2.0))), 0.80, 0.17);
		color = mix(color, line, gable_in(leaf.x - 0.018, pixel));
		vec3 green = n % 3 == 0 ? vec3(0.62, 0.16, 0.26) : vec3(0.04, 0.30, 0.16);
		color = mix(color, mix(green, green * 1.8, gable_in(leaf.y - 0.008, pixel)), gable_in(leaf.x, pixel));
	}
	return color;
}

vec3 gable_mural(int which, vec2 m, vec2 size, float seed, float pixel) {
	float half_m = size.x * 0.5;
	float tall = size.y / size.x;
	vec2 p = (m - size * 0.5) / half_m;
	float thin = max(pixel / half_m, 0.0005);
	if (which == 0) {
		return gable_garden(p, tall, thin);
	}
	if (which == 1) {
		return gable_sea(p, tall, thin);
	}
	if (which == 2) {
		return gable_cat(p, tall, thin);
	}
	if (which == 3) {
		return gable_mosaic(p, tall, seed, thin);
	}
	return gable_bird(p, tall, thin);
}
