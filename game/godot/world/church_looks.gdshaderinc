// The stone, the windows and the light of the old buildings built whole, the Catedral
// da Sé and the Theatro Municipal, for trim.gdshader. The numbers are those of `Lace`
// in tools/osm-import/src/landmarks/walls.rs and of the finishes in theatre.rs. After
// building_style.gdshaderinc.

/// Seed of the cathedral: its number in `Landmark`.
const int CATHEDRAL = 16;
const int THEATRE = 17;

const int LACE_PAIR = 0;
const int LACE_FOUR = 1;
const int LACE_LEADED = 2;
const int LACE_ROSE = 3;
const int LACE_GREAT = 4;
const int LACE_TYMPANUM = 5;
const int LACE_DOORS = 6;
const int LACE_LANCET = 7;
const int LACE_PARAPET = 8;
const int LACE_ARCADE = 9;
const int LACE_SALON = 10;
const int LACE_GATE = 11;
const int LACE_PORCH = 12;
const int LACE_SASH = 13;
const int LACE_EYE = 14;
const int LACE_CREST = 15;
const int LACE_SASHES = 16;
const int LACE_PLANKS = 17;
const int LACE_PANELS = 18;
const int LACE_SHUTTERS = 19;
const int LACE_PANES = 20;

/// What `Trim::Ashlar` is made of, above the shades of plain stone.
const int FINISH_RENDER = 4;
const int FINISH_RUSTIC = 5;
const int FINISH_GRANITE = 6;
const int FINISH_BRONZE = 7;
const int FINISH_CARVED = 8;
const int FINISH_CUT = 9;
const int FINISH_SKYLIGHT = 10;
const int FINISH_LEAD = 11;
const int FINISH_FIGURE = 12;
const int FINISH_ROUGH = 13;
const int FINISH_MARBLE = 14;
const int FINISH_GREY = 15;
const int FINISH_RIBBED = 16;
const int FINISH_STEEL = 17;
const int FINISH_TRAVERTINE = 18;
const int FINISH_SLATE = 19;
const int FINISH_BRASS = 20;
const int FINISH_LIME = 21;
const int FINISH_TILE = 22;
const int FINISH_BLUE = 23;
const int FINISH_PINK = 24;
const int FINISH_RUBBLE = 25;
const int FINISH_ROSE = 26;
const int FINISH_SOOT = 27;
/// The houses of Pátio do Colégio, statues and fountains, from here on.
const int FIRST_MONUMENT = 90;

/// Where the towers become eight-sided and the lamps of the terraces stand, m.
const float CHURCH_LEDGE_M = 31.9;
const float CHURCH_WALK_M = 43.4;

struct Lace {
	/// 1 where there is stone, and how far in the glass is from it, 0 to 1.
	float stone;
	float shade;
	/// Glass, or whatever is behind.
	vec3 glass;
	float lit;
};

// How far outside a pointed arch `p` is. Each side is an arc round the other foot.
float pointed(vec2 p, float half_w) {
	return p.y < 0.0 ? abs(p.x) - half_w : length(vec2(abs(p.x) + half_w, p.y)) - 2.0 * half_w;
}

// The same, closed at the foot.
float lancet(vec2 p, float half_w, float tall) {
	return max(pointed(p, half_w), -p.y - tall);
}

// How far outside a flower of `count` round petals `p` is.
float foils(vec2 p, float count, float reach, float r) {
	float turn = 6.28319 / count;
	float a = mod(atan(p.y, p.x) + turn * 0.5, turn) - turn * 0.5;
	vec2 q = length(p) * vec2(cos(a), sin(a));
	return min(length(q - vec2(reach, 0.0)) - r, length(p) - reach * 0.9);
}

vec3 stained_panes(int i) {
	vec3 found = vec3(0.05, 0.12, 0.50);
	found = i == 1 ? vec3(0.42, 0.04, 0.05) : found;
	found = i == 2 ? vec3(0.06, 0.20, 0.42) : found;
	found = i == 3 ? vec3(0.62, 0.38, 0.06) : found;
	found = i == 4 ? vec3(0.04, 0.26, 0.14) : found;
	found = i == 5 ? vec3(0.30, 0.30, 0.34) : found;
	return found;
}

// The colours of old glass: panes a hand wide, blue and red with some gold.
vec3 stained(vec2 m, float seed) {
	return stained_panes(int(hash(floor(m) + seed) * 5.99));
}

