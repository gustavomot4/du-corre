// The stone, the windows and the light of the Catedral da Sé, for trim.gdshader. The
// numbers are those of `Lace` in tools/osm-import/src/landmarks/cathedral.rs. After
// building_style.gdshaderinc.

/// Seed of the cathedral: its number in `Landmark`.
const int CATHEDRAL = 16;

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

// The colours of old glass: panes a hand wide, blue and red with some gold.
vec3 stained(vec2 m, float seed) {
	const vec3 PANES[6] = {vec3(0.05, 0.12, 0.50), vec3(0.42, 0.04, 0.05), vec3(0.06, 0.20, 0.42), vec3(0.62, 0.38, 0.06), vec3(0.04, 0.26, 0.14), vec3(0.30, 0.30, 0.34)};
	return PANES[int(hash(floor(m) + seed) * 5.99)];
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
