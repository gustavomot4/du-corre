// What the Radial Leste builds of its own: the Platina 220 of `landmarks/platina.rs`,
// the malls of `landmarks/tatuape.rs` and the tombs of `graves.rs`. `detail` of
// `Trim::Ashlar` from 80 on; the ones below are of station_looks and tower_looks.
// Change both together.

const int FIRST_EAST = 80;
const int PLATINA_WHITE = 80;
const int PLATINA_FRONT = 81;
const int PLATINA_OFFICES = 82;
const int PLATINA_FLATS = 83;
const int MALL_STRIPES = 84;
const int MALL_TERRACOTTA = 85;
const int TOMB_DARK = FIRST_TOMB;
const int TOMB_GREY = 87;
const int TOMB_BROWN = 88;
const int TOMB_RENDER = 89;
const int CHAPEL_FRONT = 90;

// Someone still at work, or a lobby left on: warm or cold, one room each.
vec3 lit_room(vec2 room, float part) {
	float chance = hash(room + 11.0);
	vec3 lamp = mix(vec3(1.0, 0.70, 0.38), vec3(0.82, 0.92, 1.0), step(0.6, hash(room + 5.0)));
	return chance < part ? lamp * (0.25 + 0.55 * hash(room + 2.0)) : vec3(0.0);
}

