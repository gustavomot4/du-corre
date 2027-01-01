// Paintings of the alley of Vila Madalena, made for the game: none is of a wall that
// exists. `m` is metres from the left corner and from the foot of the wall, `size` the
// wall (tools/osm-import/src/street_art.rs). Uses the shapes of gable_looks.gdshaderinc.

const int STREET_ART = 10;

float art_line(vec2 p, vec2 a, vec2 b) {
	vec2 along = b - a;
	return length(p - a - along * clamp(dot(p - a, along) / dot(along, along), 0.0, 1.0));
}

float art_arc(vec2 p, vec2 at, float radius, float from, float to) {
	vec2 q = p - at;
	float middle = 0.5 * (from + to);
	float turn = atan(q.y, q.x) - middle;
	turn -= TAU * round(turn / TAU);
	float reach = 0.5 * (to - from);
	if (abs(turn) < reach) {
		return abs(length(q) - radius);
	}
	float end = middle + sign(turn) * reach;
	return length(q - radius * vec2(cos(end), sin(end)));
}

// Dust of a spray can, and what ran down from it.
vec3 art_worn(vec3 color, vec2 m, float seed) {
	float mist = noise(m * 1.7 + seed * 31.0);
	float grain_fine = noise(m * 23.0 + seed * 17.0);
	return color * (0.86 + 0.16 * mist + 0.10 * (grain_fine - 0.5));
}

// The bones of a letter, 1 tall and as wide, round the origin: A B C D E I L M O P R S V.
float art_letter(int which, vec2 p) {
	const float X = 0.27;
	const float Y = 0.42;
	float left = art_line(p, vec2(-X, -Y), vec2(-X, Y));
	float upper = art_arc(p, vec2(0.02, 0.21), 0.21, -PI * 0.5, PI * 0.5);
	float lower = art_arc(p, vec2(0.02, -0.21), 0.21, -PI * 0.5, PI * 0.5);
	float bars = min(art_line(p, vec2(-X, Y), vec2(0.02, Y)), art_line(p, vec2(-X, 0.0), vec2(0.02, 0.0)));
	float foot = art_line(p, vec2(-X, -Y), vec2(X, -Y));
	float bone = 10.0;
	if (which == 0) {
		bone = min(min(art_line(p, vec2(-X, -Y), vec2(0.0, Y)), art_line(p, vec2(X, -Y), vec2(0.0, Y))), art_line(p, vec2(-0.12, -0.12), vec2(0.12, -0.12)));
	} else if (which == 1) {
		bone = min(min(left, bars), min(min(upper, lower), art_line(p, vec2(-X, -Y), vec2(0.02, -Y))));
	} else if (which == 2) {
		bone = art_arc(p * vec2(1.0, 0.72), vec2(0.03, 0.0), 0.30, PI * 0.28, PI * 1.72);
	} else if (which == 3) {
		bone = min(left, art_arc(p * vec2(1.0, 0.72), vec2(-0.08, 0.0), 0.30, -PI * 0.5, PI * 0.5));
	} else if (which == 4) {
		bone = min(min(left, foot), min(art_line(p, vec2(-X, Y), vec2(X, Y)), art_line(p, vec2(-X, 0.0), vec2(0.16, 0.0))));
	} else if (which == 5) {
		bone = art_line(p, vec2(0.0, -Y), vec2(0.0, Y));
	} else if (which == 6) {
		bone = min(left, foot);
	} else if (which == 7) {
		bone = min(min(left, art_line(p, vec2(X, -Y), vec2(X, Y))), min(art_line(p, vec2(-X, Y), vec2(0.0, -0.05)), art_line(p, vec2(X, Y), vec2(0.0, -0.05))));
	} else if (which == 8) {
		bone = abs(length(p * vec2(1.0, 0.72)) - 0.30);
	} else if (which == 9) {
		bone = min(min(left, bars), upper);
	} else if (which == 10) {
		bone = min(min(min(left, bars), upper), art_line(p, vec2(0.02, 0.0), vec2(X, -Y)));
	} else if (which == 11) {
		bone = min(art_arc(p, vec2(0.0, 0.205), 0.205, PI * 0.15, PI * 1.5), art_arc(p, vec2(0.0, -0.205), 0.205, -PI * 0.85, PI * 0.5));
	} else {
		bone = min(art_line(p, vec2(-X, Y), vec2(0.0, -Y)), art_line(p, vec2(X, Y), vec2(0.0, -Y)));
	}
	return bone;
}

