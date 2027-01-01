// The walls of the Edifício Copan. For facade.gdshader only, after
// landmark_looks.gdshaderinc, which has the glass.

// The mosaic lies on what sticks out, in trim.gdshader. Here there is render.
Coat copan_coat(int look) {
	if (look == COPAN_GABLE || look == COPAN_LIFTS || look == COPAN_RIBBON || look == COPAN_LANDING || look == COPAN_ATTIC) {
		return rendered(vec3(0.400, 0.378, 0.328), false, 0.0);
	}
	return coat_of(GRAIN_NONE, vec3(0.44, 0.425, 0.385));
}

vec3 copan_cloth_cloths(int i) {
	vec3 found = vec3(0.38, 0.37, 0.34);
	found = i == 1 ? vec3(0.34, 0.30, 0.23) : found;
	found = i == 2 ? vec3(0.31, 0.32, 0.32) : found;
	found = i == 3 ? vec3(0.40, 0.39, 0.36) : found;
	found = i == 4 ? vec3(0.29, 0.26, 0.21) : found;
	found = i == 5 ? vec3(0.22, 0.12, 0.085) : found;
	found = i == 6 ? vec3(0.11, 0.15, 0.19) : found;
	found = i == 7 ? vec3(0.27, 0.21, 0.09) : found;
	return found;
}

// Curtains, each household its own: colour, and how much of the pane in `a`.
vec4 copan_cloth(vec2 q, vec2 size, vec2 room, bool bright) {
	float drawn = hash(room + 31.0);
	float kind = hash(room + 57.0);
	// One in five likes a strong colour; behind the sunshades, hardly anyone.
	int pick_one = kind < (bright ? 0.80 : 0.94) ? int(kind * 6.2) : 5 + int(fract(kind * 97.0) * 2.99);
	vec3 cloth = copan_cloth_cloths(pick_one) * (0.82 + 0.18 * sin(q.x * 40.0 + drawn * 20.0));
	float side = drawn < 0.3 ? 1.0 : step(size.x * (0.35 + 0.6 * fract(drawn * 5.0)), fract(drawn * 9.0) < 0.5 ? q.x : size.x - q.x);
	// Blinds stop where someone let go of the string.
	side *= step(size.y * 0.75 * step(0.6, fract(drawn * 3.0)) * fract(drawn * 13.0), q.y);
	return vec4(cloth, side * step(drawn, 0.82));
}

