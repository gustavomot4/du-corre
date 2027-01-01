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
const int SCHOOL_COURSES = 7;
const int SCHOOL_PLASTER = 8;
const int LEAD = 9;
const int SCHOOL_MOULDING = 10;
const int OCHRE_PLASTER = 11;
const int WHITE_MOULDING = 12;
const int CHURCH_COURSES = 13;
const int CHURCH_MOULDING = 14;
const int GILDED = 15;
const int WHITE_PLASTER = 16;
const int BROWN_GRANITE = 17;
const int BOARDS_CAST = 18;
const int LETTERS_CAST = 19;
const int BLUE_POST = 20;
const int STEEL_SLAT = 21;
const int ROSY_GRANITE = 22;
/// The buildings along the Radial Leste.
const int RADIAL_STONES = 32;
const int PALACE_ROSE = 32;
const int PALACE_STONE = 33;
const int PALACE_BRICK = 35;
const int PALACE_IRON = 37;
const int MILL_BRICK = 47;
/// Vila Madalena and Pinheiros.
const int VILA_STONES = 56;
const int MEDICINA_PALE = 61;
/// And those of the northwest, whose church has a foot of blocks.
const int NORTHWEST_STONES = 120;
const int FREGUESIA_FOOT = 122;
const int FREGUESIA_SPIRE = 123;

const int LEAF_LOUVRES = 0;
const int LEAF_CASEMENT = 1;
const int LEAF_IRON = 2;
const int LEAF_OPEN = 3;
const int LEAF_WOOD = 4;
const int LEAF_BARRED = 5;
const int LEAF_STAINED = 6;
const int LEAF_SHOP = 7;

const int CARVED_RINGS = 0;
const int CARVED_LOZENGE = 1;
const int CARVED_SHELL = 2;
const int CARVED_GARLAND = 3;
const int CARVED_SUN = 4;

/// Of `Landmark`: the first has nobody in it, and paint that falls.
const int HOUSE_OF_1905 = 8;
const int ROSY_CHURCH = 11;
const int YELLOW_SCHOOL = 44;
const int THE_PASTEUR = 45;

struct Joinery {
	vec3 tone;
	vec3 glow;
	float shine;
	float height;
};

vec3 masonry_tone_tones(int i) {
	vec3 found = vec3(0.400, 0.340, 0.255);
	found = i == 1 ? vec3(0.480, 0.425, 0.335) : found;
	found = i == 2 ? vec3(0.235, 0.215, 0.185) : found;
	found = i == 3 ? vec3(0.560, 0.545, 0.510) : found;
	found = i == 4 ? vec3(0.430, 0.375, 0.280) : found;
	found = i == 5 ? vec3(0.450, 0.395, 0.300) : found;
	found = i == 6 ? vec3(0.520, 0.475, 0.390) : found;
	found = i == 7 ? vec3(0.690, 0.505, 0.215) : found;
	found = i == 8 ? vec3(0.640, 0.470, 0.230) : found;
	found = i == 9 ? vec3(0.105, 0.108, 0.112) : found;
	found = i == 10 ? vec3(0.740, 0.570, 0.275) : found;
	found = i == 11 ? vec3(0.590, 0.425, 0.210) : found;
	found = i == 12 ? vec3(0.620, 0.610, 0.580) : found;
	found = i == 13 ? vec3(0.370, 0.262, 0.190) : found;
	found = i == 14 ? vec3(0.420, 0.305, 0.225) : found;
	found = i == 15 ? vec3(0.330, 0.215, 0.060) : found;
	found = i == 16 ? vec3(0.580, 0.575, 0.555) : found;
	found = i == 17 ? vec3(0.130, 0.072, 0.046) : found;
	found = i == 18 ? vec3(0.262, 0.248, 0.215) : found;
	found = i == 19 ? vec3(0.330, 0.312, 0.270) : found;
	found = i == 20 ? vec3(0.150, 0.185, 0.225) : found;
	found = i == 21 ? vec3(0.290, 0.270, 0.240) : found;
	found = i == 22 ? vec3(0.098, 0.054, 0.045) : found;
	return found;
}

