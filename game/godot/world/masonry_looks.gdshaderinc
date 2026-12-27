// The stone, the shutters and the carvings of the old houses, for trim.gdshader. The
// numbers are those of tools/osm-import/src/landmarks/masonry.rs: change both together.
// After building_style.gdshaderinc.

const int ROSE_COURSES = 0;
const int ROSE_MOULDING = 1;
const int PLINTH = 2;
const int MARBLE = 3;
const int OLD_COURSES = 4;
const int OLD_PLASTER = 5;
const int OLD_MOULDING = 6;
const int WHITE_PLASTER = 7;
const int WHITE_MOULDING = 8;
const int LEAD = 9;
const int DEEP_SHADE = 10;

const int LEAF_LOUVRES = 0;
const int LEAF_CASEMENT = 1;
const int LEAF_IRON = 2;
const int LEAF_OPEN = 3;
const int LEAF_WOOD = 4;

const int CARVED_RINGS = 0;
const int CARVED_LOZENGE = 1;
const int CARVED_SHELL = 2;
const int CARVED_GARLAND = 3;

/// Of `Landmark`: this one has nobody in it, and paint that falls.
const int HOUSE_OF_1905 = 8;

struct Joinery {
	vec3 tone;
	vec3 glow;
	float shine;
	float height;
};

vec3 masonry_tone(int look) {
	const vec3 TONES[11] = {vec3(0.400, 0.340, 0.255), vec3(0.480, 0.425, 0.335), vec3(0.235, 0.215, 0.185), vec3(0.560, 0.545, 0.510), vec3(0.430, 0.375, 0.280), vec3(0.450, 0.395, 0.300), vec3(0.520, 0.475, 0.390), vec3(0.600, 0.590, 0.560), vec3(0.660, 0.650, 0.625), vec3(0.105, 0.108, 0.112), vec3(0.020, 0.018, 0.016)};
	return TONES[clamp(look, 0, 10)];
}

Coat masonry_coat(int look) {
	if (look == LEAD) {
		return coat_of(GRAIN_NONE, masonry_tone(look));
	}
	bool old = look >= OLD_COURSES && look <= OLD_MOULDING;
	return rendered(masonry_tone(look), false, old ? 0.16 : 0.0);
}

// The joints of a wall drawn in courses, and the dirt on it. Gives what `skin` is
// multiplied by; `height` is how far the joints go in.
float masonry_courses(int look, vec2 m, float stain, float pixel, out float height) {
	height = 0.0;
	float shade = mix(stain, 1.0, look == ROSE_MOULDING || look == WHITE_MOULDING ? 0.45 : 0.15);
	bool cut = look == ROSE_COURSES || look == OLD_COURSES || look == PLINTH;
	if (cut) {
		vec2 stone = look == ROSE_COURSES ? vec2(0.98, 0.42) : (look == PLINTH ? vec2(1.10, 0.48) : vec2(40.0, 0.36));
		vec2 q = m / stone;
		q.x += 0.5 * mod(floor(q.y), 2.0);
		vec2 edge = (0.5 - abs(fract(q) - 0.5)) * stone;
		float joint = within(min(edge.x, edge.y), 0.013, pixel) * clamp(0.03 / pixel, 0.0, 1.0);
		float seen = 1.0 - smoothstep(0.05, 0.30, pixel);
		shade *= (1.0 + 0.10 * (mix(0.5, hash(floor(q)), seen) - 0.5)) * (1.0 - 0.45 * joint);
		height = -0.014 * joint;
	}
	// The splash of the street on the first metre.
	shade *= mix(0.72, 1.0, smoothstep(0.0, 1.1, m.y + 0.3 * noise(m * 2.0)));
	return shade;
}