int art_word_words(int i) {
	int found = 2;
	found = i == 1 ? 8 : found;
	found = i == 2 ? 10 : found;
	found = i == 3 ? 10 : found;
	found = i == 4 ? 4 : found;
	found = i == 5 ? 12 : found;
	found = i == 6 ? 5 : found;
	found = i == 7 ? 6 : found;
	found = i == 8 ? 0 : found;
	found = i == 9 ? -1 : found;
	found = i == 10 ? 11 : found;
	found = i == 11 ? 0 : found;
	found = i == 12 ? 7 : found;
	found = i == 13 ? 9 : found;
	found = i == 14 ? 0 : found;
	found = i == 15 ? 1 : found;
	found = i == 16 ? 4 : found;
	found = i == 17 ? 2 : found;
	found = i == 18 ? 8 : found;
	found = i == 19 ? -1 : found;
	return found;
}

// A word in fat letters, with a shadow, over a cloud.
vec3 art_word(vec2 p, float wide, float seed, float pixel) {
	int word = int(seed * 3.99) * 5;
	int count = art_word_words(word + 4) < 0 ? 4 : 5;
	float hue = fract(seed * 7.3);
	vec3 color = mix(gable_ink(hue + 0.45, 0.16), gable_ink(hue + 0.6, 0.30), smoothstep(-1.0, 1.0, p.y));
	// Stripes that burst from behind.
	float rays = fract(atan(p.y + 0.4, p.x) * 9.0 / PI);
	color = mix(color, color * 1.7, gable_in(abs(rays - 0.5) - 0.22, pixel * 3.0));
	float step_m = min(1.12, (2.0 * wide - 0.5) / float(count));
	float tall = 1.35;
	float near = 10.0;
	float dark = 10.0;
	float light = 10.0;
	for (int n = 0; n < count; n++) {
		float k = float(n) - 0.5 * float(count - 1);
		float lean = 0.16 * sin(float(n) * 2.3 + seed * 20.0);
		vec2 at = vec2(k * step_m, 0.09 * sin(float(n) * 1.9 + seed * 9.0));
		int which = art_word_words(word + n);
		vec2 scale = vec2(step_m * 1.18, tall);
		float unit_m = min(scale.x, scale.y);
		vec2 q = gable_turn(p - at, lean) / scale;
		near = min(near, (art_letter(which, q) - 0.155) * unit_m);
		q = gable_turn(p - at - vec2(0.11, -0.11), lean) / scale;
		dark = min(dark, (art_letter(which, q) - 0.165) * unit_m);
		q = gable_turn(p - at + vec2(0.05, -0.06), lean) / scale;
		light = min(light, (art_letter(which, q) - 0.045) * unit_m);
	}
	float cloud = near - 0.20 - 0.05 * sin(p.x * 7.0) * cos(p.y * 6.0);
	color = mix(color, vec3(0.80, 0.80, 0.76), gable_in(cloud, pixel));
	color = mix(color, vec3(0.012, 0.012, 0.020), gable_in(min(dark, near - 0.055), pixel));
	vec3 fill = mix(gable_ink(hue, 0.72), gable_ink(hue + 0.16, 0.86), smoothstep(-0.6, 0.6, p.y + 0.12 * sin(p.x * 5.0)));
	vec2 dots = fract(p * 6.0) - 0.5;
	fill = mix(fill, fill * 0.55, gable_in(length(dots) - 0.30 * smoothstep(0.3, -0.7, p.y), pixel * 6.0));
	color = mix(color, fill, gable_in(near, pixel));
	return mix(color, vec3(0.88), gable_in(max(light, near + 0.09), pixel) * smoothstep(0.02, 0.30, p.y) * 0.8);
}

// Black letters of the street, tall and thin, on white.
vec3 art_tags(vec2 p, float wide, float seed, float pixel) {
	vec3 color = mix(vec3(0.62, 0.62, 0.58), vec3(0.76, 0.75, 0.70), noise(p * 2.0 + seed * 31.0));
	float ink = 10.0;
	for (int row = 0; row < 2; row++) {
		float high = row == 0 ? 0.62 : 0.40;
		vec2 q = p - vec2(0.0, row == 0 ? 0.28 : -0.62);
		float step_m = row == 0 ? 0.46 : 0.30;
		float cell = floor(q.x / step_m);
		vec2 c = vec2((fract(q.x / step_m) - 0.5) * step_m, q.y);
		float a = hash(vec2(cell, seed + float(row)));
		float b = hash(vec2(cell + 7.0, seed * 3.0 + float(row)));
		float w = step_m * 0.36;
		float d = art_line(c, vec2(-w, -high * 0.5), vec2(-w * (0.4 + 0.6 * b), high * 0.5));
		d = min(d, art_line(c, vec2(w, -high * (0.2 + 0.4 * a)), vec2(w * 0.7, high * 0.5)));
		d = min(d, a < 0.5 ? art_line(c, vec2(-w, high * 0.5), vec2(w * 0.7, high * 0.5 - 0.05)) : art_line(c, vec2(-w, 0.0), vec2(w, high * 0.18)));
		d = min(d, b < 0.4 ? art_line(c, vec2(-w, -high * 0.5), vec2(w, -high * 0.36)) : 10.0);
		ink = min(ink, d - (row == 0 ? 0.020 : 0.014) + step(wide - 0.3, abs(cell + 0.5) * step_m) * 10.0);
	}
	float drip = abs(fract(p.x * 3.1) - 0.5) / 3.1 - 0.004;
	float long_m = 0.35 * hash(vec2(floor(p.x * 3.1), seed));
	color = mix(color, vec3(0.05), gable_in(max(drip, max(p.y, -p.y - long_m)), pixel) * step(0.55, long_m * 2.8));
	return mix(color, vec3(0.016, 0.015, 0.018), gable_in(ink, pixel));
}

