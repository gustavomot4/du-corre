// The stadium of Itaquera, of `landmarks/arena.rs`: seats, grass, milk glass, the
// screen of louvres and white sheets. `detail` of `Trim::Ashlar` from 120 on. Change
// both together.

const int FIRST_ARENA = 120;
const int ARENA_SEATS = 120;
const int ARENA_GRASS = 121;
const int ARENA_MILK = 122;
const int ARENA_SCREEN = 123;
const int ARENA_PANELS = 124;
const int ARENA_ROOF = 125;
const int ARENA_CONCRETE = 126;
const int ARENA_DARK = 127;
const int ARENA_SKYLIGHT = 128;
const int ARENA_STEEL = 129;
// The station and its footbridge, beside it.
const int ARENA_RED = 130;
const int ARENA_YELLOW = 131;
const int ARENA_RIBBON = 132;
// The pitches of the quarter and its flights of steps, of `pitches.rs`.
const int PITCH_EARTH = 133;
const int PITCH_GRASS = 134;
const int PITCH_COURT = 135;
const int PITCH_LINES = 136;
const int STAIRS_PLAIN = 137;
const int STAIRS_PAINTED = 138;

// Of the pitch, in the frame of the building: middle and half of its size.
const vec2 ARENA_MIDDLE = vec2(151.6, 113.9);
const vec2 ARENA_HALF = vec2(34.1, 52.8);

float arena_line(float away, float pixel) {
	return within(abs(away), 0.06, pixel) * clamp(0.12 / max(pixel, 0.001), 0.0, 1.0);
}

// White lines of the game, 1 on them.
float arena_lines(vec2 q, float pixel) {
	vec2 a = abs(q);
	vec2 out_by = a - ARENA_HALF;
	float all = 0.0;
	if (max(out_by.x, out_by.y) < 0.1) {
		all = max(arena_line(out_by.x, pixel), arena_line(out_by.y, pixel));
		all = max(all, arena_line(q.y, pixel));
		all = max(all, arena_line(length(q) - 9.15, pixel));
		// Both ends at once.
		float deep = -out_by.y;
		vec2 areas = vec2(16.5, 5.5);
		vec2 halves = vec2(20.15, 9.16);
		for (int k = 0; k < 2; k++) {
			if (deep < areas[k] + 0.06 && a.x < halves[k] + 0.06) {
				all = max(all, max(arena_line(deep - areas[k], pixel), arena_line(a.x - halves[k], pixel)));
			}
		}
		float spot = length(vec2(q.x, deep - 11.0));
		all = max(all, within(spot, 0.11, pixel));
		all = max(all, deep > 16.5 ? arena_line(spot - 9.15, pixel) : 0.0);
	}
	return all;
}

// What the louvres show at night: broad bands of light that cross each other.
vec3 arena_show(vec2 m) {
	float t = TIME * 0.12;
	float a = 0.5 + 0.5 * sin(m.x * 0.075 + m.y * 0.16 - t * 5.0);
	float b = 0.5 + 0.5 * sin(m.x * 0.043 - m.y * 0.22 + t * 3.1);
	vec3 deep = vec3(0.02, 0.05, 0.22);
	vec3 bright = mix(vec3(0.10, 0.62, 0.95), vec3(1.0, 0.70, 0.24), smoothstep(0.35, 0.75, b));
	return mix(deep, bright, smoothstep(0.55, 0.95, a) * 0.85 + 0.15 * b);
}

// Metres from the middle of a pitch: worn where most of the running is, down the
// middle and in front of the goals.
float pitch_wear(vec2 m) {
	float down = exp(-m.y * m.y / 160.0);
	float round_it = exp(-dot(m, m) / 90.0);
	return clamp(0.55 * down + 0.6 * round_it + 0.9 * (noise(m * 0.16) - 0.5) + 0.35 * (noise(m * 0.7 + 9.0) - 0.5), 0.0, 1.0);
}

