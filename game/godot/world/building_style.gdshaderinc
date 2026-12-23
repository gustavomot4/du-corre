// How a building looks, decided from its seed byte exactly as in
// tools/osm-import/src/style.rs: change both together. Shared by the walls and
// by what sticks out of them, so that a balcony has the plaster of its wall.
const int HOUSE = 0;
const int SHOP = 1;
const int APARTMENTS = 2;
const int OFFICE = 3;
const int PUBLIC = 4;
const int INDUSTRIAL = 5;
const int PAINTED = 6;
const int GALLERY = 7;
const int LANDMARK = 8;

/// One name in the picture made by shop_signs.gd: four columns of 68 rows, the last
/// four of them for the tags of the walls.
const vec2 SIGN_CELL = vec2(0.25, 1.0 / 68.0);
const float TAG_HEIGHT = 4.0 / 68.0;

/// Where a name is in that picture; `q` goes from 0 to 1 across and down it.
vec2 sign_place(int index, vec2 q) {
	return (vec2(float(index % 4), float(index / 4)) + q) * SIGN_CELL;
}

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(
		mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
		mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x),
		f.y
	);
}

int family_of(int seed) {
	return seed % 5;
}

int pick(int seed, int n) {
	return (seed / 5) % n;
}

bool has_balcony(int kind, int seed, int column) {
	if (kind != APARTMENTS) {
		return false;
	}
	int family = family_of(seed);
	if (family == 0) {
		return pick(seed, 2) == 0 && column % 3 == 1;
	}
	if (family == 1) {
		return column % 2 == 0;
	}
	if (family == 2) {
		return column % 3 != 2;
	}
	return family == 4 || column % 3 == 1;
}

// Plaster, tile and paint of São Paulo, as reflectance.
vec3 plaster_tone(int index) {
	const vec3 TONES[16] = {
		vec3(0.450, 0.425, 0.370), vec3(0.420, 0.350, 0.235), vec3(0.335, 0.262, 0.180), vec3(0.385, 0.232, 0.155),
		vec3(0.262, 0.112, 0.068), vec3(0.390, 0.258, 0.098), vec3(0.262, 0.330, 0.272), vec3(0.215, 0.280, 0.345),
		vec3(0.262, 0.258, 0.250), vec3(0.390, 0.300, 0.262), vec3(0.165, 0.112, 0.078), vec3(0.350, 0.365, 0.360),
		vec3(0.440, 0.402, 0.305), vec3(0.185, 0.222, 0.170), vec3(0.322, 0.198, 0.165), vec3(0.480, 0.472, 0.445)
	};
	return TONES[index % 16];
}

// The main tone of a building.
vec3 wall_tone(int kind, int seed) {
	if (kind == LANDMARK) {
		// In the order of tools/osm-import/src/landmarks.rs.
		const vec3 FAMOUS[23] = {
			vec3(0.275, 0.265, 0.240), vec3(0.420, 0.405, 0.365), vec3(0.300, 0.135, 0.062), vec3(0.045, 0.047, 0.052),
			vec3(0.270, 0.260, 0.240), vec3(0.225, 0.212, 0.192), vec3(0.460, 0.470, 0.470), vec3(0.300, 0.310, 0.320),
			vec3(0.430, 0.350, 0.225), vec3(0.460, 0.430, 0.375), vec3(0.500, 0.490, 0.460), vec3(0.450, 0.405, 0.310),
			vec3(0.060, 0.062, 0.066), vec3(0.070, 0.115, 0.095), vec3(0.240, 0.240, 0.235), vec3(0.240, 0.240, 0.235),
			vec3(0.300, 0.288, 0.262), vec3(0.430, 0.350, 0.230), vec3(0.500, 0.490, 0.460), vec3(0.430, 0.255, 0.205),
			vec3(0.350, 0.335, 0.305), vec3(0.150, 0.136, 0.120), vec3(0.290, 0.130, 0.075)
		};
		return FAMOUS[seed % 23];
	}
	int family = family_of(seed);
	int n = seed / 5;
	if (kind == APARTMENTS) {
		const int TILES[8] = {15, 7, 6, 12, 8, 9, 10, 11};
		const int TEXTURE[8] = {1, 2, 3, 0, 5, 9, 4, 12};
		const int CLASSIC[4] = {12, 1, 0, 2};
		const int WHITES[4] = {15, 11, 0, 8};
		if (family == 0) {
			return plaster_tone(TILES[n % 8]);
		}
		if (family == 1) {
			return vec3(0.255, 0.245, 0.228);
		}
		if (family == 2) {
			return plaster_tone(TEXTURE[n % 8]);
		}
		return family == 3 ? plaster_tone(CLASSIC[n % 4]) : plaster_tone(WHITES[n % 4]);
	}
	if (kind == OFFICE) {
		const int PANELS[4] = {15, 8, 2, 11};
		if (family == 0) {
			return vec3(0.055, 0.058, 0.062);
		}
		if (family == 3) {
			const vec3 GRANITE[4] = {vec3(0.135, 0.085, 0.066), vec3(0.235, 0.230, 0.225), vec3(0.270, 0.172, 0.145), vec3(0.045, 0.045, 0.050)};
			return GRANITE[n % 4];
		}
		return plaster_tone(PANELS[(n + family) % 4]);
	}
	if (kind == HOUSE) {
		const int HOMES[12] = {0, 1, 3, 5, 6, 7, 9, 12, 15, 14, 2, 4};
		return plaster_tone(HOMES[n % 12]);
	}
	if (kind == PUBLIC) {
		const int CIVIC[6] = {15, 0, 12, 2, 7, 11};
		return plaster_tone(CIVIC[n % 6]);
	}
	if (kind == INDUSTRIAL) {
		const int SHEDS[6] = {8, 0, 2, 15, 4, 7};
		return plaster_tone(SHEDS[n % 6]);
	}
	return plaster_tone(n);
}

