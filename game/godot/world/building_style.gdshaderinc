// How a building looks, decided from its seed byte exactly as in
// tools/osm-import/src/style.rs: change both together. Shared by the walls and
// by what sticks out of them, so that a balcony has the plaster of its wall.
#include "res://world/neighbour_tones.gdshaderinc"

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

vec3 plaster_tone_tones(int i) {
	vec3 found = vec3(0.450, 0.425, 0.370);
	found = i == 1 ? vec3(0.420, 0.350, 0.235) : found;
	found = i == 2 ? vec3(0.335, 0.262, 0.180) : found;
	found = i == 3 ? vec3(0.385, 0.232, 0.155) : found;
	found = i == 4 ? vec3(0.262, 0.112, 0.068) : found;
	found = i == 5 ? vec3(0.390, 0.258, 0.098) : found;
	found = i == 6 ? vec3(0.262, 0.330, 0.272) : found;
	found = i == 7 ? vec3(0.215, 0.280, 0.345) : found;
	found = i == 8 ? vec3(0.262, 0.258, 0.250) : found;
	found = i == 9 ? vec3(0.390, 0.300, 0.262) : found;
	found = i == 10 ? vec3(0.165, 0.112, 0.078) : found;
	found = i == 11 ? vec3(0.350, 0.365, 0.360) : found;
	found = i == 12 ? vec3(0.440, 0.402, 0.305) : found;
	found = i == 13 ? vec3(0.185, 0.222, 0.170) : found;
	found = i == 14 ? vec3(0.322, 0.198, 0.165) : found;
	found = i == 15 ? vec3(0.480, 0.472, 0.445) : found;
	return found;
}

// Plaster, tile and paint of São Paulo, as reflectance.
vec3 plaster_tone(int index) {
	return plaster_tone_tones(index % 16);
}

#include "res://world/typology_style.gdshaderinc"

vec3 wall_tone_of_the_avenue(int i) {
	vec3 found = vec3(0.270, 0.260, 0.240);
	found = i == 1 ? vec3(0.030, 0.031, 0.034) : found;
	found = i == 2 ? vec3(0.092, 0.094, 0.098) : found;
	found = i == 3 ? vec3(0.030, 0.031, 0.034) : found;
	return found;
}

vec3 wall_tone_famous(int i) {
	vec3 found = vec3(0.275, 0.265, 0.240);
	found = i == 1 ? vec3(0.420, 0.405, 0.365) : found;
	found = i == 2 ? vec3(0.300, 0.135, 0.062) : found;
	found = i == 3 ? vec3(0.045, 0.047, 0.052) : found;
	found = i == 4 ? vec3(0.270, 0.260, 0.240) : found;
	found = i == 5 ? vec3(0.225, 0.212, 0.192) : found;
	found = i == 6 ? vec3(0.460, 0.470, 0.470) : found;
	found = i == 7 ? vec3(0.300, 0.310, 0.320) : found;
	found = i == 8 ? vec3(0.430, 0.350, 0.225) : found;
	found = i == 9 ? vec3(0.460, 0.430, 0.375) : found;
	found = i == 10 ? vec3(0.500, 0.490, 0.460) : found;
	found = i == 11 ? vec3(0.450, 0.405, 0.310) : found;
	found = i == 12 ? vec3(0.060, 0.062, 0.066) : found;
	found = i == 13 ? vec3(0.070, 0.115, 0.095) : found;
	found = i == 14 ? vec3(0.240, 0.240, 0.235) : found;
	found = i == 15 ? vec3(0.240, 0.240, 0.235) : found;
	found = i == 16 ? vec3(0.300, 0.288, 0.262) : found;
	found = i == 17 ? vec3(0.430, 0.350, 0.230) : found;
	found = i == 18 ? vec3(0.500, 0.490, 0.460) : found;
	found = i == 19 ? vec3(0.430, 0.255, 0.205) : found;
	found = i == 20 ? vec3(0.350, 0.335, 0.305) : found;
	found = i == 21 ? vec3(0.150, 0.136, 0.120) : found;
	found = i == 22 ? vec3(0.290, 0.130, 0.075) : found;
	return found;
}

int wall_tone_tiles(int i) {
	int found = 15;
	found = i == 1 ? 7 : found;
	found = i == 2 ? 6 : found;
	found = i == 3 ? 12 : found;
	found = i == 4 ? 8 : found;
	found = i == 5 ? 9 : found;
	found = i == 6 ? 10 : found;
	found = i == 7 ? 11 : found;
	return found;
}

int wall_tone_texture(int i) {
	int found = 1;
	found = i == 1 ? 2 : found;
	found = i == 2 ? 3 : found;
	found = i == 3 ? 0 : found;
	found = i == 4 ? 5 : found;
	found = i == 5 ? 9 : found;
	found = i == 6 ? 4 : found;
	found = i == 7 ? 12 : found;
	return found;
}

