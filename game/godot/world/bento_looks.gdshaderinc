// Render, granite, slabs of stone, terracotta and gold of the Mosteiro de São Bento,
// the ones of `landmarks/bento.rs` and `landmarks/abbey.rs`: `detail` of
// `Trim::Ashlar` from 100 on. Change them together.
// For trim.gdshader, after `hash`, `noise` and `lines`.

const int FIRST_BENTO = 100;
const int BENTO_RENDER = 100;
const int BENTO_GRANITE = 101;
const int BENTO_STONE = 102;
const int BENTO_SLABS = 103;
const int BENTO_CLAY = 104;
const int BENTO_GOLD = 105;
const int BENTO_LEADED = 106;
const int BENTO_FLOOR = 107;
const int BENTO_PANES = 108;
// The dial and the iron of the clock of the Edifício João Brícola, in
// `landmarks/bricola.rs`, and the number of that house.
const int BRICOLA_ENAMEL = 109;
const int BRICOLA_IRON = 110;
const int BRICOLA_FOOT = 66;

vec3 bento_skin(int finish, vec2 m, float stain, float pixel, out float shine, out float sunk, out vec3 lit) {
	shine = 0.86;
	sunk = 0.0;
	lit = vec3(0.0);
	float soot = mix(stain, 1.0, 0.45);
	float run = 0.82 + 0.22 * noise(vec2(m.x * 1.3, m.y * 0.09)) + 0.10 * noise(m * 1.7);
	const vec3 FLOOD = vec3(1.0, 0.74, 0.42);
	if (finish == BENTO_RENDER) {
		// Roughcast, with grains one sees from near.
		float seen = 1.0 - smoothstep(0.004, 0.020, pixel);
		vec3 wall = vec3(0.315, 0.232, 0.138) * run * soot;
		wall *= 1.0 + 0.22 * seen * (noise(m * 38.0) - 0.5);
		lit = wall * FLOOD * 0.62;
		return wall;
	}
	if (finish == BENTO_GRANITE) {
		// Courses of two heights, stones of many lengths.
		float row = floor(m.y / 0.52);
		float wide = 0.80 + 0.55 * hash(vec2(row, 5.0));
		vec2 c = vec2(m.x / wide + 0.5 * mod(row, 2.0), m.y / 0.52);
		vec2 rim = (0.5 - abs(fract(c) - 0.5)) * vec2(wide, 0.52);
		float seen = 1.0 - smoothstep(0.05, 0.20, pixel);
		float joint = seen * (1.0 - smoothstep(0.006, 0.014 + pixel, min(rim.x, rim.y)));
		float luck = mix(0.5, hash(floor(c) + 31.0), seen);
		vec3 stone = mix(vec3(0.330, 0.308, 0.268), vec3(0.400, 0.376, 0.330), luck) * run * soot;
		stone *= 1.0 + 0.16 * (1.0 - smoothstep(0.003, 0.012, pixel)) * (noise(m * 60.0) - 0.5);
		sunk = 0.006 * joint;
		lit = stone * FLOOD * 0.34;
		return stone * (1.0 - 0.24 * joint);
	}
	if (finish == BENTO_STONE) {
		vec3 stone = vec3(0.372, 0.350, 0.306) * run * soot;
		lit = stone * FLOOD * 0.36;
		return stone;
	}
	if (finish == BENTO_SLABS) {
		// The pyramids of the towers: steps of large slabs, lichen between them.
		vec2 c = vec2(m.x / 0.85, m.y / 0.62);
		c.x += 0.5 * mod(floor(c.y), 2.0);
		float edge = fract(c.y) * 0.62;
		float seen = 1.0 - smoothstep(0.05, 0.25, pixel);
		float lip = seen * (1.0 - smoothstep(0.03, 0.09 + pixel, edge));
		float side = seen * (1.0 - smoothstep(0.008, 0.02 + pixel, (0.5 - abs(fract(c.x) - 0.5)) * 0.85));
		vec3 slab = mix(vec3(0.130, 0.120, 0.102), vec3(0.210, 0.196, 0.168), mix(0.5, hash(floor(c) + 8.0), seen));
		slab = mix(slab, vec3(0.120, 0.112, 0.092), 0.45 * smoothstep(0.50, 0.85, noise(m * 0.6)));
		sunk = 0.05 * lip;
		lit = slab * FLOOD * 0.22;
		return slab * (1.0 - 0.45 * max(lip, side));
	}
	if (finish == BENTO_CLAY) {
		vec3 clay = vec3(0.420, 0.170, 0.075) * (0.75 + 0.5 * noise(m * 9.0)) * soot;
		lit = clay * FLOOD * 0.6;
		return clay;
	}
	if (finish == BENTO_GOLD) {
		shine = 0.38;
		vec3 gold = vec3(0.560, 0.385, 0.120) * (0.75 + 0.45 * noise(m * 6.0));
		lit = gold * FLOOD * 0.6;
		return gold;
	}
	if (finish == BRICOLA_IRON) {
		shine = 0.5;
		return vec3(0.022, 0.022, 0.024);
	}
	if (finish == BRICOLA_ENAMEL) {
		shine = 0.35;
		vec3 white = vec3(0.780, 0.790, 0.780) * mix(soot, 1.0, 0.6);
		lit = white * vec3(1.0, 0.95, 0.84) * 0.8;
		return white;
	}
	if (finish == BENTO_LEADED || finish == BENTO_PANES) {
		vec2 cell = vec2(0.24, 0.30);
		float bar = max(lines(m.x, cell.x, 0.018, pixel), lines(m.y, cell.y, 0.018, pixel));
		vec3 pane = vec3(0.036, 0.040, 0.044) * (0.6 + 0.8 * hash(floor(m / cell) + 3.0));
		shine = mix(0.18, 0.6, bar);
		float luck = hash(floor(m / (cell * 3.0)) + 41.0);
		vec3 stained = luck < 0.4 ? vec3(0.90, 0.60, 0.22) : (luck < 0.7 ? vec3(0.70, 0.26, 0.16) : vec3(0.26, 0.40, 0.66));
		if (finish == BENTO_PANES) {
			stained = vec3(1.0, 0.72, 0.38) * (0.5 + luck);
		}
		lit = stained * 0.34 * (1.0 - bar);
		return mix(pane, vec3(0.055, 0.055, 0.052), bar);
	}
	// The floor of the square, where the trench of the metro cuts it.
	vec2 c = m / vec2(0.90, 0.60);
	c.x += 0.5 * mod(floor(c.y), 2.0);
	vec2 rim = (0.5 - abs(fract(c) - 0.5)) * vec2(0.90, 0.60);
	float seen = 1.0 - smoothstep(0.02, 0.12, pixel);
	float joint = seen * (1.0 - smoothstep(0.004, 0.010 + pixel, min(rim.x, rim.y)));
	vec3 slab = mix(vec3(0.150, 0.148, 0.142), vec3(0.205, 0.202, 0.192), mix(0.5, hash(floor(c)), seen));
	shine = 0.8;
	return slab * (0.8 + 0.35 * noise(m * 0.35)) * (1.0 - 0.4 * joint);
}