vec3 masonry_tone_radial(int i) {
	vec3 found = vec3(0.430, 0.170, 0.135);
	found = i == 1 ? vec3(0.455, 0.395, 0.315) : found;
	found = i == 2 ? vec3(0.490, 0.430, 0.345) : found;
	found = i == 3 ? vec3(0.330, 0.165, 0.100) : found;
	found = i == 4 ? vec3(0.300, 0.265, 0.215) : found;
	found = i == 5 ? vec3(0.215, 0.030, 0.022) : found;
	found = i == 6 ? vec3(0.262, 0.246, 0.200) : found;
	found = i == 7 ? vec3(0.350, 0.330, 0.272) : found;
	found = i == 8 ? vec3(0.290, 0.180, 0.150) : found;
	found = i == 9 ? vec3(0.400, 0.325, 0.215) : found;
	found = i == 10 ? vec3(0.215, 0.210, 0.200) : found;
	found = i == 11 ? vec3(0.430, 0.300, 0.190) : found;
	found = i == 12 ? vec3(0.200, 0.135, 0.095) : found;
	found = i == 13 ? vec3(0.500, 0.445, 0.325) : found;
	found = i == 14 ? vec3(0.530, 0.505, 0.435) : found;
	found = i == 15 ? vec3(0.365, 0.165, 0.085) : found;
	found = i == 16 ? vec3(0.345, 0.250, 0.165) : found;
	found = i == 17 ? vec3(0.130, 0.018, 0.026) : found;
	found = i == 18 ? vec3(0.530, 0.455, 0.315) : found;
	found = i == 19 ? vec3(0.360, 0.150, 0.105) : found;
	return found;
}

vec3 masonry_tone_northwest(int i) {
	vec3 found = vec3(0.600, 0.470, 0.215);
	found = i == 1 ? vec3(0.680, 0.590, 0.380) : found;
	found = i == 2 ? vec3(0.262, 0.212, 0.155) : found;
	found = i == 3 ? vec3(0.135, 0.285, 0.255) : found;
	found = i == 4 ? vec3(0.285, 0.330, 0.355) : found;
	return found;
}

vec3 masonry_tone_vila(int i) {
	vec3 found = vec3(0.575, 0.520, 0.375);
	found = i == 1 ? vec3(0.655, 0.635, 0.580) : found;
	found = i == 2 ? vec3(0.118, 0.050, 0.028) : found;
	found = i == 3 ? vec3(0.215, 0.185, 0.145) : found;
	found = i == 4 ? vec3(0.420, 0.150, 0.095) : found;
	found = i == 5 ? vec3(0.455, 0.440, 0.375) : found;
	found = i == 6 ? vec3(0.495, 0.480, 0.415) : found;
	return found;
}

vec3 masonry_tone(int look) {
	if (look >= NORTHWEST_STONES) {
		return masonry_tone_northwest(clamp(look - NORTHWEST_STONES, 0, 4));
	}
	if (look >= VILA_STONES) {
		return masonry_tone_vila(clamp(look - VILA_STONES, 0, 6));
	}
	if (look >= RADIAL_STONES) {
		return masonry_tone_radial(clamp(look - RADIAL_STONES, 0, 19));
	}
	return masonry_tone_tones(clamp(look, 0, 22));
}

// What the carvings of a house are cut in.
int carved_stone(int house) {
	if (house == HOUSE_OF_1905) {
		return OLD_MOULDING;
	}
	if (house == ROSY_CHURCH) {
		return CHURCH_MOULDING;
	}
	if (house >= 160) {
		return house == 161 ? 39 : (house == 162 ? 46 : 34);
	}
	return house == YELLOW_SCHOOL ? SCHOOL_MOULDING : (house == THE_PASTEUR ? WHITE_MOULDING : ROSE_MOULDING);
}