vec3 pitch_skin(int finish, vec2 m, float stain, float pixel, out float shine) {
	float grain = 1.0 - smoothstep(0.04, 0.3, pixel);
	shine = 0.95;
	if (finish == PITCH_EARTH || finish == PITCH_GRASS) {
		vec3 earth = mix(vec3(0.215, 0.105, 0.052), vec3(0.300, 0.172, 0.095), noise(m * 0.22));
		earth *= 0.90 + 0.18 * noise(m * 1.7) + 0.12 * (noise(m * 9.0) - 0.5) * grain;
		vec3 grass = mix(vec3(0.070, 0.115, 0.026), vec3(0.120, 0.150, 0.044), noise(m * 0.5 + 3.0));
		grass *= 0.86 + 0.24 * noise(m * 6.0) * grain + 0.12 * noise(m * 0.9);
		float worn = pitch_wear(m);
		float bare = finish == PITCH_EARTH ? smoothstep(0.02, 0.30, worn + 0.28) : smoothstep(0.42, 0.74, worn);
		return mix(grass, earth, bare);
	}
	if (finish == PITCH_COURT) {
		// Paint over a slab, green with a paler border, gone where the feet turn.
		vec3 paint_tone = mix(vec3(0.050, 0.150, 0.110), vec3(0.060, 0.120, 0.210), step(0.5, noise(vec2(3.7, 8.1))));
		vec3 slab = vec3(0.260, 0.255, 0.245) * (0.85 + 0.25 * noise(m * 0.8));
		shine = 0.8;
		return mix(paint_tone * (0.85 + 0.25 * noise(m * 0.6)), slab, 0.75 * smoothstep(0.52, 0.80, noise(m * 0.45) * 0.6 + pitch_wear(m) * 0.5));
	}
	if (finish == PITCH_LINES) {
		vec3 tone = vec3(0.460, 0.455, 0.440) * (0.78 + 0.30 * noise(m * vec2(1.1, 6.0)));
		shine = 0.7;
		return tone * mix(stain, 1.0, 0.5);
	}
	// Steps: y counts them, the riser in the first half of each.
	float row = floor(m.y);
	float riser = 1.0 - step(0.5, fract(m.y));
	vec3 slab = vec3(0.270, 0.262, 0.248) * (0.80 + 0.30 * noise(vec2(m.x * 1.6, row * 3.1))) * (0.92 + 0.12 * hash(vec2(row, 4.0)));
	shine = 0.9;
	if (finish == STAIRS_PAINTED) {
		// A band of colour a step, the way neighbours do it on a Sunday.
		int hue = int(mod(row, 6.0));
		vec3 band = hue == 0 ? vec3(0.42, 0.06, 0.04) : hue == 1 ? vec3(0.52, 0.22, 0.03) : hue == 2 ? vec3(0.54, 0.42, 0.05) : hue == 3 ? vec3(0.07, 0.27, 0.09) : hue == 4 ? vec3(0.05, 0.18, 0.42) : vec3(0.24, 0.08, 0.32);
		float chipped = smoothstep(0.62, 0.80, noise(vec2(m.x * 3.0, row * 5.3)));
		slab = mix(slab, band * (0.85 + 0.2 * noise(vec2(m.x, row))), riser * (1.0 - chipped));
	}
	return slab * mix(0.72, 1.0, max(1.0 - riser, float(finish == STAIRS_PAINTED)));
}