// Someone with the night city for hair.
vec3 art_city_hair(vec2 p, float wide, float seed, float pixel) {
	vec3 color = mix(vec3(0.84, 0.30, 0.16), vec3(0.88, 0.62, 0.22), smoothstep(-1.0, 0.9, p.y));
	vec2 q = p - vec2(-0.25 * wide * (seed > 0.5 ? 1.0 : -1.0), -0.28);
	color = mix(color, vec3(0.90, 0.80, 0.52), gable_in(length(q - vec2(0.0, 0.35)) - 0.92, pixel));
	// Towers stand round the head, each with its windows.
	float slot = 0.17;
	float cell = floor(q.x / slot);
	float round_m = sqrt(max(0.0, 1.0 - pow((cell + 0.5) * slot / 1.02, 2.0)));
	float top = 0.36 + round_m * (0.52 + 0.30 * hash(vec2(cell, 3.0)));
	float low = -0.10 - 0.55 * round_m;
	float x = (fract(q.x / slot) - 0.5) * slot;
	float tower = max(abs(x) - slot * 0.5, max(q.y - top, low - q.y));
	tower = max(tower, abs(q.x) - 1.02);
	vec3 dusk = mix(vec3(0.05, 0.05, 0.20), vec3(0.16, 0.05, 0.28), hash(vec2(cell, 8.0)));
	vec2 grid = vec2(x / 0.052, q.y / 0.085);
	vec2 pane = abs(fract(grid) - 0.5);
	float lit = step(0.52, hash(floor(grid) + cell * 13.0));
	dusk = mix(dusk, vec3(0.88, 0.68, 0.24), lit * gable_in(max(pane.x - 0.28, pane.y - 0.28), pixel * 14.0) * step(abs(x), slot * 0.42));
	dusk *= 1.0 - 0.6 * gable_in(slot * 0.5 - 0.012 - abs(x), pixel);
	color = mix(color, dusk, gable_in(tower, pixel));
	// Neck, shoulders and face.
	vec3 skin = vec3(0.30, 0.135, 0.075);
	float neck = max(abs(q.x) - 0.17, abs(q.y + 0.62) - 0.30);
	float shoulders = gable_oval(q - vec2(0.0, -1.02), vec2(0.85, 0.34));
	color = mix(color, skin * 0.72, gable_in(neck, pixel));
	color = mix(color, vec3(0.03, 0.34, 0.36), gable_in(shoulders, pixel));
	float weave = abs(fract((abs(q.x) + q.y) * 5.0) - 0.5) / 5.0 - 0.025;
	color = mix(color, vec3(0.86, 0.66, 0.18), gable_in(max(weave, shoulders + 0.04), pixel));
	vec2 f = q - vec2(0.0, -0.08);
	float face = gable_oval(vec2(f.x, f.y + 0.10 * abs(f.x)), vec2(0.36, 0.50));
	color = mix(color, vec3(0.02, 0.012, 0.03), gable_in(face - 0.022, pixel));
	vec3 lightish = mix(skin, skin * 1.9 + vec3(0.05, 0.0, 0.0), smoothstep(-0.05, 0.05, f.x + 0.06 * sin(f.y * 7.0)));
	color = mix(color, lightish, gable_in(face, pixel));
	vec2 eye = vec2(abs(f.x) - 0.155, f.y - 0.05);
	float lid = abs(eye.y + 0.055 - 5.0 * eye.x * eye.x) - 0.014;
	color = mix(color, vec3(0.012), gable_in(max(lid, abs(eye.x) - 0.095), pixel));
	float brow = abs(eye.y - 0.115 + 3.0 * eye.x * eye.x) - 0.013;
	color = mix(color, vec3(0.012), gable_in(max(brow, abs(eye.x) - 0.115), pixel));
	float paint_m = max(abs(abs(f.x) - 0.23 + 0.10 * f.y) - 0.030, abs(f.y + 0.13) - 0.055);
	color = mix(color, vec3(0.88, 0.76, 0.24), gable_in(paint_m, pixel));
	color = mix(color, vec3(0.10, 0.03, 0.02), gable_in(max(abs(abs(f.x) - 0.035 - 0.05 * f.y) - 0.008, abs(f.y + 0.06) - 0.09), pixel));
	float lips = gable_oval(f - vec2(0.0, -0.285), vec2(0.115, 0.050));
	color = mix(color, vec3(0.62, 0.07, 0.12), gable_in(lips, pixel));
	color = mix(color, vec3(0.10, 0.01, 0.02), gable_in(max(abs(f.y + 0.285 + 0.4 * f.x * f.x) - 0.006, abs(f.x) - 0.11), pixel));
	float ring = abs(length(vec2(abs(f.x) - 0.40, f.y + 0.34)) - 0.095) - 0.018;
	return mix(color, vec3(0.88, 0.66, 0.16), gable_in(ring, pixel));
}

