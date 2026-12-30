// Stone, brick, zinc and iron of Estação da Luz and of the Pinacoteca, the ones of
// `landmarks/luz.rs` and `pinacoteca.rs`: `detail` of `Trim::Ashlar` from 47 on.
// Change both together. For trim.gdshader, after `hash`, `noise`, `lines` and
// `within`.

const int FIRST_STATION = 47;
const int LUZ_STONE = 47;
const int LUZ_BRICK = 48;
const int LUZ_ZINC = 49;
const int SHED_ROOF = 50;
const int SHED_GLASS = 51;
const int SHED_SCREEN = 52;
const int SHED_IRON = 53;
const int QUAY_FLOOR = 54;
const int TRACK_BED = 55;
const int CUTTING_BRICK = 56;
const int TRAIN_SIDE = 57;
const int SHED_LINING = 58;
const int PINA_BRICK = 59;
const int PINA_PLASTER = 60;
const int PINA_STONE = 61;
const int PINA_GLASS = 62;
const int PINA_PANE = 63;

// Courses of brick: how much is joint, and the tone of each.
vec2 bricks(vec2 m, float pixel) {
	vec2 size = vec2(0.24, 0.075);
	vec2 c = m / size;
	c.x += 0.5 * mod(floor(c.y), 2.0);
	vec2 rim = (0.5 - abs(fract(c) - 0.5)) * size;
	float close = 1.0 - smoothstep(0.012, 0.05, pixel);
	float joint = within(min(rim.x, rim.y), 0.006, pixel) * close;
	return vec2(joint, mix(0.5, hash(floor(c)), close));
}