Coat masonry_coat(int look) {
	if (look == PALACE_ROSE || look == PALACE_BRICK || look == MILL_BRICK) {
		return coat_of(GRAIN_BRICK, masonry_tone(look));
	}
	if (look == LEAD || look == STEEL_SLAT || look == PALACE_IRON || look >= FREGUESIA_SPIRE) {
		return coat_of(GRAIN_NONE, masonry_tone(look));
	}
	if (look == BOARDS_CAST || look == LETTERS_CAST) {
		return coat_of(GRAIN_BOARDS, masonry_tone(look));
	}
	bool old = look >= OLD_COURSES && look <= OLD_MOULDING;
	return rendered(masonry_tone(look), false, old ? 0.16 : 0.0);
}

// The joints of a wall drawn in courses, and the dirt on it. Gives what `skin` is
// multiplied by; `height` is how far the joints go in.
float masonry_courses(int look, vec2 m, float stain, float pixel, out float height) {
	height = 0.0;
	float shade = mix(stain, 1.0, look == ROSE_MOULDING || look == WHITE_MOULDING ? 0.45 : 0.15);
	bool blocks = look == BROWN_GRANITE || look == ROSY_GRANITE || look == ROSE_COURSES || look == PLINTH || look == CHURCH_COURSES || look == PALACE_STONE || look == MEDICINA_PALE || look == FREGUESIA_FOOT;
	bool cut = blocks || look == OLD_COURSES || look == SCHOOL_COURSES || look == WHITE_PLASTER;
	if (cut) {
		vec2 stone = look == ROSE_COURSES ? vec2(0.98, 0.42) : (look == CHURCH_COURSES ? vec2(1.70, 0.62) : (look == BROWN_GRANITE || look == ROSY_GRANITE ? vec2(1.40, 1.20) : blocks ? vec2(1.10, 0.48) : vec2(40.0, look == OLD_COURSES ? 0.36 : 0.46)));
		vec2 q = m / stone;
		q.x += 0.5 * mod(floor(q.y), 2.0);
		vec2 edge = (0.5 - abs(fract(q) - 0.5)) * stone;
		float joint = within(min(edge.x, edge.y), 0.013, pixel) * clamp(0.03 / pixel, 0.0, 1.0);
		float seen = 1.0 - smoothstep(0.05, 0.30, pixel);
		shade *= (1.0 + 0.10 * (mix(0.5, hash(floor(q)), seen) - 0.5)) * (1.0 - 0.45 * joint);
		height = -0.014 * joint;
	}
	if (look == BOARDS_CAST || look == LETTERS_CAST) {
		// Cast in small forms, no two of the same grey, with half a century of rain.
		vec2 form = vec2(1.15, 0.58);
		vec2 q = m / form;
		q.x += 0.37 * mod(floor(q.y), 3.0);
		vec2 edge = (0.5 - abs(fract(q) - 0.5)) * form;
		float seen = 1.0 - smoothstep(0.08, 0.5, pixel);
		float joint = within(min(edge.x, edge.y), 0.012, pixel) * clamp(0.03 / pixel, 0.0, 1.0);
		shade *= (1.0 + 0.30 * (mix(0.5, hash(floor(q) + 11.0), seen) - 0.5)) * (1.0 - 0.40 * joint);
		float runs = noise(vec2(m.x * 3.1, m.y * 0.16)) * noise(vec2(m.x * 0.7 + 5.0, m.y * 0.05));
		shade *= mix(1.0, 0.62, smoothstep(0.22, 0.62, runs));
		height = -0.012 * joint;
	}
	// The splash of the street on the first metre.
	shade *= mix(0.72, 1.0, smoothstep(0.0, 1.1, m.y + 0.3 * noise(m * 2.0)));
	return shade;
}