// Eight arms, each with a can of spray.
vec3 art_octopus(vec2 p, float wide, float seed, float pixel) {
	vec3 color = mix(vec3(0.02, 0.20, 0.30), vec3(0.04, 0.44, 0.46), smoothstep(-1.0, 1.0, p.y + 0.2 * sin(p.x * 1.3)));
	vec2 b = fract(p * 1.7 + seed) - 0.5;
	color = mix(color, color * 1.8, gable_in(abs(length(b) - 0.16) - 0.02, pixel * 2.0) * step(0.5, hash(floor(p * 1.7 + seed))));
	vec3 line = vec3(0.012, 0.010, 0.030);
	vec3 body = mix(vec3(0.80, 0.14, 0.22), vec3(0.88, 0.42, 0.14), smoothstep(0.7, -0.8, p.y));
	for (int k = 0; k < 8; k++) {
		float side = k < 4 ? -1.0 : 1.0;
		float n = float(k % 4);
		float x = p.x * side;
		float reach = min(wide - 0.25, 0.75 + 0.62 * n);
		float t = clamp(x / reach, 0.0, 1.0);
		float curve = -0.25 - 0.55 * sin(t * PI * 0.55) + 0.62 * t * t * (n * 0.45 - 0.15) + 0.13 * sin(t * 9.0 + n * 2.0 + seed * 6.0);
		float thick = mix(0.155, 0.040, t);
		float d = max(abs(p.y - curve) * 0.82 - thick, max(-x, x - reach));
		color = mix(color, line, gable_in(d - 0.024, pixel));
		color = mix(color, body, gable_in(d, pixel));
		float cup = length(vec2(fract(x / 0.13) - 0.5, (p.y - curve + thick * 0.55) / 0.13)) * 0.13 - 0.034 * (1.0 - 0.5 * t);
		color = mix(color, vec3(0.88, 0.70, 0.54), gable_in(max(cup, d + 0.01), pixel));
		vec2 can = p - vec2(side * reach, -0.25 - 0.55 * sin(PI * 0.55) + 0.62 * (n * 0.45 - 0.15) + 0.13 * sin(9.0 + n * 2.0 + seed * 6.0) + 0.05);
		float tin = max(abs(can.x) - 0.070, abs(can.y) - 0.135);
		float cap = max(abs(can.x) - 0.035, abs(can.y - 0.165) - 0.035);
		color = mix(color, line, gable_in(min(tin, cap) - 0.020, pixel));
		color = mix(color, gable_ink(n * 0.23 + seed + side * 0.1, 0.85), gable_in(tin, pixel));
		color = mix(color, vec3(0.86), gable_in(min(cap, max(tin, abs(can.y) - 0.035)), pixel));
	}
	float head = gable_oval(p - vec2(0.0, 0.26 + 0.05 * abs(p.x)), vec2(0.52, 0.62));
	color = mix(color, line, gable_in(head - 0.026, pixel));
	color = mix(color, mix(body, body * 1.35, gable_in(length(fract(p * 3.4) - 0.5) - 0.24, pixel * 3.0)), gable_in(head, pixel));
	vec2 eye = vec2(abs(p.x) - 0.20, p.y - 0.02);
	color = mix(color, line, gable_in(length(eye) - 0.155, pixel));
	color = mix(color, vec3(0.88, 0.84, 0.60), gable_in(length(eye) - 0.130, pixel));
	return mix(color, line, gable_in(gable_oval(eye - vec2(0.0, -0.02), vec2(0.095, 0.034)), pixel));
}