// `q` as `Lace` tells, `soft` the width of a pixel in it.
Lace church_lace(int what, vec2 q, float soft) {
	float gap = 1.0;
	vec3 glass = mix(vec3(0.030, 0.036, 0.046), stained(q * 7.0, float(what)), 0.10);
	float panes = 1.0 - smoothstep(0.01, 0.05, soft);
	float lead = max(lines(q.x + q.y, 0.17, 0.007, soft), lines(q.x - q.y, 0.17, 0.007, soft)) * panes;
	float lit = 1.0;
	if (what == LACE_PAIR) {
		vec2 p = vec2(abs(q.x) - 0.47, q.y + 0.28);
		gap = min(pointed(p, 0.39), foils(q - vec2(0.0, 0.78), 6.0, 0.24, 0.13));
	} else if (what == LACE_FOUR) {
		vec2 p = vec2(abs(abs(q.x) - 0.47) - 0.225, q.y + 0.62);
		gap = min(pointed(p, 0.185), foils(vec2(abs(q.x) - 0.47, q.y + 0.03), 4.0, 0.13, 0.12));
		gap = min(gap, foils(q - vec2(0.0, 0.86), 6.0, 0.22, 0.12));
		// A transom two thirds up.
		gap = max(gap, 0.10 - abs(q.y + 3.4));
	} else if (what == LACE_LEADED) {
		vec2 p = vec2(abs(q.x) - 0.45, q.y + 0.30);
		gap = min(pointed(p, 0.38), foils(q - vec2(0.0, 0.76), 4.0, 0.21, 0.19));
		gap = max(gap, 0.09 - abs(mod(q.y + 2.0, 4.2) - 2.1));
	} else if (what == LACE_ROSE || what == LACE_GREAT) {
		vec2 c = q;
		if (what == LACE_GREAT) {
			// The rose of the arms fills the head of the window.
			c = (q - vec2(0.0, 0.52)) / 0.80;
		}
		float r = length(c);
		float turn = 6.28319 / 12.0;
		float a = atan(c.y, c.x);
		float near = mod(a + turn * 0.5, turn) - turn * 0.5;
		vec2 petal = r * vec2(cos(near), sin(near));
		// Twelve panes that widen from the hub to a round of six foils, with a small
		// eye inside and outside where two of them part.
		float pane = max(abs(petal.y) - petal.x * 0.235 + 0.012, 0.235 - petal.x);
		pane = max(pane, 0.185 - length(petal - vec2(0.775, 0.0)));
		pane = max(pane, petal.x - 0.66);
		gap = min(pane, foils(petal - vec2(0.775, 0.0), 6.0, 0.088, 0.052));
		float between = mod(a, turn) - turn * 0.5;
		vec2 eye = r * vec2(cos(between), sin(between));
		gap = min(gap, length(eye - vec2(0.925, 0.0)) - 0.036);
		gap = min(gap, foils(c, 6.0, 0.10, 0.055));
		glass = mix(glass, stained(vec2(a / turn * 2.0 + 40.0, r * 9.0), 3.0), 0.18);
		if (what == LACE_GREAT) {
			gap *= 0.8;
			vec2 p = vec2(abs(abs(q.x) - 0.47) - 0.225, q.y + 0.62);
			gap = min(gap, lancet(p, 0.180, 9.0));
			gap = max(gap, 0.05 - abs(q.y + 2.1));
			gap = max(gap, pointed(q, 0.95));
		}
	} else if (what == LACE_TYMPANUM) {
		// Round panes along the arch, and a plain relief with a cross in the middle.
		float a = atan(q.y - 0.1, q.x);
		float r = length(vec2(q.x, (q.y - 0.1) * 0.80));
		float step_a = 0.349;
		float near = mod(a, step_a) - step_a * 0.5;
		gap = length(vec2(r - 0.82, near * 0.82)) - 0.095;
		gap = max(gap, 0.12 - q.y);
		glass = mix(glass, stained(q * 5.0, 1.0), 0.4);
		lead = 0.0;
	} else if (what == LACE_LANCET) {
		gap = pointed(q, 0.84);
	}
	Lace lace = Lace(smoothstep(-soft, soft, gap), 1.0, glass * (1.0 - 0.7 * lead), lit);
	// The stone throws a shadow on the glass beside it.
	lace.shade = 0.55 + 0.45 * smoothstep(0.0, 0.10, -gap);
	return lace;
}