vec3 joinery_colours(int i) {
	vec3 found = vec3(0.05, 0.12, 0.42);
	found = i == 1 ? vec3(0.40, 0.05, 0.05) : found;
	found = i == 2 ? vec3(0.58, 0.36, 0.07) : found;
	found = i == 3 ? vec3(0.06, 0.26, 0.15) : found;
	found = i == 4 ? vec3(0.42, 0.42, 0.40) : found;
	return found;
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
	if (look == LEAF_WOOD && house == THE_PASTEUR) {
		// It stands open all day on a pale hall.
		j.tone = mix(vec3(0.060, 0.054, 0.045), vec3(0.020), smoothstep(0.2, 0.9, side / half_w));
		j.glow = vec3(1.0, 0.85, 0.62) * 0.35;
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
	if (look == LEAF_BARRED) {
		// Two sashes with small panes, and an iron grille in front with a band of rings.
		float x = mod(side, half_w);
		float sash = max(within(min(x, half_w - x), 0.035, pixel), lines(q.y, 0.58, 0.018, pixel));
		vec3 iron = house == THE_PASTEUR ? vec3(0.56, 0.55, 0.52) : vec3(0.055, 0.060, 0.065);
		float bar = max(lines(q.x, 0.125, 0.009, pixel), lines(q.y - 0.10, 0.86, 0.014, pixel));
		vec2 c = vec2(abs(fract(q.x / 0.125) - 0.5) * 0.125, mod(q.y, 0.86) - 0.18);
		bar = max(bar, within(abs(length(c) - 0.05), 0.007, pixel) * seen);
		j.tone = mix(mix(glass, vec3(0.42, 0.40, 0.35), sash), iron, bar);
		j.shine = mix(mix(0.09, 0.6, sash), 0.5, bar);
		j.glow = vec3(1.0, 0.86, 0.64) * (1.0 - sash) * (1.0 - bar) * 0.30;
		j.height = 0.010 * bar;
		return j;
	}
	if (look == LEAF_SHOP) {
		// One pane with a transom, tables and people behind it.
		float frame = max(within(min(half_w - side, side), 0.035, pixel), within(abs(q.y - 1.95), 0.03, pixel));
		float inside = 0.5 + 0.5 * noise(vec2(q.x * 2.2 + float(house), 1.0));
		float tables = 1.0 - smoothstep(0.7, 1.0, q.y + 0.25 * noise(vec2(q.x * 5.0, 3.0)));
		j.tone = mix(glass, vec3(0.05), frame);
		j.shine = mix(0.07, 0.5, frame);
		j.glow = vec3(1.0, 0.82, 0.55) * (1.0 - frame) * inside * mix(0.9, 0.35, tables);
		return j;
	}
	if (look == LEAF_STAINED) {
		vec2 pane = floor(q / vec2(0.24, 0.30));
		vec3 colour = joinery_colours(int(hash(pane + 3.0) * 4.99));
		float lead = max(lines(q.x, 0.24, 0.010, pixel), lines(q.y, 0.30, 0.010, pixel));
		lead = max(lead, within(abs(side - half_w * 0.5), 0.03, pixel));
		j.tone = mix(mix(glass, colour, 0.16), vec3(0.10, 0.09, 0.08), lead);
		j.shine = mix(0.18, 0.7, lead);
		j.glow = colour * (1.0 - lead) * 0.8;
		return j;
	}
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
	if (look == CARVED_SUN) {
		// Rays of two lengths round a face.
		vec2 p = q - vec2(0.0, 0.98);
		float r = length(p);
		float a = atan(p.x, p.y) / 6.28319 * 16.0;
		float ray = abs(fract(a) - 0.5) * 2.0;
		float reach = mix(0.56, 0.92, step(0.5, fract(a * 0.5)));
		float gap = max(ray * 0.20 * r - 0.10 * (reach - r), 0.30 - r);
		return min(gap, max(r - 0.27, 0.028 - abs(r - 0.21)));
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