// A round old car that leaves smoke of every colour.
vec3 art_car(vec2 p, float wide, float seed, float pixel) {
	vec3 color = mix(vec3(0.05, 0.05, 0.12), vec3(0.24, 0.08, 0.32), smoothstep(0.9, -0.7, p.y));
	vec2 cell = floor(p * 4.0);
	color = mix(color, vec3(0.80, 0.78, 0.62), gable_in(length(fract(p * 4.0) - 0.2 - 0.6 * vec2(hash(cell), hash(cell + 5.0))) - 0.05, pixel * 4.0));
	vec3 line = vec3(0.010, 0.010, 0.018);
	vec2 at = vec2(wide - 1.25, -0.42);
	// Rolls of smoke, the oldest the largest.
	for (int k = 9; k >= 0; k--) {
		float f = float(k);
		vec2 c = at + vec2(-0.95 - f * (2.0 * wide - 2.2) / 9.0, -0.10 + 0.045 * f + 0.13 * sin(f * 2.1 + seed * 8.0));
		float r = 0.17 + 0.052 * f;
		float puff = length(p - c) - r - 0.035 * sin(atan(p.y - c.y, p.x - c.x) * 6.0 + f);
		color = mix(color, line, gable_in(puff - 0.022, pixel));
		vec3 paint_c = gable_ink(f * 0.105 + seed, 0.80);
		float rings = abs(fract(length(p - c - vec2(0.05, 0.06)) * 6.0) - 0.5);
		color = mix(color, mix(paint_c, paint_c * 0.62, gable_in(rings - 0.16, pixel * 6.0)), gable_in(puff, pixel));
	}
	color = mix(color, vec3(0.10, 0.10, 0.13), gable_in(p.y + 0.80, pixel));
	color = mix(color, vec3(0.86, 0.70, 0.20), gable_in(max(abs(p.y + 0.90) - 0.020, 0.12 - abs(fract(p.x * 1.6) - 0.5)), pixel));
	vec2 q = p - at;
	float shell = gable_oval(q - vec2(0.0, -0.10), vec2(0.86, 0.60));
	float cabin = gable_oval(q - vec2(-0.06, 0.12), vec2(0.52, 0.52));
	float body = max(min(shell, cabin), -q.y - 0.24);
	vec3 coat = mix(gable_ink(seed + 0.55, 0.70), vec3(0.88), 0.12);
	color = mix(color, line, gable_in(body - 0.026, pixel));
	color = mix(color, coat * (q.y > 0.05 ? 1.1 : 0.85), gable_in(body, pixel));
	float glass = max(gable_oval(q - vec2(-0.06, 0.16), vec2(0.40, 0.37)), 0.14 - q.y);
	color = mix(color, vec3(0.55, 0.76, 0.80), gable_in(max(glass, 0.022 - abs(q.x + 0.04)), pixel));
	color = mix(color, vec3(0.86), gable_in(max(abs(q.y + 0.02) - 0.020, body + 0.02), pixel));
	for (int k = 0; k < 2; k++) {
		vec2 w = q - vec2(k == 0 ? -0.50 : 0.50, -0.26);
		float wheel = length(w);
		color = mix(color, coat * 0.6, gable_in(max(wheel - 0.27, -w.y), pixel));
		color = mix(color, line, gable_in(wheel - 0.205, pixel));
		color = mix(color, vec3(0.84, 0.82, 0.76), gable_in(abs(wheel - 0.135) - 0.022, pixel));
		color = mix(color, vec3(0.60, 0.62, 0.66), gable_in(wheel - 0.070, pixel));
	}
	color = mix(color, vec3(0.90, 0.86, 0.50), gable_in(length(q - vec2(0.76, -0.04)) - 0.075, pixel));
	return color;
}

// An onça that looks out between the leaves.
vec3 art_jaguar(vec2 p, float wide, float seed, float pixel) {
	vec3 color = mix(vec3(0.02, 0.10, 0.09), vec3(0.05, 0.26, 0.17), smoothstep(-1.0, 1.0, p.y));
	vec3 line = vec3(0.010, 0.012, 0.014);
	vec2 q = p - vec2((seed - 0.5) * (wide - 1.0), 0.02);
	float ears = length(vec2(abs(q.x) - 0.50, q.y - 0.56)) - 0.20;
	float head = min(gable_oval(q, vec2(0.74, 0.68)), ears);
	color = mix(color, line, gable_in(head - 0.026, pixel));
	vec3 fur = mix(vec3(0.86, 0.60, 0.20), vec3(0.84, 0.40, 0.10), smoothstep(-0.3, 0.7, q.y));
	// Rosettes, smaller towards the nose.
	vec2 r = vec2(abs(q.x), q.y) * 5.2;
	vec2 id = floor(r);
	vec2 c = fract(r) - 0.5 - 0.22 * (vec2(hash(id), hash(id + 9.0)) - 0.5);
	float spot = abs(length(c) - 0.24) - 0.075 - 0.05 * sin(atan(c.y, c.x) * 3.0 + hash(id) * 6.0);
	float muzzle = gable_oval(q - vec2(0.0, -0.32), vec2(0.36, 0.27));
	fur = mix(fur, line, gable_in(spot, pixel * 5.0) * smoothstep(0.02, 0.12, muzzle));
	fur = mix(fur, vec3(0.88, 0.82, 0.70), gable_in(muzzle, pixel));
	color = mix(color, fur, gable_in(head, pixel));
	color = mix(color, vec3(0.50, 0.16, 0.14), gable_in(ears + 0.09, pixel));
	vec2 eye = vec2(abs(q.x) - 0.30, q.y - 0.12);
	float lid = gable_oval(gable_turn(eye, -0.35), vec2(0.165, 0.088));
	color = mix(color, line, gable_in(lid - 0.030, pixel));
	color = mix(color, vec3(0.30, 0.76, 0.52), gable_in(lid, pixel));
	color = mix(color, line, gable_in(length(eye) - 0.045, pixel));
	float nose = max(abs(q.x) * 0.9 - (q.y + 0.34), q.y + 0.17);
	color = mix(color, vec3(0.62, 0.20, 0.22), gable_in(nose, pixel));
	float mouth = abs(art_arc(vec2(abs(q.x), q.y), vec2(0.12, -0.36), 0.12, PI, TAU)) - 0.013;
	color = mix(color, line, gable_in(mouth, pixel));
	// The leaves in front.
	float slots = 0.34;
	for (int row = 0; row < 3; row++) {
		float f = float(row);
		float shift = f * 0.37 + seed;
		float n = floor(p.x / slots + shift);
		for (int s = -1; s <= 1; s++) {
			float m = n + float(s);
			vec2 foot = vec2((m + 0.5 - shift) * slots, -1.15 + 0.02 * f);
			float tilt = (hash(vec2(m, f)) - 0.5) * 1.1;
			vec2 leaf = gable_leaf(gable_turn(p - foot, tilt), 1.05 - 0.25 * f + 0.2 * hash(vec2(m, f + 4.0)), 0.13);
			color = mix(color, line, gable_in(leaf.x - 0.018, pixel));
			vec3 green = mix(vec3(0.02, 0.32, 0.24), vec3(0.44, 0.56, 0.12), hash(vec2(m, f + 7.0)));
			green = hash(vec2(m, f + 2.0)) > 0.82 ? vec3(0.72, 0.16, 0.34) : green;
			color = mix(color, mix(green, green * 1.8, gable_in(leaf.y - 0.008, pixel)), gable_in(leaf.x, pixel));
		}
	}
	return color;
}