// The second tone, of mouldings and bands.
vec3 trim_tone(int kind, int seed) {
	vec3 wall = wall_tone(kind, seed);
	if (kind == LANDMARK) {
		if (seed == 17 || seed == 22) {
			return vec3(0.500, 0.440, 0.330);
		}
		// White stucco on the old ones.
		return seed < 8 || seed > 11 ? wall : (seed == 8 ? vec3(0.44, 0.41, 0.34) : vec3(0.52, 0.51, 0.48));
	}
	if (kind == APARTMENTS && family_of(seed) == 1) {
		return wall;
	}
	float light = dot(wall, vec3(0.333));
	return light > 0.36 ? wall * (pick(seed, 3) == 0 ? 0.55 : 1.06) : mix(wall, vec3(0.46, 0.45, 0.42), 0.75);
}

// How much of a pixel a soft edge covers: 1 inside, 0 beyond `edge`.
float within(float d, float edge, float pixel) {
	return 1.0 - smoothstep(edge - pixel, edge + pixel, d);
}

// Lines on every multiple of `step_m`, which fade before they shimmer.
float lines(float x, float step_m, float width, float pixel) {
	float d = (0.5 - abs(fract(x / step_m) - 0.5)) * step_m;
	return within(d, width, pixel) * clamp(width * 3.0 / pixel, 0.0, 1.0);
}

// Bare materials, as a factor around 1 for a base colour. `p` in metres.
float brick_work(vec2 p, float pixel) {
	vec2 q = p / vec2(0.23, 0.075);
	q.x += 0.5 * mod(floor(q.y), 2.0);
	vec2 edge = (0.5 - abs(fract(q) - 0.5)) * vec2(0.23, 0.075);
	float seen = 1.0 - smoothstep(0.012, 0.06, pixel);
	float mortar = within(min(edge.x, edge.y), 0.006, pixel);
	return (0.80 + 0.4 * mix(0.5, hash(floor(q)), seen)) * (1.0 + 0.45 * mortar * seen);
}

float block_work(vec2 p, float pixel) {
	vec2 q = p / vec2(0.4, 0.2);
	q.x += 0.5 * mod(floor(q.y), 2.0);
	vec2 edge = (0.5 - abs(fract(q) - 0.5)) * vec2(0.4, 0.2);
	float seen = 1.0 - smoothstep(0.02, 0.09, pixel);
	return (0.86 + 0.26 * mix(0.5, hash(floor(q)), seen)) * (1.0 - 0.28 * seen * within(min(edge.x, edge.y), 0.006, pixel));
}

float small_tile(vec2 p, float size, float pixel) {
	float seen = 1.0 - smoothstep(size * 0.15, size * 0.6, pixel);
	vec2 edge = (0.5 - abs(fract(p / size) - 0.5)) * size;
	return (0.90 + 0.2 * mix(0.5, hash(floor(p / size)), seen)) * (1.0 - 0.25 * seen * within(min(edge.x, edge.y), size * 0.06, pixel));
}

float cast_concrete(vec2 p, float pixel) {
	float seen = 1.0 - smoothstep(0.02, 0.10, pixel);
	float boards = 0.92 + 0.16 * mix(0.5, hash(vec2(floor(p.y / 0.15), floor(p.x / 2.4))), seen);
	return boards * (1.0 - 0.18 * lines(p.y, 1.2, 0.01, pixel)) * (0.88 + 0.24 * noise(p * vec2(0.7, 0.4)));
}

// Years of rain: dark streaks that run down and blotches that stay.
float grime(vec2 p, float seed) {
	float streak = noise(vec2(p.x * 2.1 + seed, p.y * 0.10)) * 0.55 + noise(vec2(p.x * 7.0 + seed, p.y * 0.22)) * 0.25;
	return 0.74 + 0.36 * streak + 0.20 * noise(p * 0.21 + seed);
}