vec3 east_skin(int finish, vec2 m, float stain, float pixel, out float shine, out float sunk, out vec3 lit) {
	shine = 0.84;
	sunk = 0.0;
	lit = vec3(0.0);
	if (finish >= TOMB_DARK) {
		// Sixteen metres of sheet for each tomb: its tone, and what the rain left on it.
		float own = hash(vec2(floor((m.x + 8.0) / 16.0), 5.0));
		vec2 q = vec2(mod(m.x + 8.0, 16.0) - 8.0, m.y);
		float grain = 0.86 + 0.28 * noise(m * 38.0);
		float moss = smoothstep(0.45, 0.85, noise(m * 1.7 + own * 40.0)) * (0.35 + 0.65 * own);
		vec3 tone = mix(vec3(0.030, 0.031, 0.034), vec3(0.075, 0.072, 0.070), own);
		shine = mix(0.28, 0.75, moss);
		if (finish == TOMB_GREY) {
			tone = mix(vec3(0.165, 0.163, 0.158), vec3(0.300, 0.292, 0.278), own);
			shine = mix(0.45, 0.85, moss);
		} else if (finish == TOMB_BROWN) {
			tone = mix(vec3(0.120, 0.058, 0.040), vec3(0.215, 0.135, 0.098), own);
			shine = mix(0.34, 0.80, moss);
		} else if (finish != TOMB_DARK) {
			tone = mix(vec3(0.300, 0.285, 0.255), vec3(0.520, 0.500, 0.455), own);
			tone *= 0.72 + 0.34 * noise(vec2(m.x * 3.0, m.y * 0.4));
			grain = 1.0;
			shine = 0.92;
		}
		tone = mix(tone, vec3(0.085, 0.088, 0.066), 0.45 * moss) * grain;
		if (finish == CHAPEL_FRONT) {
			// An iron door with a cross in it, and a step.
			vec2 low = q - vec2(-0.42, 0.10);
			vec2 high = vec2(0.42, 1.95) - q;
			float door = smoothstep(-pixel, pixel, min(min(low.x, low.y), min(high.x, high.y)));
			float bar = max(within(abs(q.x), 0.03, pixel), max(within(abs(q.y - 1.35), 0.03, pixel), lines(q.x, 0.14, 0.018, pixel)));
			tone = mix(tone, mix(vec3(0.010), vec3(0.052, 0.050, 0.046), bar), door);
			sunk = 0.05 * door * (1.0 - bar);
		}
		return tone * mix(stain, 1.0, 0.7);
	}
	if (finish == MALL_STRIPES || finish == MALL_TERRACOTTA) {
		vec3 clay = vec3(0.365, 0.128, 0.062);
		vec3 tone = clay;
		float seam = max(lines(m.x, 3.0, 0.03, pixel), lines(m.y, 1.5, 0.02, pixel));
		if (finish == MALL_STRIPES) {
			// Precast pieces: cream, with a pink stripe in each metre and a half.
			float y = fract(m.y / 1.5) * 1.5;
			tone = mix(vec3(0.520, 0.440, 0.330), vec3(0.480, 0.265, 0.175), smoothstep(-pixel, pixel, y - 0.95));
			// Four round louvres now and then, high on the wall.
			vec2 at = vec2(mod(m.x, 16.0) - 8.0, m.y - 14.6);
			vec2 one = vec2(abs(at.x) - 1.05, abs(at.y) - 1.05);
			float disc = 1.0 - smoothstep(0.82 - pixel, 0.82 + pixel, length(one));
			float slat = lines(m.y, 0.26, 0.10, pixel);
			tone = mix(tone, mix(vec3(0.055), vec3(0.150), slat), disc);
			sunk = 0.08 * disc;
			seam *= 1.0 - disc;
		}
		tone *= (0.92 + 0.12 * hash(floor(m / vec2(3.0, 1.5)))) * (1.0 - 0.30 * seam) * mix(stain, 1.0, 0.5);
		shine = 0.88;
		return tone;
	}
	// Dry stone with square holes: strewn at will on the blade, in rows elsewhere.
	vec2 size = finish == PLATINA_OFFICES ? vec2(4.10, 3.45) : (finish == PLATINA_FLATS ? vec2(2.36, 3.05) : vec2(2.40, 3.30));
	vec2 cell = floor(m / size);
	vec2 q = m - cell * size;
	vec4 hole = vec4(0.35, 0.95, size.x - 0.35, 2.70);
	bool open = m.y > (finish == PLATINA_OFFICES ? 9.0 : 5.0);
	if (finish == PLATINA_FLATS) {
		hole = vec4(0.62, 1.00, 1.74, 2.45);
	} else if (finish != PLATINA_OFFICES) {
		float kind = hash(cell * 1.37 + 3.0);
		hole = kind < 0.42 ? vec4(0.10, 0.55, 2.30, 2.55) : (kind < 0.72 ? vec4(0.55, 0.85, 1.45, 2.50) : vec4(1.35, 0.85, 1.95, 2.50));
		open = open && kind < 0.88 && m.y < 167.0;
		open = open && !(finish == PLATINA_FRONT && m.y > 86.0 && m.x > 7.5 && m.x < 23.5);
	}
	float in_hole = 0.0;
	if (open) {
		vec2 low = q - hole.xy;
		vec2 high = hole.zw - q;
		in_hole = smoothstep(-pixel, pixel, min(min(low.x, low.y), min(high.x, high.y)));
	}
	// The light comes from above: the head of the hole keeps its glass in the dark.
	float shade = smoothstep(0.0, 0.55, hole.w - q.y);
	float glass = step(0.35, hash(cell + 8.0));
	vec3 pane = mix(vec3(0.014, 0.016, 0.018), mix(vec3(0.030, 0.045, 0.055), vec3(0.085, 0.080, 0.070), glass), shade);
	pane = mix(pane, vec3(0.055), within(abs(q.x - 0.5 * (hole.x + hole.z)), 0.03, pixel) * shade);
	vec3 stone = vec3(0.575, 0.555, 0.510);
	if (finish == PLATINA_OFFICES) {
		stone = vec3(0.098, 0.086, 0.076);
	} else if (finish == PLATINA_FLATS) {
		stone = vec3(0.300, 0.290, 0.270);
	}
	float joint = max(lines(m.y, 0.62, 0.012, pixel), lines(m.x + 0.6 * mod(floor(m.y / 0.62), 2.0), 1.2, 0.012, pixel));
	stone *= (0.93 + 0.10 * hash(floor(m / vec2(1.2, 0.62)))) * (1.0 - 0.22 * joint) * mix(stain, 1.0, 0.75);
	sunk = 0.06 * in_hole;
	shine = mix(0.75, 0.18, in_hole * shade);
	lit = lit_room(cell + float(finish), finish == PLATINA_OFFICES ? 0.18 : 0.30) * in_hole * shade;
	return mix(stone, pane, in_hole);
}