// A whale that swims through the clouds, dressed in patterns.
vec3 art_whale(vec2 p, float wide, float seed, float pixel) {
	vec3 color = mix(vec3(0.88, 0.62, 0.50), vec3(0.30, 0.58, 0.72), smoothstep(-0.9, 0.7, p.y));
	for (int k = 0; k < 4; k++) {
		float f = float(k);
		float crest = -0.55 - 0.16 * f + 0.10 * sin(p.x * 2.6 + f * 1.7 + seed * 5.0) + 0.05 * abs(sin(p.x * 5.0 + f));
		color = mix(color, mix(vec3(0.88, 0.86, 0.82), vec3(0.60, 0.40, 0.52), f / 3.0), gable_in(p.y - crest, pixel));
	}
	vec3 line = vec3(0.010, 0.016, 0.050);
	float reach = min(wide - 0.35, 2.3);
	vec2 q = p - vec2(0.0, 0.10);
	float t = clamp((q.x + reach) / (2.0 * reach), 0.0, 1.0);
	float bend = 0.20 * sin(t * PI) + 0.45 * pow(1.0 - t, 3.0);
	float thick = 0.50 * sqrt(max(0.0, 1.0 - pow(abs(t - 0.72) / (t > 0.72 ? 0.28 : 0.72), 2.2)));
	float body = max(abs(q.y - bend + 0.18) - thick, abs(q.x) - reach);
	vec2 tail = q - vec2(-reach, 0.50);
	float flukes = gable_leaf(gable_turn(tail, 0.9), 0.62, 0.15).x;
	flukes = min(flukes, gable_leaf(gable_turn(tail, -0.5), 0.62, 0.15).x);
	float fin = gable_leaf(gable_turn(q - vec2(reach * 0.36, -0.22), 2.5), 0.66, 0.13).x;
	float whole = min(body, flukes);
	color = mix(color, line, gable_in(whole - 0.026, pixel));
	vec3 blue = mix(vec3(0.05, 0.14, 0.42), vec3(0.06, 0.34, 0.56), smoothstep(-0.4, 0.5, q.y - bend));
	// Bands of triangles, dots and waves along the back.
	float band = floor(q.x * 3.2 + 40.0);
	float x = fract(q.x * 3.2) - 0.5;
	float y = q.y - bend;
	float sort = mod(band, 3.0);
	float mark = sort < 0.5 ? abs(x) * 1.2 + fract(y * 5.0) - 0.8 : (sort < 1.5 ? length(vec2(x, fract(y * 5.0) - 0.5)) - 0.28 : abs(fract(y * 6.0 + 0.3 * sin(x * 12.0)) - 0.5) - 0.18);
	vec3 bright = sort < 0.5 ? vec3(0.88, 0.62, 0.16) : (sort < 1.5 ? vec3(0.84, 0.28, 0.24) : vec3(0.30, 0.72, 0.66));
	blue = mix(blue, bright, gable_in(mark, pixel * 5.0) * step(-0.12, y) * step(abs(x), 0.46));
	color = mix(color, blue, gable_in(whole, pixel));
	float belly = max(body, y + 0.24);
	float folds = abs(fract((y + 0.03 * sin(q.x * 3.0)) * 15.0) - 0.5) - 0.12;
	color = mix(color, mix(vec3(0.86, 0.84, 0.78), vec3(0.36, 0.44, 0.58), gable_in(folds, pixel * 15.0)), gable_in(belly, pixel));
	color = mix(color, line, gable_in(fin - 0.022, pixel));
	color = mix(color, vec3(0.05, 0.22, 0.46), gable_in(fin, pixel));
	vec2 eye = q - vec2(reach * 0.66, bend - 0.30);
	color = mix(color, vec3(0.88), gable_in(length(eye) - 0.055, pixel));
	return mix(color, line, gable_in(length(eye) - 0.036, pixel));
}

