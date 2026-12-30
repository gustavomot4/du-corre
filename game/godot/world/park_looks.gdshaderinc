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
const int PARK_LID = 15;
const int PARK_SOFFIT = 16;
const int PARK_RIM = 17;
const int PARK_FLOOR = 18;
const int PARK_CURTAIN = 19;
const int PARK_BLADES = 20;
const int PARK_SHELL = 21;
const int PARK_PANE = 22;
const int PARK_RED = 23;
const int PARK_METAL = 24;
const int PARK_PLASTER = 25;
const int PARK_WOOD = 26;
const int PARK_PAPER = 27;
const int PARK_SHINGLE = 28;
const int PARK_YELLOW = 29;
const int PARK_TUBE_ROAD = 30;
const int PARK_TUBE_SIDE = 31;
const int PARK_TUBE_WALL = 32;
const int PARK_TUBE_TOP = 33;
const int PARK_SCREEN = 34;
const int PARK_GRAVEL = 35;
const int PARK_HEDGE = 36;

const int BANDEIRAS = 23;
const int OBELISCO = 24;
const int MARQUISE = 25;
const int OCA = 26;
const int AUDITORIUM = 27;
const int BIENAL = 28;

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
		shine = 0.55;
		metal = 0.3;
		return mix(vec3(0.058, 0.050, 0.040), vec3(0.060, 0.082, 0.068), smoothstep(0.4, 0.9, noise(m * 4.0)) * 0.6);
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
	if (finish == PARK_PLASTER) {
		vec2 of;
		float joint = park_blocks(m, vec2(3.2, 1.6), pixel, of);
		vec3 lime = vec3(0.395, 0.393, 0.380) * mix(stain, 1.0, 0.6) * (0.97 + 0.05 * hash(of));
		return lime * (1.0 - 0.14 * joint);
	}
	if (finish == PARK_WHITE) {
		// Lime over concrete, and what the rain leaves on it.
		vec3 lime = vec3(0.385, 0.382, 0.366) * mix(stain, 1.0, 0.35);
		return lime * mix(1.0, 0.72, smoothstep(0.55, 0.9, noise(vec2(m.x * 1.6, m.y * 0.35 + at.z * 0.2))) * (1.0 - abs(up)));
	}
	if (finish == PARK_LID) {
		// Seen only from afar: years of rain on a flat roof.
		return mix(vec3(0.300, 0.295, 0.280), vec3(0.430, 0.425, 0.405), noise(m * 0.16)) * (0.85 + 0.25 * noise(m * 0.9));
	}
	if (finish == PARK_SOFFIT) {
		return vec3(0.440, 0.440, 0.424) * (0.92 + 0.12 * noise(m * 0.11)) * (1.0 - 0.10 * max(lines(m.x, 11.0, 0.02, pixel), lines(m.y, 11.0, 0.02, pixel)));
	}
	if (finish == PARK_RIM) {
		// Bare at the edge, with dark tears.
		float run = noise(vec2((at.x + at.z) * 1.9, 0.3)) * 0.6 + noise(vec2((at.x - at.z) * 5.3, 1.7)) * 0.4;
		return vec3(0.330, 0.322, 0.300) * mix(1.0, 0.52, smoothstep(0.45, 0.85, run)) * mix(stain, 1.0, 0.4);
	}
	if (finish == PARK_FLOOR) {
		// Power-floated concrete in large plates, worn by the skates.
		shine = 0.62;
		float joint = max(lines(m.x, 5.0, 0.008, pixel), lines(m.y, 5.0, 0.008, pixel));
		return vec3(0.205, 0.203, 0.198) * (0.82 + 0.34 * noise(m * 0.35) + 0.08 * noise(m * 9.0)) * (1.0 - 0.45 * joint);
	}
	if (finish == PARK_CURTAIN) {
		float bar = max(lines(m.x, 1.25, 0.035, pixel), lines(m.y, 1.55, 0.030, pixel));
		shine = mix(0.07, 0.5, bar);
		float blind = step(0.72, hash(floor(m / vec2(1.25, 3.1)) + 3.0));
		return mix(mix(vec3(0.030, 0.036, 0.038), vec3(0.160, 0.160, 0.150), blind * 0.8), vec3(0.055), bar);
	}
	if (finish == PARK_BLADES) {
		return vec3(0.370, 0.365, 0.345) * mix(stain, 1.0, 0.5);
	}
	if (finish == PARK_SHELL) {
		vec3 lime = vec3(0.410, 0.408, 0.396) * mix(stain, 1.0, 0.65);
		float a = atan(out_dir.z, out_dir.x) * 24.0;
		float streak = smoothstep(0.52, 0.9, noise(vec2(a, m.y * 0.12))) * smoothstep(0.98, 0.75, up);
		return lime * (1.0 - 0.22 * streak) * (0.95 + 0.08 * noise(at.xz * 0.5));
	}
	if (finish == PARK_PANE) {
		shine = 0.08;
		return vec3(0.022, 0.027, 0.030);
	}
	if (finish == PARK_RED) {
		shine = 0.38;
		return vec3(0.420, 0.016, 0.014) * (0.9 + 0.15 * stain);
	}
	if (finish == PARK_YELLOW) {
		shine = 0.4;
		return vec3(0.560, 0.290, 0.020) * (0.85 + 0.2 * stain);
	}
	if (finish == PARK_METAL) {
		// Sheets painted white.
		shine = 0.45;
		return vec3(0.420, 0.422, 0.415) * (0.85 + 0.2 * stain) * (1.0 - 0.25 * lines(m.x, 1.2, 0.02, pixel));
	}
	if (finish == PARK_TUBE_ROAD) {
		// Dry and black, with the shine of the tyres along each lane.
		float seen = 1.0 - smoothstep(0.01, 0.05, pixel);
		float track = 0.5 + 0.5 * cos((abs(m.y) - 0.85) * 6.2832 / 1.75);
		shine = mix(0.75, 0.55, track);
		return vec3(0.060, 0.059, 0.057) * (0.8 + 0.4 * mix(0.5, noise(m * 60.0), seen)) * mix(1.12, 0.82, track * noise(vec2(m.x * 0.08, m.y)));
	}
	if (finish == PARK_TUBE_SIDE || finish == PARK_TUBE_TOP) {
		float joint = lines(m.x, 12.0, 0.02, pixel);
		return vec3(0.190, 0.186, 0.176) * (0.7 + 0.45 * noise(m * vec2(0.35, 1.3))) * (1.0 - 0.5 * joint);
	}
	if (finish == PARK_TUBE_WALL) {
		// White to above the roofs of the cars, black with soot at the foot.
		float joint = max(lines(m.x, 2.4, 0.012, pixel), lines(m.y, 1.4, 0.012, pixel));
		float painted = step(m.y, 2.8);
		vec3 own = mix(vec3(0.170, 0.166, 0.156), vec3(0.420, 0.415, 0.395), painted);
		own = mix(own, vec3(0.360, 0.200, 0.020), within(abs(m.y - 2.9), 0.10, pixel));
		float soot = smoothstep(1.1, 0.0, m.y) * 0.55 + 0.25 * noise(vec2(m.x * 0.7, m.y * 0.5));
		shine = mix(0.9, 0.35, painted);
		return own * (1.0 - soot) * (1.0 - 0.35 * joint);
	}
	if (finish == PARK_SCREEN) {
		// Blocks of concrete with a hole each, set in bays as high as a floor.
		vec2 cell = abs(fract(m / 0.42) - 0.5);
		float seen = 1.0 - smoothstep(0.08, 0.24, pixel);
		float hole = mix(0.42, step(max(cell.x, cell.y), 0.33), seen);
		float bay = max(lines(m.x, 3.36, 0.07, pixel), lines(m.y - 1.6, 3.36, 0.06, pixel));
		vec3 own = vec3(0.250, 0.248, 0.240) * mix(stain, 1.0, 0.4);
		return mix(mix(own, vec3(0.030, 0.032, 0.034), hole), own * 1.15, bay);
	}
	if (finish == PARK_GRAVEL) {
		// Pale stones as big as a nut, raked in long lines.
		float seen = 1.0 - smoothstep(0.02, 0.08, pixel);
		float stones = mix(0.5, noise(m * 46.0) * 0.6 + noise(m * 21.0) * 0.4, seen);
		float rake = 0.5 + 0.5 * sin(m.y * 6.2832 / 0.16 + 1.6 * noise(m * 0.5));
		vec3 own = vec3(0.330, 0.312, 0.280) * (0.86 + 0.28 * noise(m * 0.7));
		return own * (0.55 + 0.90 * stones) * mix(1.0, 0.86 + 0.28 * rake, 1.0 - smoothstep(0.03, 0.10, pixel));
	}
	if (finish == PARK_HEDGE) {
		// Small dark leaves cut flat, lighter where they are new.
		vec2 q = vec2(m.x + at.x * 0.6, m.y * 1.1 + at.z * 0.6);
		float seen = 1.0 - smoothstep(0.02, 0.09, pixel);
		float leaves = mix(0.5, noise(q * 34.0) * 0.55 + noise(q * 15.0) * 0.45, seen);
		vec3 own = mix(vec3(0.020, 0.048, 0.014), vec3(0.050, 0.098, 0.026), smoothstep(0.3, 0.8, leaves));
		return own * (0.8 + 0.5 * noise(q * 2.2)) * mix(0.55, 1.0, smoothstep(-0.2, 0.7, up));
	}
	if (finish == PARK_WOOD) {
		shine = 0.7;
		return vec3(0.115, 0.062, 0.032) * (0.75 + 0.5 * noise(vec2(m.x * 14.0, m.y * 1.5))) * (1.0 - 0.35 * lines(m.x, 0.24, 0.006, pixel));
	}
	if (finish == PARK_PAPER) {
		// White panels between dark posts, a rail at the height of the doors, and glass
		// in some of the panels below it.
		float frame = max(lines(m.x, 1.05, 0.028, pixel), within(abs(m.y - 2.45), 0.045, pixel));
		float glass = step(0.62, hash(vec2(floor(m.x / 1.05), 4.0))) * step(m.y, 2.45) * step(0.9, m.y);
		shine = mix(0.9, 0.12, glass);
		vec3 lime = vec3(0.400, 0.396, 0.375) * mix(stain, 1.0, 0.5);
		return mix(mix(lime, vec3(0.055, 0.058, 0.055), glass), vec3(0.028, 0.022, 0.018), frame);
	}
	if (finish == PARK_SHINGLE) {
		// Corrugated sheets the colour of bark, in rows that lie over each other.
		float seen = 1.0 - smoothstep(0.03, 0.10, pixel);
		float wave = 0.5 + 0.5 * sin(m.x * 6.2832 / 0.177);
		float lap = lines(m.y, 1.1, 0.018, pixel);
		vec3 tone = mix(vec3(0.128, 0.088, 0.066), vec3(0.088, 0.078, 0.064), noise(m * vec2(0.9, 0.3)));
		return tone * (0.62 + 0.62 * mix(0.5, wave, seen)) * (1.0 - 0.4 * lap);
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
vec3 park_lamps(int seed, int finish, vec2 m, float height, float up) {
	float facing = clamp(0.80 - up, 0.05, 1.2);
	if (finish == PARK_SOFFIT || finish == PARK_FLOOR) {
		// Round lamps sunk into the ceiling.
		vec2 lamp = (fract(m / vec2(5.5, 5.5)) - 0.5) * 5.5;
		float away = length(lamp);
		return vec3(1.0, 0.86, 0.66) * (finish == PARK_SOFFIT ? 0.10 + 14.0 * smoothstep(0.17, 0.13, away) : 0.42 * exp(-away * 0.45));
	}
	if (finish == PARK_PAPER) {
		return vec3(1.0, 0.76, 0.44) * 0.5;
	}
	if (finish == PARK_CURTAIN || finish == PARK_PANE) {
		float lit = finish == PARK_PANE ? 0.8 : step(0.35, hash(vec2(floor(m.x / 10.0), floor(height / 5.4))));
		return vec3(1.0, 0.84, 0.60) * 7.0 * lit;
	}
	if (finish == PARK_SCREEN) {
		return vec3(1.0, 0.86, 0.62) * 1.1 * step(0.55, hash(floor(vec2(m.x, m.y - 1.6) / 3.36)));
	}
	if (finish == PARK_LID || finish == PARK_FLOOR) {
		return vec3(0.0);
	}
	if (seed == OCA || seed == AUDITORIUM) {
		return vec3(1.0, 0.93, 0.80) * 0.75 * (exp(-max(height, 0.0) / 16.0) + 0.08) * facing;
	}
	if (seed >= MARQUISE) {
		return vec3(1.0, 0.90, 0.72) * 0.22 * exp(-max(height, 0.0) / 9.0) * facing;
	}
	if (seed == OBELISCO) {
		// White, from the ground up to the point.
		return vec3(1.0, 0.90, 0.72) * 1.1 * (exp(-max(height, 0.0) / 34.0) + 0.05) * facing;
	}
	return vec3(1.0, 0.74, 0.42) * 1.5 * exp(-max(height, 0.0) / 6.0) * facing;
}

// The lamps of a tunnel burn day and night: two rows of tubes under the ceiling.
vec3 tunnel_lamps(int finish, vec2 m) {
	const float EVERY = 8.0;
	float along = (fract(m.x / EVERY) - 0.5) * EVERY;
	if (finish == PARK_TUBE_TOP) {
		float tube = step(abs(along), 1.1) * step(abs(abs(m.y) - 2.0), 0.13);
		return vec3(1.0, 0.90, 0.72) * (0.35 + 42.0 * tube + 0.9 * exp(-abs(along) * 0.9));
	}
	float pool = 0.62 + 0.38 * cos(along * 6.2832 / EVERY);
	if (finish == PARK_TUBE_WALL) {
		return vec3(1.0, 0.86, 0.64) * (0.55 + 0.75 * pool) * smoothstep(-2.0, 3.6, m.y);
	}
	return vec3(1.0, 0.86, 0.64) * (0.65 + 0.85 * pool);
}
