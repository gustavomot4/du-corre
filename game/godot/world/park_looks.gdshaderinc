// The stone, the concrete and the light of the monuments and pavilions of the Parque
// Ibirapuera, for trim.gdshader. The numbers are those of `Finish` in
// tools/osm-import/src/landmarks/park.rs and of `Landmark`. After
// building_style.gdshaderinc.

const int PARK_FIGURE = 0;
const int PARK_HEWN = 1;
const int PARK_ROUGH = 2;
const int PARK_PLATE = 3;
const int PARK_HULL = 4;
const int PARK_DARK = 5;
const int PARK_SLABS = 6;
const int PARK_TRAVERTINE = 7;
const int PARK_RELIEF = 8;
const int PARK_WALL = 9;
const int PARK_BRONZE = 10;
const int PARK_GREEN = 11;
const int PARK_WHITE = 12;
const int PARK_GRILLE = 13;
const int PARK_STEEL = 14;

const int BANDEIRAS = 23;
const int OBELISCO = 24;

/// Top of the rock of the Bandeiras, m.
const float BANDEIRAS_TOP_M = 2.5;

// The granite of Mauá: beige and grey grains, darker where the rain runs.
vec3 park_granite(vec2 m, vec3 at, float up, float stain, float pixel) {
	vec2 grain = vec2(m.x + at.x * 0.31, m.y + at.z * 0.37);
	float seen = 1.0 - smoothstep(0.012, 0.05, pixel);
	float speck = noise(grain * 55.0) * 0.6 + noise(grain * 23.0) * 0.4;
	vec3 tone = mix(vec3(0.232, 0.208, 0.180), vec3(0.300, 0.268, 0.230), noise(grain * vec2(0.45, 0.6) + 3.0));
	tone *= 1.0 + 0.50 * (mix(0.5, speck, seen) - 0.5);
	// Rain washes what looks up and leaves its dirt under it.
	float shelter = smoothstep(0.1, -0.7, up);
	tone *= mix(1.0, 0.66, shelter);
	tone *= mix(1.0, 0.80, smoothstep(0.55, 0.85, noise(vec2(grain.x * 2.2, m.y * 0.28))) * (1.0 - abs(up)));
	return tone * mix(stain, 1.0, 0.45);
}

// Blocks of this size, in courses that start at `from`; returns how dark their joints
// are, and a number of each in `id`.
float park_blocks(vec2 m, vec2 size, float pixel, out vec2 id) {
	vec2 q = m / size;
	q.x += 0.37 * mod(floor(q.y), 2.0) + 0.21 * hash(vec2(floor(q.y), 3.0));
	id = floor(q);
	vec2 edge = (0.5 - abs(fract(q) - 0.5)) * size;
	return within(min(edge.x, edge.y), 0.011, pixel) * clamp(0.03 / pixel, 0.0, 1.0);
}

// Travertine: long pores that lie flat, in slabs, and grey where the rain stays.
vec3 park_travertine(vec2 m, vec2 slab, float warm, float stain, float pixel, out float joint) {
	vec2 id;
	joint = park_blocks(m, slab, pixel, id);
	float seen = 1.0 - smoothstep(0.02, 0.09, pixel);
	float layer = noise(vec2(m.x * 1.3 + id.y * 5.0, m.y * 17.0 + id.x));
	float pores = smoothstep(0.62, 0.86, noise(vec2(m.x * 7.0, m.y * 46.0)));
	vec3 tone = mix(vec3(0.238, 0.212, 0.180), vec3(0.262, 0.215, 0.166), warm);
	tone *= 0.86 + 0.30 * mix(0.5, layer, seen);
	tone *= 1.0 - 0.34 * pores * seen;
	tone *= 0.90 + 0.20 * hash(id + 5.0);
	tone *= mix(1.0, 0.74, smoothstep(0.45, 0.85, noise(vec2(m.x * 1.1 + 7.0, m.y * 0.09))));
	return tone * mix(stain, 1.0, 0.5) * (1.0 - 0.45 * joint);
}