// Tiles of quarter rounds, each turned as it likes.
vec3 art_rounds(vec2 p, float seed, float pixel) {
	const float SIDE = 0.5;
	vec2 id = floor(p / SIDE);
	vec2 q = fract(p / SIDE) - 0.5;
	float turn = floor(hash(id + seed) * 4.0) * PI * 0.5;
	q = gable_turn(q, turn) + 0.5;
	float r = length(q);
	float hue = 0.10 * floor(hash(id + seed + 5.0) * 5.0) + seed;
	vec3 ground_c = hash(id + 3.0) > 0.5 ? vec3(0.86, 0.80, 0.66) : vec3(0.04, 0.06, 0.16);
	float thin = pixel / SIDE;
	vec3 color = mix(ground_c, gable_ink(hue, 0.70), gable_in(r - 1.0, thin));
	color = mix(color, gable_ink(hue + 0.35, 0.80), gable_in(r - 0.72, thin));
	color = mix(color, vec3(0.88, 0.84, 0.74), gable_in(r - 0.46, thin));
	return mix(color, vec3(0.03, 0.04, 0.09), gable_in(r - 0.22, thin));
}

// A radio with a face.
vec3 art_radio(vec2 p, float wide, float seed, float pixel) {
	vec3 color = gable_ink(seed + 0.1, 0.62);
	float zig = abs(fract(p.x * 1.1 + 0.32 * abs(fract(p.y * 1.4) - 0.5) + seed) - 0.5) - 0.17;
	color = mix(color, gable_ink(seed + 0.42, 0.72), gable_in(zig, pixel));
	vec3 line = vec3(0.010, 0.010, 0.016);
	float half_w = min(wide - 0.3, 1.45);
	vec2 q = vec2(p.x, p.y + 0.10);
	vec2 d = abs(q) - vec2(half_w, 0.60) + 0.10;
	float box = length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - 0.10;
	float handle = max(abs(max(abs(q.x) - half_w * 0.62, q.y - 0.84)) - 0.045, 0.5 - q.y);
	color = mix(color, line, gable_in(min(box, handle) - 0.030, pixel));
	color = mix(color, vec3(0.70, 0.70, 0.72), gable_in(handle, pixel));
	color = mix(color, mix(vec3(0.86, 0.82, 0.72), vec3(0.66, 0.60, 0.52), smoothstep(0.5, -0.6, q.y)), gable_in(box, pixel));
	vec2 cone = vec2(abs(q.x) - half_w + 0.52, q.y + 0.10);
	float r = length(cone);
	color = mix(color, line, gable_in(r - 0.42, pixel));
	color = mix(color, vec3(0.30, 0.31, 0.36), gable_in(abs(r - 0.36) - 0.022, pixel));
	color = mix(color, gable_ink(seed + 0.8, 0.62), gable_in(r - 0.27, pixel));
	color = mix(color, vec3(0.88), gable_in(length(cone - vec2(0.03, 0.02)) - 0.135, pixel));
	color = mix(color, line, gable_in(length(cone - vec2(0.05, -0.01)) - 0.070, pixel));
	// The tape is its mouth.
	vec2 t = vec2(q.x, q.y + 0.20);
	float tape = max(abs(t.x) - 0.33, abs(t.y) - 0.19);
	color = mix(color, line, gable_in(tape, pixel));
	float teeth = max(abs(fract(t.x / 0.11) - 0.5) * 0.11 - 0.046, abs(abs(t.y) - 0.075) - 0.062);
	color = mix(color, vec3(0.86, 0.84, 0.76), gable_in(max(teeth, tape + 0.03), pixel));
	float keys = max(max(abs(fract(q.x / 0.17) - 0.5) * 0.17 - 0.062, abs(q.y - 0.42) - 0.050), abs(q.x) - half_w + 0.2);
	return mix(color, mod(floor(q.x / 0.17), 3.0) < 0.5 ? vec3(0.80, 0.16, 0.14) : vec3(0.14, 0.15, 0.20), gable_in(keys, pixel));
}