// Cut granite: courses of 0.52 m whose joints are half a stone apart.
vec3 church_stone(vec2 m, float height, float stain, float pixel, out float joint) {
	vec2 q = m / vec2(1.05, 0.52);
	q.x += 0.5 * mod(floor(q.y), 2.0) + 0.23 * hash(vec2(floor(q.y), 3.0));
	vec2 id = floor(q);
	float seen = 1.0 - smoothstep(0.05, 0.30, pixel);
	vec2 edge = (0.5 - abs(fract(q) - 0.5)) * vec2(1.05, 0.52);
	joint = within(min(edge.x, edge.y), 0.007, pixel) * clamp(0.02 / pixel, 0.0, 1.0);
	// Grey below, rosy up in the belfries.
	vec3 tone = mix(vec3(0.385, 0.338, 0.275), vec3(0.410, 0.338, 0.268), smoothstep(CHURCH_LEDGE_M - 0.5, CHURCH_LEDGE_M + 0.5, height));
	tone *= 1.0 + 0.16 * (mix(0.5, hash(id), seen) - 0.5);
	// Dark where the ledges keep the light out, and streaked by the rain below.
	float under = 0.0;
	const vec3 LEDGES = vec3(17.6, 31.1, 58.0);
	for (int k = 0; k < 3; k++) {
		under = max(under, step(height, LEDGES[k]) * exp((height - LEDGES[k]) * 0.75));
	}
	tone *= 1.0 - 0.42 * under * (0.7 + 0.6 * noise(vec2(m.x * 1.7, m.y * 0.12)));
	return tone * mix(stain, 1.0, 0.25) * (1.0 - 0.38 * joint);
}

// Copper gone green, in sheets a metre and a half tall with the rain running down.
vec3 church_copper(vec2 m, float s, float stain, float pixel) {
	float run = noise(vec2(m.x * 3.1 + s, m.y * 0.16)) * 0.6 + noise(vec2(m.x * 9.0, m.y * 0.35 + s)) * 0.4;
	vec3 tone = mix(vec3(0.105, 0.175, 0.140), vec3(0.205, 0.330, 0.265), run);
	tone = mix(tone, vec3(0.075, 0.062, 0.045), 0.45 * smoothstep(0.62, 0.9, noise(vec2(m.x * 2.0, m.y * 0.22) + s + 9.0)));
	tone *= 1.0 - 0.30 * max(lines(m.y, 1.45, 0.025, pixel), lines(m.x, 0.62, 0.018, pixel));
	return tone * (0.85 + 0.22 * stain);
}

// What the golden lamps at its foot and on its terraces give a stone, at night.
vec3 church_lamps(float height, float up) {
	float ground = 0.85 * exp(-max(height, 0.0) / 14.0);
	float terrace = height > CHURCH_LEDGE_M ? 0.95 * exp(-(height - CHURCH_LEDGE_M) / 21.0) : 0.0;
	float walk = height > CHURCH_WALK_M ? 0.25 * exp(-(height - CHURCH_WALK_M) / 12.0) : 0.0;
	return vec3(1.0, 0.60, 0.24) * 1.15 * (ground + terrace + walk + 0.10) * clamp(0.85 - up * 1.3, 0.04, 1.4);
}

float theatre_skin_dark(int i) {
	float found = 1.0;
	found = i == 1 ? 0.80 : found;
	found = i == 2 ? 0.62 : found;
	found = i == 3 ? 0.42 : found;
	return found;
}