int wall_tone_classic(int i) {
	int found = 12;
	found = i == 1 ? 1 : found;
	found = i == 2 ? 0 : found;
	found = i == 3 ? 2 : found;
	return found;
}

int wall_tone_whites(int i) {
	int found = 15;
	found = i == 1 ? 11 : found;
	found = i == 2 ? 0 : found;
	found = i == 3 ? 8 : found;
	return found;
}

int wall_tone_panels(int i) {
	int found = 15;
	found = i == 1 ? 8 : found;
	found = i == 2 ? 2 : found;
	found = i == 3 ? 11 : found;
	return found;
}

vec3 wall_tone_granite(int i) {
	vec3 found = vec3(0.135, 0.085, 0.066);
	found = i == 1 ? vec3(0.235, 0.230, 0.225) : found;
	found = i == 2 ? vec3(0.270, 0.172, 0.145) : found;
	found = i == 3 ? vec3(0.045, 0.045, 0.050) : found;
	return found;
}

int wall_tone_homes(int i) {
	int found = 0;
	found = i == 1 ? 1 : found;
	found = i == 2 ? 3 : found;
	found = i == 3 ? 5 : found;
	found = i == 4 ? 6 : found;
	found = i == 5 ? 7 : found;
	found = i == 6 ? 9 : found;
	found = i == 7 ? 12 : found;
	found = i == 8 ? 15 : found;
	found = i == 9 ? 14 : found;
	found = i == 10 ? 2 : found;
	found = i == 11 ? 4 : found;
	return found;
}

int wall_tone_civic(int i) {
	int found = 15;
	found = i == 1 ? 0 : found;
	found = i == 2 ? 12 : found;
	found = i == 3 ? 2 : found;
	found = i == 4 ? 7 : found;
	found = i == 5 ? 11 : found;
	return found;
}

int wall_tone_sheds(int i) {
	int found = 8;
	found = i == 1 ? 0 : found;
	found = i == 2 ? 2 : found;
	found = i == 3 ? 15 : found;
	found = i == 4 ? 4 : found;
	found = i == 5 ? 7 : found;
	return found;
}

// The main tone of a building.
vec3 wall_tone(int kind, int seed) {
	if (kind == LANDMARK && seed >= FIRST_NEIGHBOUR) {
		return neighbour_tone(seed);
	}
	if (kind >= FIRST_TYPE_CODE) {
		return typed_wall(typology_of(kind, seed), variant_of(seed));
	}
	if (kind == LANDMARK) {
		// In the order of tools/osm-import/src/landmarks.rs, the second list from 40 on.
		if (seed >= 40) {
			return wall_tone_of_the_avenue((seed - 40) % 4);
		}
		return wall_tone_famous(seed % 23);
	}
	int family = family_of(seed);
	int n = seed / 5;
	if (kind == APARTMENTS) {
		if (family == 0) {
			return plaster_tone(wall_tone_tiles(n % 8));
		}
		if (family == 1) {
			return vec3(0.255, 0.245, 0.228);
		}
		if (family == 2) {
			return plaster_tone(wall_tone_texture(n % 8));
		}
		return family == 3 ? plaster_tone(wall_tone_classic(n % 4)) : plaster_tone(wall_tone_whites(n % 4));
	}
	if (kind == OFFICE) {
		if (family == 0) {
			return vec3(0.055, 0.058, 0.062);
		}
		if (family == 3) {
			return wall_tone_granite(n % 4);
		}
		return plaster_tone(wall_tone_panels((n + family) % 4));
	}
	if (kind == HOUSE) {
		return plaster_tone(wall_tone_homes(n % 12));
	}
	if (kind == PUBLIC) {
		return plaster_tone(wall_tone_civic(n % 6));
	}
	if (kind == INDUSTRIAL) {
		return plaster_tone(wall_tone_sheds(n % 6));
	}
	return plaster_tone(n);
}

// The second tone, of mouldings and bands.
vec3 trim_tone(int kind, int seed) {
	if (kind >= FIRST_TYPE_CODE) {
		return typed_trim(typology_of(kind, seed), variant_of(seed));
	}
	vec3 wall = wall_tone(kind, seed);
	if (kind == LANDMARK) {
		if (seed >= FIRST_NEIGHBOUR) {
			return wall * 1.06;
		}
		if (seed == 17) {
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

// Years of rain: dark streaks that run down and blotches that stay.
float grime(vec2 p, float seed) {
	float streak = noise(vec2(p.x * 2.1 + seed, p.y * 0.10)) * 0.55 + noise(vec2(p.x * 7.0 + seed, p.y * 0.22)) * 0.25;
	return 0.74 + 0.36 * streak + 0.20 * noise(p * 0.21 + seed);
}