vec3 park_skin(int finish, vec2 m, vec3 at, vec3 out_dir, float stain, float pixel, out float shine, out float metal, out float sunk) {
	shine = 0.9;
	metal = 0.0;
	sunk = 0.0;
	float up = out_dir.y;
	vec2 id;
	if (finish == PARK_PLATE) {
		shine = 0.16;
		return vec3(0.115, 0.110, 0.105) * (0.75 + 0.5 * noise(m * 38.0));
	}
	if (finish == PARK_DARK) {
		shine = 0.6;
		return vec3(0.105, 0.092, 0.078) * (0.7 + 0.6 * noise(m * 9.0));
	}
	if (finish == PARK_TRAVERTINE || finish == PARK_WALL || finish == PARK_RELIEF) {
		float joint;
		vec2 slab = finish == PARK_WALL ? vec2(1.95, 0.62) : vec2(1.55, 0.52);
		vec3 own = park_travertine(m, slab, finish == PARK_WALL ? 1.0 : 0.25, stain, pixel, joint);
		sunk = finish == PARK_RELIEF ? 0.0 : 0.010 * joint;
		return own * (finish == PARK_RELIEF ? mix(0.62, 0.95, smoothstep(-0.7, 0.3, up)) : 1.0);
	}
	if (finish == PARK_BRONZE) {
		shine = 0.42;
		metal = 0.3;
		return mix(vec3(0.030, 0.029, 0.026), vec3(0.060, 0.085, 0.070), smoothstep(0.4, 0.9, noise(m * 4.0)) * 0.6);
	}
	if (finish == PARK_STEEL) {
		shine = 0.45;
		metal = 0.4;
		return vec3(0.230, 0.235, 0.240) * (0.85 + 0.25 * stain);
	}
	if (finish == PARK_GREEN) {
		shine = 0.45;
		return vec3(0.012, 0.150, 0.060) * (0.85 + 0.25 * stain);
	}
	if (finish == PARK_WHITE) {
		// Lime over concrete, and what the rain leaves on it.
		vec3 lime = vec3(0.560, 0.555, 0.530) * mix(stain, 1.0, 0.35);
		return lime * mix(1.0, 0.72, smoothstep(0.55, 0.9, noise(vec2(m.x * 1.6, m.y * 0.35 + at.z * 0.2))) * (1.0 - abs(up)));
	}
	if (finish == PARK_GRILLE) {
		shine = 0.6;
		float bar = max(lines(m.x, 0.16, 0.012, pixel), lines(m.y, 0.16, 0.012, pixel));
		return mix(vec3(0.008), vec3(0.045), bar);
	}
	vec3 tone = park_granite(m, at, up, stain, pixel);
	if (finish == PARK_SLABS) {
		// Laid flat, with grass coming up between them here and there.
		float joint = park_blocks(m, vec2(1.6, 0.8), pixel, id);
		sunk = 0.010 * joint;
		vec3 gap = mix(vec3(0.10, 0.085, 0.065), vec3(0.060, 0.095, 0.030), step(0.55, noise(m * 0.7)));
		return mix(tone * (0.92 + 0.22 * hash(id)), gap, joint * 0.8);
	}
	if (finish == PARK_FIGURE) {
		// He set the figures from blocks, and the joints cross them.
		vec2 q = vec2(m.x + 0.12 * sin(m.y * 2.3), m.y + 0.10 * sin(m.x * 1.9 + at.z));
		float joint = lines(q.y - 0.35, 1.42, 0.010, pixel) * step(0.4, noise(floor(q / 1.42) * 3.7));
		return tone * (1.0 - 0.50 * joint);
	}
	if (finish == PARK_HULL) {
		float joint = park_blocks(vec2(m.x, m.y - BANDEIRAS_TOP_M).yx, vec2(1.08, 1.32), pixel, id);
		sunk = 0.012 * joint;
		return tone * (0.92 + 0.16 * hash(id)) * (1.0 - 0.55 * joint);
	}
	if (finish == PARK_ROUGH) {
		float joint = park_blocks(m + vec2(0.0, 0.02), vec2(1.95, 1.08), pixel, id);
		float chipped = noise(m * 5.5 + id * 7.0) * 0.6 + noise(m * 14.0) * 0.4;
		sunk = 0.030 * joint + 0.050 * chipped;
		return tone * (0.80 + 0.34 * mix(0.5, chipped, 1.0 - smoothstep(0.03, 0.15, pixel))) * (0.88 + 0.24 * hash(id)) * (1.0 - 0.6 * joint);
	}
	float joint = park_blocks(m + vec2(0.4, -0.07), vec2(1.75, 0.98), pixel, id);
	sunk = 0.014 * joint + 0.006 * noise(m * 12.0);
	return tone * vec3(1.05, 0.99, 0.95) * (0.93 + 0.18 * hash(id)) * (1.0 - 0.5 * joint);
}

// What the floodlights at their feet give them at night.
vec3 park_lamps(int seed, float height, float up) {
	float facing = clamp(0.80 - up, 0.05, 1.2);
	if (seed == OBELISCO) {
		// White, from the ground up to the point.
		return vec3(1.0, 0.90, 0.72) * 1.1 * (exp(-max(height, 0.0) / 34.0) + 0.05) * facing;
	}
	return vec3(1.0, 0.74, 0.42) * 1.5 * exp(-max(height, 0.0) / 6.0) * facing;
}