// The sandstone, the render and the metals of the theatre. `lean` is the relief of a
// joint or of an ornament.
vec3 theatre_skin(int finish, vec2 m, vec3 at, float up, float stain, float pixel, out float shine, out float sunk) {
	shine = 0.86;
	sunk = 0.0;
	float near = 1.0 - smoothstep(0.04, 0.22, pixel);
	vec3 sand = mix(vec3(0.330, 0.238, 0.150), vec3(0.400, 0.300, 0.195), noise(m * vec2(0.35, 1.9)));
	if (finish == FINISH_RENDER) {
		vec3 cream = vec3(0.555, 0.455, 0.305) * (0.94 + 0.10 * noise(m * 0.8));
		return cream * mix(stain, 1.0, 0.35);
	}
	if (finish == FINISH_RUSTIC || finish <= 3) {
		// Courses with a groove between: deep ones on the ground floor.
		bool deep = finish == FINISH_RUSTIC;
		vec2 size = deep ? vec2(1.35, 0.58) : vec2(1.1, 0.46);
		vec2 q = m / size;
		q.x += 0.5 * mod(floor(q.y), 2.0);
		vec2 edge = (0.5 - abs(fract(q) - 0.5)) * size;
		float joint = within(edge.y, deep ? 0.045 : 0.008, pixel) * clamp((deep ? 0.12 : 0.03) / pixel, 0.0, 1.0);
		joint = max(joint, within(edge.x, deep ? 0.012 : 0.008, pixel) * near);
		sunk = joint * (deep ? 0.05 : 0.012);
		// Render above the balcony, where the courses are only drawn.
		vec3 base = deep && m.y > 9.0 ? vec3(0.500, 0.420, 0.295) : sand;
		base *= 1.0 + 0.16 * near * (hash(floor(q)) - 0.5);
		return base * mix(stain, 1.0, 0.25) * (1.0 - (deep ? 0.52 : 0.35) * joint) * (finish <= 3 ? theatre_skin_dark(finish) : 1.0);
	}
	if (finish == FINISH_ROSE) {
		shine = 0.22;
		float speck = mix(0.5, hash(floor(m * 110.0)), 1.0 - smoothstep(0.004, 0.02, pixel));
		return vec3(0.300, 0.172, 0.135) * (0.78 + 0.44 * speck) * (0.86 + 0.28 * noise(m * vec2(1.7, 0.9)));
	}
	if (finish == FINISH_SOOT) {
		return vec3(0.092, 0.088, 0.080) * (0.85 + 0.3 * noise(m * vec2(0.9, 0.4)));
	}
	if (finish == FINISH_ROUGH || finish == FINISH_RUBBLE) {
		// Dark stones of any shape, with the mortar standing out.
		vec2 q = m / 0.42 + 0.35 * vec2(noise(m * 1.9), noise(m * 1.9 + 7.0));
		vec2 cell = floor(q);
		float first = 9.0;
		float second = 9.0;
		vec2 owner = cell;
		for (int j = -1; j <= 1; j++) {
			for (int i = -1; i <= 1; i++) {
				vec2 g = cell + vec2(float(i), float(j));
				vec2 d = g + vec2(hash(g), hash(g + 5.3)) - q;
				float r = dot(d, d);
				if (r < first) {
					second = first;
					first = r;
					owner = g;
				} else {
					second = min(second, r);
				}
			}
		}
		float joint = within(sqrt(second) - sqrt(first), 0.07, pixel / 0.42);
		sunk = 0.02 * (1.0 - joint) * hash(owner + 2.0);
		vec3 rock = mix(vec3(0.120, 0.116, 0.105), vec3(0.245, 0.225, 0.190), hash(owner));
		rock *= finish == FINISH_RUBBLE ? vec3(0.95, 0.62, 0.42) : vec3(1.0);
		return mix(rock * (0.8 + 0.4 * noise(m * 9.0)), vec3(0.30, 0.285, 0.25), joint * 0.75) * mix(stain, 1.0, 0.3);
	}
	if (finish == FINISH_MARBLE) {
		shine = 0.42;
		return vec3(0.640, 0.625, 0.590) * (0.90 + 0.14 * noise(at.xz * 3.0 + at.y * 2.0));
	}
	if (finish == FINISH_LIME) {
		// Whitewash over thick walls: grey where rain runs, brown near the ground.
		float damp = smoothstep(1.7, 0.2, m.y + 0.8 * noise(m * vec2(0.7, 0.3)));
		vec3 white = vec3(0.610, 0.602, 0.575) * (0.95 + 0.07 * noise(m * vec2(0.6, 1.3)));
		sunk = 0.004 * noise(m * 5.0) * near;
		return mix(white, white * vec3(0.80, 0.74, 0.65), 0.55 * damp) * mix(stain, 1.0, 0.45);
	}
	if (finish == FINISH_TILE) {
		// Half-round tiles in rows down the slope, each its own shade.
		float row = m.y / 0.17;
		float turn = abs(fract(m.x / 0.21) - 0.5) * 2.0;
		float seen = near * (1.0 - smoothstep(0.03, 0.10, pixel));
		float lip = smoothstep(0.82, 1.0, fract(row));
		vec2 one = vec2(floor(m.x / 0.21), floor(row));
		sunk = 0.045 * turn * turn * seen + 0.012 * lip * seen;
		vec3 clay = mix(vec3(0.215, 0.088, 0.046), vec3(0.330, 0.165, 0.092), mix(hash(one), 0.5, 1.0 - seen));
		clay = mix(clay, vec3(0.120, 0.090, 0.066), 0.55 * smoothstep(0.55, 0.85, noise(m * vec2(0.8, 0.5))));
		return clay * mix(0.72, 1.12 - 0.75 * turn * turn, seen) * (1.0 - 0.35 * lip * seen);
	}
	if (finish == FINISH_BLUE) {
		shine = 0.45;
		return vec3(0.018, 0.068, 0.225) * (0.86 + 0.24 * noise(m * vec2(2.0, 9.0)));
	}
	if (finish == FINISH_PINK) {
		vec3 pink = vec3(0.560, 0.385, 0.272) * (0.94 + 0.10 * noise(m * 0.8));
		return pink * mix(stain, 1.0, 0.35);
	}
	if (finish == FINISH_BRASS) {
		// Bronze that hands keep clean.
		shine = 0.46;
		return mix(vec3(0.165, 0.112, 0.055), vec3(0.225, 0.158, 0.082), noise(at.xz * 6.0 + at.y));
	}
	if (finish == FINISH_GREY || finish == FINISH_SLATE) {
		shine = 0.62;
		float fine = mix(0.5, hash(floor(m * (finish == FINISH_SLATE ? 230.0 : 70.0))), 1.0 - smoothstep(0.004, 0.02, pixel));
		vec3 grey = vec3(0.330, 0.292, 0.262) * (0.80 + 0.40 * fine) * (0.86 + 0.26 * noise(m * vec2(1.1, 2.3)));
		return grey * mix(stain, 1.0, 0.3) * (finish == FINISH_SLATE ? vec3(0.27, 0.305, 0.35) : vec3(1.0));
	}
	if (finish == FINISH_RIBBED) {
		// Concrete cast against ribs, broken along their edges, and flat on top.
		float wall = up > 0.5 ? 0.0 : 1.0;
		float rib = abs(fract(m.x / 0.085) - 0.5) * 2.0;
		float seen = near * (1.0 - smoothstep(0.02, 0.06, pixel));
		float deep = wall * mix(0.5, smoothstep(0.25, 0.60, rib + 0.35 * (noise(m * vec2(14.0, 30.0)) - 0.5)), seen);
		sunk = 0.03 * deep;
		vec3 grey = mix(vec3(0.225, 0.205, 0.170), vec3(0.315, 0.295, 0.250), noise(m * vec2(0.8, 2.4)));
		return grey * (1.0 - 0.52 * deep) * mix(stain, 1.0, 0.2);
	}
	if (finish == FINISH_STEEL) {
		shine = 0.24;
		return vec3(0.360, 0.355, 0.340) * (0.88 + 0.18 * noise(m * vec2(40.0, 1.2)));
	}
	if (finish == FINISH_TRAVERTINE) {
		// Marble the colour of sand, in waves, dark where hands and rain ran.
		shine = 0.48;
		float wave = noise(vec2(at.y * 9.0 + 1.6 * noise(at.xz * 4.0 + at.y * 2.0), at.x * 0.8 + at.z * 0.6));
		vec3 pale = mix(vec3(0.275, 0.205, 0.140), vec3(0.385, 0.325, 0.250), wave);
		return pale * (0.86 + 0.2 * noise(at.xz * 11.0 + at.y * 5.0));
	}
	if (finish == FINISH_GRANITE) {
		shine = 0.30;
		float speck = mix(0.5, hash(floor(m * 90.0)), 1.0 - smoothstep(0.004, 0.02, pixel));
		return vec3(0.185, 0.106, 0.078) * (0.72 + 0.56 * speck) * (0.85 + 0.3 * noise(m * vec2(1.3, 0.7)));
	}
	if (finish == FINISH_BRONZE) {
		shine = 0.46;
		return mix(vec3(0.040, 0.042, 0.036), vec3(0.085, 0.125, 0.100), smoothstep(0.35, 0.9, noise(at.xz * 4.0 + at.y * 1.7)) * 0.7);
	}
	if (finish == FINISH_CARVED) {
		// Leaves and scrolls: no one reads them, but they catch the light.
		vec2 q = m * 3.4;
		float leaf = noise(q + noise(q * 1.7) * 1.6);
		float vein = abs(leaf - 0.5) * 2.0;
		sunk = (1.0 - vein) * 0.05 * near;
		return sand * 1.05 * mix(0.80, 0.55 + 0.62 * vein, near) * mix(stain, 1.0, 0.4);
	}
	if (finish == FINISH_FIGURE) {
		return sand * (0.86 + 0.24 * noise(at.xz * 2.3 + at.y * 1.9)) * mix(stain, 1.0, 0.3);
	}
	if (finish == FINISH_CUT) {
		return vec3(0.085, 0.058, 0.036);
	}
	if (finish == FINISH_SKYLIGHT) {
		shine = 0.25;
		return mix(vec3(0.215, 0.275, 0.235), vec3(0.10, 0.12, 0.11), max(lines(m.x, 0.8, 0.05, pixel), lines(m.y, 0.75, 0.04, pixel)));
	}
	shine = 0.55;
	float rib = lines(m.x, 1.0, 0.06, pixel);
	return vec3(0.120, 0.118, 0.110) * (0.8 + 0.35 * noise(vec2(m.x * 0.9, m.y * 0.4))) * (1.0 + 0.55 * rib) * (0.85 + 0.2 * stain);
}