// `q` is metres from the middle of the foot of an opening `half_w` to each side.
Joinery joinery(int look, vec2 q, float half_w, int house, float pixel) {
	Joinery j = Joinery(vec3(0.03), vec3(0.0), 0.6, 0.0);
	bool empty = house == HOUSE_OF_1905;
	float side = abs(q.x);
	float seen = 1.0 - smoothstep(0.02, 0.08, pixel);
	if (look == LEAF_LOUVRES) {
		// Two leaves, or four in a wide one, of three panels of slats each.
		float leaves = half_w > 0.95 ? 2.0 : 1.0;
		float wide = half_w / leaves;
		float x = mod(side, wide);
		float frame = max(within(min(x, wide - x), 0.055, pixel), lines(q.y, 0.82, 0.055, pixel));
		vec3 paint = empty ? vec3(0.090, 0.072, 0.055) : vec3(0.135, 0.040, 0.024);
		float slat = fract(q.y / 0.055);
		j.tone = paint * mix(mix(0.72, 0.45 + 0.65 * slat, seen), 1.15, frame);
		j.tone *= 1.0 - 0.8 * within(min(x, wide - x), 0.008, pixel) * seen;
		if (empty) {
			j.tone *= 0.65 + 0.6 * noise(q * vec2(9.0, 1.5) + 3.0);
		}
		j.height = -0.010 * (1.0 - frame);
		return j;
	}
	if (look == LEAF_WOOD) {
		vec2 panel = abs(vec2(mod(side, half_w) - half_w * 0.5, mod(q.y, 0.95) - 0.475)) - vec2(half_w * 0.36, 0.36);
		float board = max(panel.x, panel.y);
		j.tone = vec3(0.090, 0.046, 0.024) * (0.75 + 0.5 * noise(q * vec2(16.0, 1.4)));
		j.tone *= 1.0 - 0.55 * within(abs(board), 0.02, pixel);
		return j;
	}
	vec3 glass = vec3(0.022, 0.026, 0.030);
	float lit = empty ? 0.0 : 1.0;
	if (look == LEAF_OPEN) {
		j.tone = vec3(0.012);
		j.shine = 0.95;
		return j;
	}
	if (look == LEAF_CASEMENT) {
		float x = mod(side, half_w);
		float bars = max(within(min(x, half_w - x), 0.045, pixel), lines(q.y, 0.52, 0.022, pixel));
		bars = max(bars, within(abs(x - half_w * 0.5), 0.016, pixel));
		vec3 paint = empty ? vec3(0.30, 0.27, 0.21) : vec3(0.46, 0.45, 0.42);
		j.tone = mix(glass, paint, bars);
		j.shine = mix(0.08, 0.6, bars);
		j.glow = vec3(1.0, 0.74, 0.42) * (1.0 - bars) * lit * 0.55;
		j.height = 0.012 * bars;
		return j;
	}
	// Wrought iron: a frame, a rail half way and scrolls between them.
	float x = mod(side, half_w);
	float frame = max(within(min(x, half_w - x), 0.05, pixel), lines(q.y - 0.02, 1.0, 0.035, pixel));
	vec2 c = vec2(x - half_w * 0.5, mod(q.y, 0.5) - 0.25);
	float ring = within(abs(length(c) - 0.17), 0.014, pixel);
	float bars = max(lines(x, 0.13, 0.008, pixel), ring);
	float iron = max(frame, bars);
	j.tone = mix(glass, vec3(0.020, 0.021, 0.022), iron);
	j.shine = mix(0.1, 0.5, iron);
	j.glow = vec3(1.0, 0.74, 0.42) * (1.0 - iron) * lit * 0.7;
	return j;
}

// How far outside a ring of radius `r` and width `w` a point is.
float ring_edge(vec2 p, float r, float w) {
	return abs(length(p) - r) - w;
}

// The carved part of a panel `half_w` to each side: below 0 on the stone that
// stands out. `q` as in `joinery`; `tall` is the height of the panel.
float carving(int look, vec2 q, float half_w) {
	if (look == CARVED_RINGS || look == CARVED_LOZENGE) {
		const float TALL = 0.68;
		vec2 p = vec2(q.x, q.y - TALL * 0.5);
		if (look == CARVED_LOZENGE) {
			// A lozenge with an eye, and half a ring on each side.
			float long = max(half_w - 0.34, 0.3);
			vec2 a = abs(p);
			float gap = abs(a.x / long + a.y / (TALL * 0.5) - 1.0) * TALL * 0.42 - 0.035;
			gap = min(gap, ring_edge(p, 0.12, 0.035));
			gap = min(gap, ring_edge(vec2(a.x - half_w, p.y), 0.27, 0.035));
			return min(gap, max(abs(p.y) - 0.022, long - a.x));
		}
		// Rings side by side, each with a cross like an X in it.
		float count = max(round(half_w / 0.34), 1.0);
		float wide = half_w * 2.0 / count;
		vec2 c = vec2(mod(q.x + half_w, wide) - wide * 0.5, p.y);
		float r = min(wide, TALL) * 0.5 - 0.03;
		float gap = ring_edge(c, r, 0.036);
		vec2 d = abs(vec2(c.x + c.y, c.x - c.y)) * 0.7071;
		gap = min(gap, max(min(d.x, d.y) - 0.026, length(c) - r));
		return min(gap, length(c) - 0.07);
	}
	if (look == CARVED_SHELL) {
		// Flutes that open from the foot, between two leaves that curl.
		vec2 p = q - vec2(0.0, 0.10);
		float r = length(p);
		float a = atan(p.x, p.y);
		float flute = abs(sin(a * 7.0)) * 0.10;
		float gap = max(r - half_w * 0.46 - flute * 0.6, -p.y - 0.02);
		gap = max(gap, 0.018 - abs(sin(a * 7.0)) * r * 0.14);
		vec2 leaf = vec2(abs(p.x) - half_w * 0.68, p.y - 0.10);
		gap = min(gap, ring_edge(leaf, half_w * 0.15, 0.035));
		gap = min(gap, ring_edge(leaf - vec2(half_w * 0.13, 0.16), half_w * 0.09, 0.03));
		return min(gap, length(leaf - vec2(-half_w * 0.02, 0.02)) - 0.045);
	}
	// A knot, and two garlands that hang from it.
	vec2 p = vec2(abs(q.x), q.y - 0.52);
	float hang = p.x * (p.x - half_w * 0.85) * 0.9 / half_w;
	float gap = abs(p.y - hang) - 0.055 - 0.03 * sin(p.x * 34.0);
	gap = max(gap, p.x - half_w * 0.86);
	gap = min(gap, length(p - vec2(half_w * 0.85, 0.0)) - 0.08);
	gap = min(gap, length(p) - 0.13);
	return min(gap, max(abs(p.x - half_w * 0.85) - 0.03 - 0.02 * sin(p.y * 30.0), abs(p.y + 0.18) - 0.2));
}