// A hummingbird at the flowers.
vec3 art_flowers(vec2 p, float wide, float seed, float pixel) {
	vec3 color = mix(vec3(0.010, 0.012, 0.030), vec3(0.03, 0.05, 0.11), noise(p + seed * 31.0));
	vec3 line = vec3(0.86, 0.80, 0.62);
	float slot = 1.05;
	float base = floor(p.x / slot + seed);
	for (int s = -1; s <= 1; s++) {
		float n = base + float(s);
		vec2 c = p - vec2((n + 0.5 - seed) * slot, -0.38 + 0.45 * (hash(vec2(n, 2.0)) - 0.5));
		float stem = max(abs(c.x - 0.10 * sin(c.y * 3.0)) - 0.020, c.y);
		color = mix(color, vec3(0.10, 0.44, 0.24), gable_in(stem, pixel));
		vec2 leaf = gable_leaf(gable_turn(c + vec2(0.0, 0.62), n * 1.7), 0.50, 0.12);
		color = mix(color, mix(vec3(0.05, 0.38, 0.28), vec3(0.30, 0.62, 0.34), gable_in(leaf.y - 0.010, pixel)), gable_in(leaf.x, pixel));
		float a = atan(c.y, c.x) + n;
		float petal = length(c) - 0.36 - 0.10 * cos(a * 5.0);
		vec3 red = gable_ink(hash(vec2(n, 5.0)) * 0.22 + 0.88, 0.78);
		color = mix(color, line, gable_in(petal - 0.016, pixel));
		red = mix(red, red * 0.45, gable_in(abs(sin(a * 2.5)) * length(c) - 0.028, pixel));
		color = mix(color, red, gable_in(petal, pixel));
		color = mix(color, vec3(0.88, 0.70, 0.18), gable_in(length(c) - 0.085, pixel));
	}
	vec2 q = p - vec2((fract(seed * 5.0) - 0.5) * wide * 0.8, 0.45);
	float body = gable_oval(gable_turn(q, 0.55), vec2(0.34, 0.125));
	float head = length(q - vec2(-0.29, 0.19)) - 0.115;
	float bill = art_line(q, vec2(-0.36, 0.17), vec2(-0.78, -0.02)) - 0.013;
	float tail = gable_leaf(gable_turn(q - vec2(0.24, -0.16), -2.1), 0.44, 0.055).x;
	vec2 far_wing = gable_leaf(gable_turn(q - vec2(-0.06, 0.08), 0.35), 0.72, 0.13);
	vec2 wing = gable_leaf(gable_turn(q - vec2(-0.02, 0.06), -0.75), 0.78, 0.15);
	float bird = min(min(body, head), min(tail, min(wing.x, far_wing.x)));
	color = mix(color, line, gable_in(min(bird, bill) - 0.018, pixel));
	color = mix(color, vec3(0.10, 0.24, 0.62), gable_in(far_wing.x, pixel));
	vec3 coat = mix(vec3(0.02, 0.44, 0.34), vec3(0.10, 0.66, 0.60), 0.5 + 0.5 * sin((q.x - q.y) * 40.0));
	color = mix(color, coat, gable_in(min(min(body, head), tail), pixel));
	color = mix(color, vec3(0.76, 0.16, 0.42), gable_in(max(head, q.y - 0.16), pixel));
	color = mix(color, mix(vec3(0.20, 0.36, 0.80), vec3(0.62, 0.80, 0.88), gable_in(wing.y - 0.010, pixel)), gable_in(wing.x, pixel));
	color = mix(color, vec3(0.02), gable_in(bill, pixel));
	return mix(color, vec3(0.02), gable_in(length(q - vec2(-0.32, 0.215)) - 0.024, pixel));
}

vec3 street_art(int which, vec2 m, vec2 size, float seed, float pixel) {
	float half_m = size.y * 0.5;
	vec2 p = (m - size * 0.5) / half_m;
	float wide = size.x / size.y;
	float thin = max(pixel / half_m, 0.0008);
	vec3 color;
	if (which == 0) {
		color = art_word(p, wide, seed, thin);
	} else if (which == 1) {
		color = art_city_hair(p, wide, seed, thin);
	} else if (which == 2) {
		color = art_tags(p, wide, seed, thin);
	} else if (which == 3) {
		color = art_octopus(p, wide, seed, thin);
	} else if (which == 4) {
		color = art_car(p, wide, seed, thin);
	} else if (which == 5) {
		color = art_jaguar(p, wide, seed, thin);
	} else if (which == 6) {
		color = art_whale(p, wide, seed, thin);
	} else if (which == 7) {
		color = art_rounds(p, seed, thin);
	} else if (which == 8) {
		color = art_radio(p, wide, seed, thin);
	} else {
		color = art_flowers(p, wide, seed, thin);
	}
	return art_worn(color, m, seed);
}
