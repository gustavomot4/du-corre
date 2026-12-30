// Stone, iron and glass of Estação Júlio Prestes and the red brick of the offices
// beside it, the ones of `landmarks/julio.rs` and `osorio.rs`: `detail` of
// `Trim::Ashlar` from 64 on. Change both together. For trim.gdshader, after
// station_looks.gdshaderinc, which has `bricks`.

const int FIRST_JULIO = 64;
const int JULIO_STONE = 64;
const int JULIO_BANDED = 65;
const int JULIO_GRANITE = 66;
const int JULIO_PANES = 67;
const int JULIO_ROOF = 68;
const int OSORIO_BRICK = 69;
const int OSORIO_STONE = 70;
const int OSORIO_PANES = 71;

vec3 julio_skin(int finish, vec2 m, float stain, float pixel, out float shine, out float sunk, out vec3 lit) {
	shine = 0.82;
	sunk = 0.0;
	lit = vec3(0.0);
	float soot = mix(stain, 1.0, 0.40);
	float run = 0.86 + 0.20 * noise(vec2(m.x * 1.2, m.y * 0.08)) + 0.06 * noise(m * 2.1);
	const vec3 FLOOD = vec3(1.0, 0.80, 0.52);
	if (finish == JULIO_STONE || finish == JULIO_BANDED) {
		vec3 stone = vec3(0.500, 0.445, 0.335) * run * soot;
		// Artificial stone in courses; in the piers and at the street they are deep.
		bool banded = finish == JULIO_BANDED;
		float tall = banded ? 0.78 : 1.10;
		float groove = lines(m.y, tall, banded ? 0.050 : 0.008, pixel);
		float side = lines(m.x + 0.6 * mod(floor(m.y / tall), 2.0), 1.20, 0.006, pixel);
		sunk = banded ? 0.045 * groove : 0.004 * max(groove, side);
		stone *= 1.0 - (banded ? 0.52 : 0.14) * groove;
		stone *= 1.0 - 0.10 * side;
		lit = stone * FLOOD * (banded ? 0.30 : 0.38);
		return stone;
	}
	if (finish == JULIO_GRANITE) {
		vec3 stone = mix(vec3(0.135, 0.086, 0.066), vec3(0.205, 0.140, 0.110), noise(m * 9.0));
		float joint = max(lines(m.x, 1.40, 0.006, pixel), lines(m.y, 0.70, 0.006, pixel));
		shine = 0.42;
		lit = stone * FLOOD * 0.12;
		return stone * (1.0 - 0.4 * joint) * run;
	}
	if (finish == JULIO_PANES || finish == OSORIO_PANES) {
		bool red = finish == OSORIO_PANES;
		vec2 cell = red ? vec2(0.55, 0.52) : vec2(0.52, 0.46);
		float bar = max(lines(m.x, cell.x, red ? 0.050 : 0.034, pixel), lines(m.y, cell.y, red ? 0.045 : 0.030, pixel));
		float luck = hash(floor(m / cell) + 3.0);
		vec3 pane = vec3(0.030, 0.036, 0.042) * (0.6 + 0.9 * luck);
		vec3 frame = red ? vec3(0.520, 0.510, 0.480) : vec3(0.052, 0.056, 0.058);
		shine = mix(0.12, 0.6, bar);
		float room = step(0.42, hash(floor(m / vec2(9.0, 4.2)) + 11.0));
		lit = vec3(1.0, 0.80, 0.50) * 0.42 * room * (1.0 - bar);
		return mix(pane, frame, bar);
	}
	if (finish == JULIO_ROOF) {
		float seam = lines(m.x, 1.05, 0.03, pixel);
		vec3 felt = vec3(0.205, 0.200, 0.190) * (0.75 + 0.4 * noise(m * 0.35));
		return felt * (1.0 - 0.25 * seam);
	}
	if (finish == OSORIO_BRICK) {
		vec2 b = bricks(m, pixel);
		vec3 clay = mix(vec3(0.300, 0.080, 0.045), vec3(0.430, 0.130, 0.075), b.y);
		clay = mix(clay, vec3(0.330, 0.170, 0.115), 0.65 * b.x) * run * soot;
		sunk = 0.006 * b.x;
		shine = 0.88;
		lit = clay * FLOOD * 0.26;
		return clay;
	}
	vec3 stone = vec3(0.400, 0.345, 0.255) * run * soot;
	lit = stone * FLOOD * 0.22;
	return stone;
}