// `m` is metres along the wall and above the street, `deep` how far the wall came
// forward: what is left of the sunshades and of the grid in front of the glass.
Wall copan_wall(int look, vec2 m, float bay, float deep, vec3 ray, vec3 outside, vec3 along, vec2 aa, float stain, vec3 skin, inout Relief relief) {
	float pixel = max(aa.x, aa.y);
	vec3 r = vec3(dot(ray, along), ray.y, max(dot(ray, -outside), 0.06));
	vec2 slope = r.xy / r.z;
	Wall w;
	w.tone = skin * stain;
	w.shine = 0.86;
	w.metal = 0.0;
	w.glow = vec3(0.0);

	if (look == COPAN_SPIRAL) {
		// A turn a floor: the steps, the rail over them and the dark in between.
		float turn = fract((m.y - COPAN_FOOT) / COPAN_STOREY + m.x / 12.3);
		float steps = within(abs(turn - 0.06), 0.06, pixel / COPAN_STOREY);
		float rail = within(abs(turn - 0.27), 0.15, pixel / COPAN_STOREY);
		float core = smoothstep(0.90, 0.97, dot(-ray, outside) / max(length(ray.xz), 0.05));
		vec3 inside = mix(vec3(0.10, 0.095, 0.085), vec3(0.33, 0.32, 0.29), core);
		w.tone = mix(mix(inside, vec3(0.40), rail * 0.45), vec3(0.46, 0.445, 0.41), steps) * (0.8 + 0.25 * stain);
		return w;
	}

	// What stands in front, met by the look on its way to the glass.
	float level = floor((m.y - COPAN_FOOT) / COPAN_STOREY);
	bool front = look == COPAN_FRONT;
	bool grid = look == COPAN_KITCHENS || look == COPAN_SERVICE;
	bool above = m.y > (front ? COPAN_FOOT - 0.2 : COPAN_FOOT - 0.17);
	float face = 0.0;
	float shade = 0.0;
	float post = 0.0;
	float reach = deep;
	vec3 shelf_tone = vec3(0.0);
	if (deep > 0.0 && above) {
		bool bare = front && (level == COPAN_BARE_LOW || level == COPAN_BARE_HIGH);
		float step_m = front && !bare ? COPAN_SHADE : COPAN_STOREY;
		float thick = front ? 0.13 : 0.17;
		float t = mod(m.y - COPAN_FOOT, step_m);
		float gap = step_m - thick;
		// Smaller than a pixel, their share of it.
		float soft = smoothstep(0.10, 0.34, pixel);
		face = mix(smoothstep(gap - pixel * 0.5, gap + pixel * 0.5, t), thick / step_m, soft);
		float up = slope.y > 0.0 ? max(gap - t, 0.0) / max(slope.y, 0.001) : t / max(-slope.y, 0.001);
		float hidden = clamp(abs(slope.y) * deep / gap, 0.0, 1.0);
		shade = mix(step(up, deep), hidden, soft);
		reach = min(reach, mix(up, deep, soft));
		// The upright fins, a hand behind the edge of the sunshades.
		float wide = front ? 0.14 : 0.10;
		float behind = front ? min(0.14, deep) : 0.0;
		float x = mod(m.x + slope.x * behind + wide * 0.5, bay);
		float side = slope.x > 0.0 ? bay - x : x - wide;
		float across = behind + max(side, 0.0) / max(abs(slope.x), 0.001);
		float soft_x = smoothstep(0.3, 1.1, pixel);
		post = mix(max(step(x, wide), step(across, min(reach, deep))), clamp((wide + abs(slope.x) * (deep - behind)) / bay, 0.0, 1.0) * (1.0 - shade), soft_x);
		// Concrete below, dirty with half a century of cars; white mosaic above.
		// The sun that falls on the wall never gets under there.
		vec3 under = vec3(0.400, 0.345, 0.250) * (0.72 + 0.4 * stain) * mix(0.42, 0.85, night);
		vec3 over = vec3(0.42, 0.405, 0.365) * (0.75 + 0.3 * stain);
		shelf_tone = slope.y > 0.0 ? under * mix(1.0, 0.62, clamp(up / deep, 0.0, 1.0) * (1.0 - soft)) : over;
	}

	vec2 on = m + slope * min(reach, deep);
	level = floor((on.y - COPAN_FOOT) / COPAN_STOREY);
	float y = on.y - COPAN_FOOT - level * COPAN_STOREY;
	vec2 q = vec2(mod(on.x, bay), y);
	vec2 size = vec2(bay, COPAN_STOREY - 0.25);
	vec2 room = vec2(floor(on.x / bay) + float(look) * 40.0, level);
	float glazed = 0.0;
	float frame = 0.0;
	float depth = 0.0;
	float share = COPAN_FRONT_SHARE;
	float milk = 0.0;
	bool cloths = true;
	vec3 frames = vec3(0.30, 0.30, 0.285);
	vec3 solid = w.tone;
	float blur = smoothstep(0.3, 1.0, pixel / bay * 2.0);

	if (front) {
		// Glass from slab to slab: a fixed sill, sashes that slide, and over them
		// ones that tilt.
		glazed = 1.0 - max(step(y, 0.06), step(COPAN_STOREY - 0.19, y));
		float sash = bay * 0.25;
		frame = max(lines(on.x, sash, 0.024, pixel), max(within(abs(y - COPAN_SHADE), 0.035, pixel), within(abs(y - 2.0 * COPAN_SHADE), 0.030, pixel)));
		milk = step(y, COPAN_SHADE) * step(hash(vec2(floor(on.x / (bay * 3.0)), level) + 3.0), 0.45);
	} else if (look == COPAN_KITCHENS) {
		glazed = above ? 1.0 - step(COPAN_STOREY - 0.17, y) : 0.0;
		vec2 pane = vec2(bay / 6.0, (COPAN_STOREY - 0.17) / 4.0);
		frame = max(lines(on.x, pane.x, 0.022, pixel), lines(y, pane.y, 0.024, pixel));
		milk = step(y, pane.y);
		share = 0.42;
	} else if (look == COPAN_SERVICE) {
		// Hollow blocks where clothes dry, and beside them a small window.
		float kind = hash(vec2(floor(on.x / bay), 5.0));
		float half_way = bay * (kind < 0.5 ? 0.55 : 0.45);
		bool blocks = kind < 0.5 ? q.x < half_way : q.x > half_way;
		float opening = above ? box(q, vec2(-1.0, 1.05), vec2(bay + 1.0, COPAN_STOREY - 0.30), aa) : 0.0;
		vec2 low = vec2(kind < 0.5 ? half_way + 0.12 : 0.16, 1.45);
		vec2 high = vec2(kind < 0.5 ? bay - 0.16 : half_way - 0.12, 2.55);
		glazed = blocks ? 0.0 : box(q, low, high, aa) * step(0.5, float(above));
		frame = within(abs(q.x - (low.x + high.x) * 0.5), 0.02, pixel);
		vec2 hole = abs(fract(q / 0.14) - 0.5) * 0.14;
		float open = within(max(hole.x, hole.y), 0.052, pixel);
		open = mix(open, 0.55, smoothstep(0.02, 0.08, pixel)) * opening * float(blocks);
		solid = mix(vec3(0.35, 0.335, 0.295), vec3(0.030, 0.028, 0.026), open) * (0.8 + 0.25 * stain);
		cloths = false;
		share = 0.30;
	} else if (look == COPAN_RIBBON) {
		float inside = above ? 1.0 : 0.0;
		vec2 low = vec2(0.28, 1.05);
		vec2 high = vec2(bay - 0.28, 2.45);
		depth = 0.16;
		glazed = box(q, low, high, aa) * inside;
		frame = max(within(abs(q.x - bay * 0.5), 0.022, pixel), within(abs(y - 2.05), 0.02, pixel));
	} else if (look == COPAN_LANDING) {
		// The way out to the stairs, always open and always dark.
		float inside = above ? 1.0 : 0.0;
		float door = box(q, vec2(bay * 0.5 - 0.62, 0.0), vec2(bay * 0.5 + 0.62, 2.35), aa) * inside;
		solid = mix(w.tone, vec3(0.035, 0.032, 0.029), door);
		w.glow = vec3(1.0, 0.86, 0.62) * door * night * 0.30 * step(hash(room + 2.0), 0.8);
	} else if (look == COPAN_LIFTS) {
		float slit = box(vec2(mod(m.x, 2.1), y), vec2(0.55, 2.55), vec2(1.55, 2.80), aa) * step(COPAN_FOOT, m.y) * step(m.y, COPAN_TOP);
		solid = mix(w.tone, vec3(0.03), slit);
	} else if (look == COPAN_GABLE) {
		// The slabs show through the render, darker with damp.
		solid = w.tone * (1.0 - 0.10 * lines(m.y - COPAN_FOOT, COPAN_STOREY, 0.09, pixel));
	} else {
		// Terrace, mezzanine and the floor on the roof.
		bool terrace = look == COPAN_TERRACE;
		bool attic = look == COPAN_ATTIC;
		float foot = terrace ? 8.2 : (attic ? COPAN_TOP : 4.0);
		float tall = terrace ? 3.0 : (attic ? 3.1 : 3.8);
		y = m.y - foot;
		q = vec2(mod(m.x, bay), y);
		size = vec2(bay, tall);
		room = vec2(floor(m.x / (bay * 2.0)), float(look) + 90.0);
		float panel = hash(vec2(floor(m.x / bay), float(look)));
		glazed = attic ? box(q, vec2(0.3, 0.9), vec2(bay - 0.3, 2.3), aa) : step(0.12, y) * step(y, tall - 0.25) * step(terrace ? 0.30 : 0.0, panel);
		frame = max(lines(m.x, bay * 0.5, 0.03, pixel), within(abs(y - 2.15), 0.03, pixel));
		frames = terrace ? vec3(0.090, 0.055, 0.034) : vec3(0.250, 0.250, 0.240);
		if (!attic) {
			solid = vec3(0.090, 0.052, 0.030) * (0.7 + 0.5 * noise(vec2(m.x * 22.0, m.y * 1.6)));
			solid = mix(solid, vec3(0.42, 0.40, 0.355) * stain, step(tall - 0.25, y));
		}
		cloths = attic;
		share = attic ? 0.2 : 0.85;
	}

	if (depth > 0.0) {
		vec2 inner = q + slope * depth;
		float cheek = glazed * (1.0 - box(inner, vec2(0.28, 1.05), vec2(bay - 0.28, 2.45), aa));
		solid = mix(solid, solid * 0.55, cheek);
		glazed *= 1.0 - cheek * step(0.001, glazed);
	}
	float lit = night * copan_home(room, share);
	vec3 lamp = copan_lamp(room);
	Wall glass = pane_of(ray, outside, q, size, room, m.y, vec3(0.2), 0.0, lit, lamp, false, blur);
	vec4 cloth = cloths ? copan_cloth(q, size, room, look == COPAN_KITCHENS) : vec4(0.0);
	cloth = mix(cloth, vec4(0.34, 0.325, 0.29, 0.42), smoothstep(0.06, 0.30, pixel) * 0.75);
	glass.tone = mix(glass.tone, cloth.rgb * 0.62 + glass.tone * 0.5, cloth.a);
	glass.glow *= mix(vec3(1.0), 0.35 + cloth.rgb * 1.6, cloth.a);
	glass.tone = mix(glass.tone, vec3(0.20, 0.205, 0.195), milk * 0.7);
	glass.glow *= 1.0 - 0.5 * milk;
	frame = mix(frame, 0.10, blur);
	w.tone = mix(solid, mix(glass.tone, frames, frame), glazed);
	w.shine = mix(0.86, mix(0.10, 0.5, frame), glazed);
	w.glow = mix(w.glow, glass.glow * (1.0 - frame), glazed);
	relief.lean *= 1.0 - glazed;
	if (deep > 0.0 && above) {
		vec3 fin = (front ? vec3(0.235, 0.225, 0.200) : vec3(0.085, 0.083, 0.080)) * (0.75 + 0.35 * stain);
		vec3 edge = vec3(0.47, 0.455, 0.415) * (0.72 + 0.34 * stain);
		// Deep between two sunshades there is little sky.
		w.tone *= mix(1.0, 0.75, clamp(deep, 0.0, 1.0));
		w.tone = mix(w.tone, fin, post);
		w.glow *= 1.0 - post;
		w.tone = mix(w.tone, shelf_tone, shade);
		// The rooms light the shelf over their own window.
		w.glow = mix(w.glow, w.glow * 0.25 + shelf_tone * lamp * lit * 0.8, shade);
		w.tone = mix(w.tone, edge, face);
		w.glow *= 1.0 - face;
		w.shine = mix(w.shine, 0.7, max(max(shade, post), face));
	}
	return w;
}