vec3 station_skin(int finish, vec2 m, float stain, float pixel, out float shine, out float sunk, out vec3 lit) {
	shine = 0.84;
	sunk = 0.0;
	lit = vec3(0.0);
	float soot = mix(stain, 1.0, 0.45);
	float run = 0.84 + 0.22 * noise(vec2(m.x * 1.1, m.y * 0.07)) + 0.06 * noise(m * 2.3);
	const vec3 FLOOD = vec3(1.0, 0.74, 0.42);
	if (finish == LUZ_STONE) {
		vec3 stone = vec3(0.520, 0.425, 0.252) * run * soot;
		float groove = lines(m.y, 0.48, 0.014, pixel);
		sunk = 0.012 * groove;
		stone *= 1.0 - 0.20 * groove;
		lit = stone * FLOOD * 0.34;
		return stone;
	}
	if (finish == LUZ_BRICK || finish == CUTTING_BRICK || finish == PINA_BRICK) {
		vec2 b = bricks(m, pixel);
		vec3 low = vec3(0.225, 0.082, 0.045);
		vec3 high = vec3(0.330, 0.130, 0.072);
		vec3 lime = vec3(0.330, 0.250, 0.180);
		if (finish == CUTTING_BRICK) {
			low = vec3(0.150, 0.058, 0.036);
			high = vec3(0.225, 0.090, 0.055);
			lime = vec3(0.150, 0.125, 0.105);
			run *= 0.75 + 0.35 * noise(vec2(m.x * 0.35, m.y * 0.5));
		} else if (finish == PINA_BRICK) {
			// Never plastered, though it was meant to be: every tone the kiln gave.
			low = vec3(0.235, 0.112, 0.066);
			high = vec3(0.470, 0.272, 0.165);
			lime = vec3(0.330, 0.275, 0.205);
		}
		vec3 clay = mix(mix(low, high, b.y), lime, 0.75 * b.x) * run * soot;
		sunk = 0.008 * b.x;
		shine = 0.9;
		lit = clay * FLOOD * (finish == CUTTING_BRICK ? 0.03 : 0.30);
		return clay;
	}
	if (finish == LUZ_ZINC) {
		float seam = max(lines(m.x, 0.62, 0.022, pixel), 0.5 * lines(m.y, 2.1, 0.02, pixel));
		vec3 zinc = vec3(0.092, 0.104, 0.118) * (0.8 + 0.4 * noise(m * vec2(0.9, 0.3)));
		shine = 0.55;
		sunk = -0.02 * seam;
		return zinc * (1.0 - 0.22 * seam) * soot;
	}
	if (finish == SHED_ROOF) {
		// Long sheets, a rib of the frame every ten metres, and years of soot.
		float wave = 0.5 + 0.5 * sin(m.x * 6.2832 / 0.19);
		wave = mix(wave, 0.5, smoothstep(0.03, 0.10, pixel));
		float lap = lines(m.y, 2.4, 0.03, pixel);
		float rib = lines(m.x, 9.68, 0.12, pixel);
		vec3 sheet = vec3(0.060, 0.062, 0.066) * (0.75 + 0.5 * noise(m * vec2(0.25, 0.9)));
		sheet = mix(sheet, vec3(0.085, 0.052, 0.036), 0.6 * smoothstep(0.55, 0.8, noise(m * vec2(0.4, 0.12) + 7.0)));
		shine = 0.6;
		sunk = 0.01 * wave;
		return sheet * (0.88 + 0.2 * wave) * (1.0 - 0.3 * lap) * (1.0 + 0.25 * rib);
	}
	if (finish == SHED_GLASS) {
		float bar = max(lines(m.x, 0.61, 0.045, pixel), lines(m.y, 1.8, 0.05, pixel));
		vec3 pane = vec3(0.300, 0.325, 0.315) * (0.55 + 0.5 * noise(m * vec2(0.7, 1.3)));
		shine = mix(0.22, 0.7, bar);
		lit = vec3(1.0, 0.80, 0.52) * 0.20 * (1.0 - bar);
		return mix(pane, vec3(0.062, 0.048, 0.042), bar);
	}
	if (finish == SHED_SCREEN) {
		// Upright bars close to each other, three heavy ones across.
		float thin = lines(m.x, 0.62, 0.05, pixel);
		float thick = max(lines(m.x + 1.55, 3.1, 0.13, pixel), lines(m.y, 2.35, 0.09, pixel));
		float bar = max(thin, thick);
		vec3 pane = vec3(0.080, 0.086, 0.090) * (0.6 + 0.8 * hash(floor(vec2(m.x / 0.62, m.y / 2.35))));
		shine = mix(0.2, 0.7, bar);
		lit = vec3(1.0, 0.76, 0.45) * 0.34 * (1.0 - bar);
		return mix(pane, vec3(0.100, 0.046, 0.030), bar);
	}
	if (finish == SHED_IRON) {
		shine = 0.55;
		return vec3(0.105, 0.046, 0.029) * (0.75 + 0.45 * noise(m * 1.9)) * soot;
	}
	if (finish == SHED_LINING) {
		float board = lines(m.y, 0.16, 0.012, pixel);
		vec3 wood = vec3(0.215, 0.140, 0.078) * (0.72 + 0.45 * noise(m * vec2(0.3, 5.0)));
		lit = wood * vec3(1.0, 0.8, 0.55) * 0.35;
		return wood * (1.0 - 0.35 * board);
	}
	if (finish == QUAY_FLOOR) {
		vec2 tile = floor(m / 0.60);
		float joint = max(lines(m.x, 0.60, 0.006, pixel), lines(m.y, 0.60, 0.006, pixel));
		vec3 slab = mix(vec3(0.190, 0.186, 0.178), vec3(0.240, 0.235, 0.224), hash(tile));
		shine = 0.7;
		lit = slab * vec3(1.0, 0.85, 0.65) * 0.05;
		return slab * (0.8 + 0.3 * noise(m * 0.6)) * (1.0 - 0.35 * joint);
	}
	if (finish == TRACK_BED) {
		// Sleepers across, stones between and beside them.
		float along = abs(fract(m.x / 0.62) - 0.5) * 0.62;
		float tie = within(along, 0.13, pixel) * within(abs(m.y), 1.35, pixel);
		vec2 grit = floor(m / 0.055);
		float stone = mix(hash(grit), 0.5, smoothstep(0.02, 0.08, pixel));
		vec3 bed = vec3(0.108, 0.094, 0.082) * (0.55 + 0.9 * stone);
		bed = mix(bed, vec3(0.105, 0.060, 0.038), 0.5 * within(abs(abs(m.y) - 0.835), 0.22, pixel));
		vec3 beam = vec3(0.175, 0.170, 0.160) * (0.8 + 0.3 * noise(m * 4.0));
		sunk = mix(0.03 * (1.0 - stone), 0.0, tie);
		return mix(bed, beam, tie);
	}
	if (finish == TRAIN_SIDE) {
		// Four double doors a side, windows between them, a red band above and below.
		float x = mod(m.x, 5.0);
		float door = within(abs(x - 2.5), 0.78, pixel);
		float leaf = within(abs(x - 2.5), 0.02, pixel);
		float pane = within(max(abs(m.y - 1.75) - 0.42, door > 0.5 ? abs(abs(x - 2.5) - 0.40) - 0.25 : abs(abs(x - 2.5) - 1.62) - 0.62), 0.0, pixel);
		vec3 paint = m.y < 0.72 || m.y > 2.38 ? vec3(0.330, 0.018, 0.020) : vec3(0.470, 0.465, 0.450);
		paint = mix(paint, vec3(0.360, 0.022, 0.024), door);
		paint *= 1.0 - 0.6 * max(leaf, within(abs(abs(x - 2.5) - 0.79), 0.015, pixel));
		shine = mix(0.38, 0.12, pane);
		lit = vec3(0.86, 0.94, 1.0) * 0.75 * pane;
		return mix(paint, vec3(0.022, 0.026, 0.030), pane);
	}
	if (finish == PINA_GLASS) {
		float bar = max(lines(m.x, 1.55, 0.05, pixel), lines(m.y, 1.2, 0.05, pixel));
		vec3 pane = vec3(0.240, 0.262, 0.262) * (0.7 + 0.4 * noise(m * 0.7));
		shine = mix(0.15, 0.6, bar);
		lit = vec3(1.0, 0.86, 0.62) * 0.22 * (1.0 - bar);
		return mix(pane, vec3(0.300, 0.300, 0.292), bar);
	}
	if (finish == PINA_PANE) {
		// One sheet of dark glass in a thin frame, as it has been since 1998.
		vec3 pane = mix(vec3(0.018, 0.024, 0.030), vec3(0.052, 0.066, 0.080), smoothstep(0.2, 0.9, noise(m * vec2(0.8, 0.35))));
		shine = 0.08;
		lit = vec3(1.0, 0.82, 0.55) * 0.32 * step(0.35, hash(floor(m / vec2(7.0, 40.0)) + 4.0));
		return pane;
	}
	if (finish == PINA_STONE) {
		vec3 stone = vec3(0.262, 0.248, 0.218) * run * soot;
		stone *= 0.72 + 0.45 * noise(m * vec2(1.6, 0.6));
		lit = stone * FLOOD * 0.20;
		return stone;
	}
	// The plaster at the back of the loggias.
	vec3 plaster = vec3(0.560, 0.535, 0.470) * (0.9 + 0.12 * noise(m * 0.8)) * soot;
	float panel = lines(m.x, 1.15, 0.05, pixel);
	lit = plaster * vec3(1.0, 0.70, 0.36) * 0.60;
	return plaster * (1.0 - 0.16 * panel);
}