vec3 arena_skin(int finish, vec2 m, float stain, float pixel, out float shine, out float sunk, out vec3 lit) {
	shine = 0.6;
	sunk = 0.0;
	lit = vec3(0.0);
	if (finish >= PITCH_EARTH) {
		return pitch_skin(finish, m, stain, pixel, shine);
	}
	if (finish == ARENA_SEATS) {
		// A row each 80 cm on the slope: the white back, the seat and the dark step.
		const float ROW = 0.88;
		const float SEAT = 0.50;
		float row = floor(m.y / ROW);
		float y = fract(m.y / ROW);
		float seen = 1.0 - smoothstep(0.12, 0.45, pixel);
		float across = abs(fract(m.x / SEAT) - 0.5) * SEAT;
		float gap = smoothstep(0.20, 0.23, across);
		float chair = smoothstep(0.30, 0.36, y) * (1.0 - gap);
		// Stairs every eleven metres, and a landing now and then.
		float aisle = within(abs(mod(m.x + 5.5, 11.0) - 5.5), 0.62, pixel);
		vec3 step_tone = vec3(0.150, 0.150, 0.152);
		vec3 white = vec3(0.480, 0.486, 0.492) * (0.94 + 0.08 * hash(vec2(floor(m.x / SEAT), row)));
		vec3 near_tone = mix(step_tone * (0.6 + 0.6 * y), white * mix(0.72, 1.0, smoothstep(0.36, 0.8, y)), chair);
		vec3 far_tone = mix(step_tone, white, 0.56);
		vec3 tone = mix(far_tone, near_tone, seen);
		vec3 stairs = vec3(0.225, 0.222, 0.215) * (0.75 + 0.35 * mix(0.5, step(0.5, fract(m.y / 0.44)), seen));
		tone = mix(tone, stairs, aisle);
		sunk = 0.10 * (1.0 - chair) * seen;
		shine = 0.55;
		lit = tone * vec3(0.80, 0.92, 1.0) * 0.10;
		return tone;
	}
	if (finish == ARENA_GRASS) {
		vec2 q = m - ARENA_MIDDLE;
		// Mown to and fro across the pitch, in bands of five metres and a half.
		float band = step(0.5, fract(q.y / 10.56));
		vec3 tone = mix(vec3(0.060, 0.150, 0.026), vec3(0.082, 0.190, 0.036), band);
		tone *= 0.88 + 0.16 * noise(m * 0.35) + 0.14 * noise(m * 5.0) * (1.0 - smoothstep(0.1, 0.5, pixel));
		vec2 off = abs(q) - ARENA_HALF - vec2(3.6, 4.6);
		float round_it = smoothstep(-pixel, pixel, max(off.x, off.y));
		tone = mix(tone, vec3(0.100, 0.150, 0.095), round_it);
		tone = mix(tone, vec3(0.700), 0.9 * arena_lines(q, pixel));
		shine = 0.92;
		lit = tone * vec3(0.85, 0.95, 1.0) * 0.55;
		return tone;
	}
	if (finish == ARENA_MILK) {
		// Sheets of white glass three metres long, twelve rows of them, on thin steel.
		vec2 size = vec2(3.0, 21.8 / 12.0);
		vec2 q = vec2(m.x, m.y - 4.2);
		vec2 cell = floor(q / size);
		vec2 off = (0.5 - abs(fract(q / size) - 0.5)) * size;
		float seen = 1.0 - smoothstep(0.10, 0.45, pixel);
		float joint = seen * within(min(off.x, off.y), 0.035, pixel);
		float post = seen * within(off.x, 0.075, pixel);
		vec3 tone = vec3(0.400, 0.432, 0.448) * (0.965 + 0.05 * hash(cell));
		tone *= 0.97 + 0.05 * noise(m * 0.08);
		tone = mix(tone, vec3(0.150, 0.160, 0.168), max(joint, 0.7 * post));
		sunk = 0.03 * joint;
		shine = 0.12;
		// Lamps behind it wash it from below.
		lit = tone * vec3(0.78, 0.90, 1.0) * (0.42 + 0.50 * exp(-max(q.y, 0.0) * 0.12)) * (0.90 + 0.18 * hash(cell + 7.0));
		return tone;
	}
	if (finish == ARENA_SCREEN) {
		// Louvres of glass across the whole front, a hand and a half apart.
		float seen = 1.0 - smoothstep(0.05, 0.22, pixel);
		float y = fract(m.y / 0.46);
		float slat = mix(0.62, smoothstep(0.30, 0.38, y), seen);
		float post = (1.0 - smoothstep(0.15, 0.6, pixel)) * within((0.5 - abs(fract(m.x / 2.5) - 0.5)) * 2.5, 0.05, pixel);
		vec3 tone = mix(vec3(0.045, 0.050, 0.056), vec3(0.300, 0.325, 0.345), slat);
		tone *= 0.92 + 0.12 * hash(vec2(floor(m.x / 2.5), floor(m.y / 1.84)));
		tone = mix(tone, vec3(0.420), 0.8 * post);
		sunk = 0.12 * (1.0 - slat) * seen;
		shine = 0.22;
		lit = arena_show(m) * mix(0.35, 1.0, slat) * (1.0 - 0.7 * post) * 1.15;
		return tone;
	}
	if (finish == ARENA_DARK) {
		vec2 off = (0.5 - abs(fract(m / vec2(2.5, 4.2)) - 0.5)) * vec2(2.5, 4.2);
		float bar = within(min(off.x, off.y), 0.05, pixel) * clamp(0.10 / max(pixel, 0.001), 0.0, 1.0);
		vec2 cell = floor(m / vec2(2.5, 4.2));
		vec3 tone = mix(vec3(0.022, 0.028, 0.032) * (0.8 + 0.5 * hash(cell)), vec3(0.300), bar);
		shine = mix(0.10, 0.5, bar);
		lit = vec3(1.0, 0.86, 0.66) * (1.0 - bar) * (0.10 + 0.22 * step(0.45, hash(cell + 3.0)));
		return tone;
	}
	if (finish == ARENA_CONCRETE) {
		vec2 off = (0.5 - abs(fract(m / vec2(2.4, 1.2)) - 0.5)) * vec2(2.4, 1.2);
		float joint = within(min(off.x, off.y), 0.012, pixel) * clamp(0.03 / max(pixel, 0.001), 0.0, 1.0);
		vec3 tone = vec3(0.330, 0.325, 0.310) * (0.90 + 0.14 * hash(floor(m / vec2(2.4, 1.2)))) * (1.0 - 0.35 * joint);
		tone *= (0.84 + 0.26 * noise(vec2(m.x * 1.4, m.y * 0.25))) * mix(stain, 1.0, 0.4);
		shine = 0.88;
		lit = tone * vec3(0.95, 0.95, 1.0) * 0.12;
		return tone;
	}
	if (finish == ARENA_SKYLIGHT) {
		float rib = within((0.5 - abs(fract(m.y / 3.1) - 0.5)) * 3.1, 0.09, pixel);
		vec3 tone = mix(vec3(0.360, 0.420, 0.440), vec3(0.560), rib);
		shine = 0.18;
		lit = tone * vec3(0.75, 0.90, 1.0) * 0.30;
		return tone;
	}
	if (finish == ARENA_STEEL) {
		shine = 0.42;
		vec3 tone = vec3(0.600, 0.610, 0.615) * (0.94 + 0.08 * noise(m * 2.0));
		lit = tone * vec3(0.85, 0.94, 1.0) * 0.16;
		return tone;
	}
	if (finish == ARENA_RED) {
		// Sheets folded every hand and a half, faded where the sun is strongest.
		float seen = 1.0 - smoothstep(0.03, 0.14, pixel);
		float fold = abs(fract(m.x / 0.28) - 0.5) * 2.0;
		vec3 tone = vec3(0.520, 0.052, 0.022) * (0.90 + 0.16 * noise(m * vec2(0.4, 1.1)));
		tone *= mix(0.90, 0.68 + 0.42 * fold, seen);
		tone *= 1.0 - 0.35 * lines(m.x, 9.0, 0.03, pixel);
		sunk = 0.03 * (1.0 - fold) * seen;
		shine = 0.48;
		lit = tone * vec3(1.0, 0.85, 0.7) * 0.16;
		return tone * mix(stain, 1.0, 0.6);
	}
	if (finish == ARENA_YELLOW) {
		shine = 0.45;
		vec3 tone = vec3(0.560, 0.330, 0.030) * (0.85 + 0.2 * noise(m * 2.0));
		return tone * mix(stain, 1.0, 0.6);
	}
	if (finish == ARENA_RIBBON) {
		// A ribbon of panes with a pale bar each metre and a quarter.
		float bar = within((0.5 - abs(fract(m.x / 1.25) - 0.5)) * 1.25, 0.05, pixel) * clamp(0.10 / max(pixel, 0.001), 0.0, 1.0);
		float rail = within(abs(m.y - 2.1), 0.04, pixel);
		vec3 tone = mix(vec3(0.050, 0.060, 0.066), vec3(0.400), max(bar, rail));
		shine = mix(0.15, 0.6, bar);
		lit = vec3(0.90, 0.95, 1.0) * (1.0 - bar) * 0.38;
		return tone;
	}
	// White sheets: of the walls, wide ones; of the roof, one long piece after another.
	vec2 size = finish == ARENA_ROOF ? vec2(6.0, 24.0) : vec2(3.6, 1.35);
	vec2 off = (0.5 - abs(fract(m / size) - 0.5)) * size;
	float joint = within(min(off.x, off.y), finish == ARENA_ROOF ? 0.05 : 0.014, pixel) * clamp((finish == ARENA_ROOF ? 0.12 : 0.05) / max(pixel, 0.001), 0.0, 1.0);
	vec3 tone = vec3(0.500, 0.505, 0.505) * (0.965 + 0.05 * hash(floor(m / size)));
	// The rain draws the dust down.
	tone *= 1.0 - 0.07 * smoothstep(0.5, 0.95, noise(vec2(m.x * 0.35, m.y * 0.10)));
	tone *= 1.0 - (finish == ARENA_ROOF ? 0.18 : 0.42) * joint;
	shine = finish == ARENA_ROOF ? 0.62 : 0.34;
	sunk = 0.01 * joint;
	lit = tone * vec3(0.82, 0.92, 1.0) * (finish == ARENA_ROOF ? 0.05 : 0.22);
	return tone;
}