// The golden lamps at the foot of every storey, and the light that comes through the
// glass round the hall.
// The tombs of east_looks.gdshaderinc begin here: nobody lights a cemetery.
const int FIRST_TOMB = 86;

vec3 monument_lamps(int finish, float up) {
	if (finish >= FIRST_TOMB) {
		return vec3(0.0);
	}
	// A lamp in the grass for each of them.
	float strong = finish == FINISH_BRONZE || finish == FINISH_FIGURE ? 1.6 : (finish == FINISH_MARBLE ? 0.55 : (finish >= FINISH_LIME ? 0.10 : 0.22));
	return vec3(1.0, 0.80, 0.52) * strong * clamp(0.8 - up, 0.05, 1.5);
}

vec3 theatre_lamps(int finish, float height, float up) {
	const vec4 STOREYS = vec4(1.0, 9.4, 20.4, 28.0);
	float lit = 0.10;
	for (int k = 0; k < 4; k++) {
		float over = height - STOREYS[k];
		lit += over > 0.0 ? (k == 1 ? 1.0 : 0.75) * exp(-over / 4.5) : 0.0;
	}
	if (finish == FINISH_SKYLIGHT) {
		return vec3(1.0, 0.93, 0.62) * 3.0;
	}
	return vec3(1.0, 0.66, 0.31) * lit * clamp(0.9 - up * 1.2, 0.05, 1.7);
}

// Windows, gates and shields of the theatre. `q` as `Lace` tells. The frame comes
// back in `solid`, with 1 for stone in `a`.
vec3 theatre_lace(int what, vec2 q, float soft, float night, out vec4 solid, out vec3 glow) {
	float open = 0.0;
	vec3 frame = vec3(0.095, 0.042, 0.022);
	vec3 glass = vec3(0.060, 0.050, 0.040);
	vec3 light = vec3(1.0, 0.56, 0.18);
	float strong = 0.9;
	solid.a = 0.0;
	float seen = 1.0 - smoothstep(0.02, 0.10, soft);
	if (what == LACE_PANES) {
		// Pale bars, a transom where the arch springs and panes that run up from it.
		frame = vec3(0.400, 0.360, 0.270);
		glass = mix(vec3(0.020, 0.024, 0.028), vec3(0.045, 0.050, 0.052), noise(q * 1.7));
		float edge = q.y > 0.0 ? 1.0 - length(q) : 1.0 - abs(q.x);
		float bar = min(edge - 0.07, abs(q.y) - 0.035);
		bar = min(bar, abs(q.x) - 0.03);
		bar = min(bar, abs(fract(q.y * 0.8 + 0.5) - 0.5) / 0.8 - (q.y < 0.0 ? 0.016 : -1.0));
		open = q.y > 0.0 ? min(min(edge - 0.07, abs(q.y) - 0.035), abs(q.x) - 0.03) : bar;
		light = vec3(1.0, 0.74, 0.42);
		strong = 0.55;
	} else if (what == LACE_SALON) {
		// A fan over a transom, then three leaves whose heads curve.
		float r = length(q);
		if (q.y > 0.03) {
			float bar = min(min(abs(r - 0.93), abs(r - 0.60)), abs(r - 0.24)) - 0.030;
			float spoke = abs(fract(atan(q.y, q.x) / 0.5236 + 0.5) - 0.5) * 0.5236 * r - 0.014;
			open = min(bar, r > 0.60 ? spoke : 1.0);
			// Coloured flowers between the bars.
			float petal = noise(vec2(atan(q.y, q.x) * 9.0, r * 13.0));
			glass = mix(glass, vec3(0.155, 0.062, 0.030), smoothstep(0.35, 0.65, petal) * seen);
			light = mix(light, vec3(0.75, 0.22, 0.08), smoothstep(0.35, 0.65, petal));
			strong = 0.55;
		} else {
			float curve = 0.10 * cos(q.x * 4.2);
			float bar = min(abs(abs(q.x) - 0.96), abs(abs(q.x) - 0.52)) - 0.034;
			bar = min(bar, min(abs(q.x) - 0.018, abs(q.y + 0.02) - 0.055));
			bar = min(bar, abs(q.y + 0.78 - curve) - 0.045);
			open = bar;
			if (q.y > -0.78 + curve) {
				float petal = noise(q * vec2(7.0, 11.0));
				glass = mix(glass, vec3(0.145, 0.070, 0.035), smoothstep(0.4, 0.65, petal) * seen);
				light = mix(light, vec3(0.85, 0.30, 0.10), smoothstep(0.4, 0.65, petal));
				strong = 0.55;
			} else {
				float lead = max(lines(q.x, 0.13, 0.006, soft), lines(q.y, 0.22, 0.006, soft));
				glass *= 1.0 - 0.6 * lead;
				light *= 1.0 - 0.6 * lead;
			}
		}
	} else if (what == LACE_GATE) {
		// Iron: a rim, uprights, two ovals with scrolls and a plate below.
		frame = vec3(0.022, 0.024, 0.024);
		float r = length(q);
		float edge = q.y > 0.0 ? abs(r - 0.95) : abs(abs(q.x) - 0.95);
		float bar = min(edge - 0.05, abs(q.y) - 0.045);
		bar = min(bar, abs(q.x) - (q.y < 0.0 ? 0.035 : 0.012));
		vec2 leaf = vec2(abs(q.x) - 0.48, q.y + 1.45);
		bar = min(bar, abs(length(leaf * vec2(1.0, 0.62)) - 0.24) - 0.022);
		bar = min(bar, abs(length(leaf * vec2(1.0, 0.62)) - 0.10) - 0.018);
		if (q.y < 0.0) {
			bar = min(bar, abs(abs(leaf.x) - 0.24) - 0.012);
			bar = min(bar, abs(leaf.x) - 0.012);
			bar = q.y < -2.75 ? 0.0 - 0.1 : bar;
		} else {
			vec2 curl = vec2(abs(q.x) - 0.36, q.y - 0.36);
			bar = min(bar, abs(length(curl) - 0.20) - 0.022);
		}
		open = bar;
		glass = vec3(0.035, 0.026, 0.018);
		strong = 0.7;
	} else if (what == LACE_PORCH) {
		// Leaded glass in the arch; below it one looks into the dark.
		frame = vec3(0.050, 0.044, 0.040);
		float r = length(q);
		if (q.y > -0.55) {
			float bar = min(abs(q.y + 0.50 - 0.16 * (1.0 - q.x * q.x)) - 0.05, (q.y > 0.0 ? abs(r - 0.96) : abs(abs(q.x) - 0.96)) - 0.04);
			bar = min(bar, abs(length(q - vec2(0.0, 0.1)) - 0.55) - 0.025);
			bar = min(bar, abs(fract(q.x * 3.0 + 0.5) - 0.5) / 3.0 - 0.010);
			open = bar;
			glass = mix(vec3(0.070, 0.055, 0.040), vec3(0.055, 0.085, 0.080), step(0.5, noise(q * 5.0)));
			strong = 0.5;
		} else {
			open = 1.0;
			glass = vec3(0.022, 0.017, 0.012);
			strong = 0.16 + 0.16 * smoothstep(-0.5, -3.5, q.y);
		}
	} else if (what == LACE_SASH) {
		frame = vec3(0.115, 0.060, 0.034);
		float bar = min(abs(abs(q.x) - 0.95), abs(q.x)) - 0.045;
		bar = min(bar, min(abs(q.y + 0.04), abs(q.y + 1.15)) - 0.05);
		bar = min(bar, q.y < -1.15 ? abs(fract((q.y + 1.15) / 1.05) - 0.5) * 1.05 - 0.5 + 0.025 : 1.0);
		open = bar;
		glass = vec3(0.026, 0.028, 0.030);
		light = vec3(1.0, 0.72, 0.38);
		strong = 0.28;
	} else if (what == LACE_SASHES || what == LACE_SHUTTERS) {
		if (what == LACE_SHUTTERS) {
			// Blue boards, open a hand wide.
			frame = vec3(0.020, 0.075, 0.240) * (0.75 + 0.35 * smoothstep(0.2, 0.8, abs(fract(q.y * 5.0) - 0.5) * 2.0));
			open = abs(q.x) < 0.14 ? 1.0 : -1.0;
			glass = vec3(0.014, 0.016, 0.020);
			strong = 0.0;
		} else {
			// Three panes across, two sashes one over the other.
			frame = vec3(0.620, 0.620, 0.590);
			float bar = min(abs(abs(q.x) - 0.33) - 0.030, abs(abs(q.x) - 0.96) - 0.05);
			bar = min(bar, abs(fract(q.y / 0.52 + 0.5) - 0.5) * 0.52 - 0.032);
			bar = min(bar, abs(q.y) - 0.07);
			open = bar;
			glass = mix(vec3(0.020, 0.030, 0.055), vec3(0.050, 0.085, 0.150), smoothstep(-2.6, 0.0, q.y));
			light = vec3(1.0, 0.74, 0.42);
			strong = 0.22;
		}
	} else if (what == LACE_PLANKS) {
		float plank = abs(fract(q.x * 3.0) - 0.5) * 2.0;
		frame = vec3(0.018, 0.066, 0.215) * mix(1.0, 0.45, smoothstep(0.86, 0.98, plank) * seen);
		frame *= 0.9 + 0.2 * noise(q * vec2(3.0, 0.8));
		open = -1.0;
	} else if (what == LACE_PANELS) {
		// Two leaves of dark wood in raised squares.
		vec2 leaf = vec2(fract(abs(q.x) * 1.0) - 0.5, fract(q.y / 0.68) - 0.5);
		float square = max(abs(leaf.x), abs(leaf.y));
		float raised = smoothstep(0.42, 0.34, square) + smoothstep(0.16, 0.10, abs(length(leaf) - 0.12));
		frame = mix(vec3(0.030, 0.015, 0.009), vec3(0.088, 0.044, 0.025), clamp(raised, 0.0, 1.0));
		frame *= abs(q.x) < 0.02 ? 0.4 : 1.0;
		open = -1.0;
	} else if (what == LACE_EYE) {
		open = min(min(abs(q.x), abs(q.y)) - 0.03, abs(length(q) - 0.95) - 0.05);
		glass = vec3(0.035, 0.036, 0.034);
		strong = 0.35;
	} else {
		// A shield with a lyre, all in bronze-brown on carved stone.
		float r = length(q);
		float lyre = min(abs(length((q - vec2(0.0, -0.05)) * vec2(1.25, 1.0)) - 0.34) - 0.045, max(abs(q.y - 0.32) - 0.03, abs(q.x) - 0.32));
		lyre = min(lyre, max(abs(abs(q.x) - 0.09) - 0.015, abs(q.y - 0.05) - 0.28));
		float leaf = noise(vec2(atan(q.y, q.x) * 7.0, r * 9.0));
		vec3 stone = vec3(0.330, 0.245, 0.155) * (0.6 + 0.6 * leaf);
		solid = vec4(mix(stone, vec3(0.070, 0.060, 0.045), smoothstep(soft, -soft, r - 0.70)), 1.0);
		solid.rgb = mix(solid.rgb, vec3(0.260, 0.200, 0.120), smoothstep(soft, -soft, lyre));
		glow = vec3(0.0);
		return solid.rgb;
	}
	float bars = smoothstep(soft, -soft, open);
	bars = mix(bars, 0.30, smoothstep(0.10, 0.35, soft));
	solid.rgb = frame;
	glow = light * strong * (1.0 - bars) * night;
	return mix(glass, frame, bars);
}
