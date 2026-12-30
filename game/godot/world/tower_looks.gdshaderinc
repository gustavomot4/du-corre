// Glass and concrete of the towers round the Copan, the ones of
// `landmarks/towers.rs`: `detail` of `Trim::Ashlar` from 28 on. Change both together.

const int FIRST_TOWER = 28;
const int TOWER_GLASS = 28;
const int TOWER_LOUVRES = 29;
const int TOWER_CREAM = 30;
const int TOWER_WHITE = 31;
const int TOWER_CONCRETE = 32;
const int TOWER_BAYS = 34;
const int TOWER_SQUARES = 35;
const float GLASS_STOREY_M = 3.30;
const float HOTEL_STOREY_M = 2.95;
// Of the Edifício Itália: 38 floors between its bands, and its ribs.
const float LENS_STOREY_M = 3.437;
const float LENS_RIB_M = 1.25;

// Someone still at work, or a lobby left on: warm or cold, one room each.
vec3 lit_room(vec2 room, float part) {
	float chance = hash(room + 11.0);
	vec3 lamp = mix(vec3(1.0, 0.70, 0.38), vec3(0.82, 0.92, 1.0), step(0.6, hash(room + 5.0)));
	return chance < part ? lamp * (0.25 + 0.55 * hash(room + 2.0)) : vec3(0.0);
}

vec3 tower_skin(int finish, vec2 m, float stain, float pixel, out float shine, out float sunk, out vec3 lit) {
	shine = 0.82;
	sunk = 0.0;
	lit = vec3(0.0);
	if (finish == TOWER_GLASS) {
		// Panes a metre and a half wide between thin bars, a dark sill at each floor.
		vec2 room = floor(m / vec2(3.0, GLASS_STOREY_M));
		float y = fract(m.y / GLASS_STOREY_M) * GLASS_STOREY_M;
		float sill = 1.0 - smoothstep(0.75 - pixel, 0.75 + pixel, y);
		float bar = max(lines(m.x, 1.5, 0.05, pixel), lines(m.y + 1.0, GLASS_STOREY_M, 0.05, pixel));
		float blind = step(0.72, hash(room + 3.0)) * step(1.6 + 1.2 * hash(room), y);
		vec3 pane = mix(vec3(0.020, 0.026, 0.032), vec3(0.150, 0.145, 0.130), blind);
		shine = mix(0.12, 0.6, max(sill, blind));
		lit = lit_room(room, 0.22) * (1.0 - sill) * (1.0 - bar) * (1.0 - 0.6 * blind);
		return mix(mix(pane, vec3(0.045, 0.046, 0.048), sill), vec3(0.120, 0.118, 0.112), bar);
	}
	if (finish == TOWER_LOUVRES) {
		// Each room: pale louvres below, and a window with two rails over them.
		float storey = floor(m.y / HOTEL_STOREY_M);
		vec2 room = vec2(storey, floor(m.x / 8.0));
		float y = m.y - storey * HOTEL_STOREY_M;
		float below = 1.0 - smoothstep(1.35 - pixel, 1.35 + pixel, y);
		float slat = lines(y, 0.17, 0.035, pixel);
		float rail = max(lines(y - 1.95, HOTEL_STOREY_M, 0.05, pixel), lines(y - 2.45, HOTEL_STOREY_M, 0.05, pixel));
		float curtain = step(0.45, hash(room + 7.0));
		vec3 pane = mix(vec3(0.022, 0.026, 0.030), vec3(0.110, 0.108, 0.100), curtain);
		vec3 metal = vec3(0.420, 0.425, 0.415) * (1.0 - 0.45 * slat) * mix(stain, 1.0, 0.5);
		shine = mix(0.18, 0.7, below);
		lit = lit_room(room, 0.20) * (1.0 - below) * (1.0 - rail);
		return mix(mix(pane, vec3(0.330), rail), metal, below);
	}
	if (finish == TOWER_BAYS) {
		// Between the ribs of the lens: a slab at each floor, and louvres of wood that
		// each office paints and opens as it likes.
		float storey = floor(m.y / LENS_STOREY_M);
		float y = m.y - storey * LENS_STOREY_M;
		vec2 bay = vec2(floor(m.x / LENS_RIB_M), storey);
		vec2 room = vec2(floor(m.x / (LENS_RIB_M * 4.0)), storey);
		float slab = within(min(y, LENS_STOREY_M - y), 0.22, pixel);
		float rib = within(abs(fract(m.x / LENS_RIB_M + 0.5) - 0.5) * LENS_RIB_M, 0.10, pixel);
		float shut = step(0.30, hash(bay * 1.7 + 5.0) * 0.6 + hash(room + 9.0) * 0.4);
		float pale = smoothstep(0.55, 0.80, hash(room + 21.0) * 0.6 + hash(bay + 2.0) * 0.4);
		float slat = lines(y, 0.24, 0.06, pixel);
		vec3 louvre = mix(vec3(0.105, 0.098, 0.085), vec3(0.420, 0.425, 0.410), pale) * (1.0 - 0.62 * slat);
		vec3 look = mix(vec3(0.020, 0.024, 0.026), louvre, shut);
		vec3 stone = vec3(0.300, 0.272, 0.228) * mix(stain, 1.0, 0.4);
		// Dark under the slab above it.
		look *= 1.0 - 0.45 * smoothstep(LENS_STOREY_M - 0.9, LENS_STOREY_M - 0.2, y);
		float solid = max(slab, rib);
		shine = mix(0.35, 0.85, max(solid, shut));
		lit = lit_room(room, 0.16) * (1.0 - solid) * mix(1.0, 0.35 * slat, shut);
		return mix(look, stone, solid);
	}
	if (finish == TOWER_SQUARES) {
		// Cast panels: a raised frame, a sunken field and a slit of a window in it.
		const vec2 SIZE = vec2(2.70, 3.40);
		vec2 q = (fract(m / SIZE) - 0.5) * SIZE;
		vec2 edge = 0.5 * SIZE - abs(q);
		float raised = within(min(edge.x, edge.y), 0.28, pixel);
		raised = max(raised, within(abs(max(abs(q.x) - 0.70, abs(q.y) - 0.95)), 0.05, pixel));
		float slit = within(max(abs(q.x) - 0.30, abs(q.y - 0.10) - 0.55), 0.0, pixel);
		vec3 cast = vec3(0.265, 0.260, 0.245) * (0.86 + 0.2 * noise(m * vec2(1.4, 0.2)));
		cast *= mix(0.80, 1.06, raised) * mix(stain, 1.0, 0.4);
		sunk = 0.05 * (1.0 - raised);
		lit = lit_room(floor(m / SIZE), 0.10) * slit;
		shine = mix(0.85, 0.2, slit);
		return mix(cast, vec3(0.020, 0.024, 0.027), slit);
	}
	// Concrete: the run of the rain and a joint at each floor.
	float run = noise(vec2(m.x * 1.6, m.y * 0.05)) * 0.6 + noise(vec2(m.x * 5.0, m.y * 0.16)) * 0.4;
	float joint = lines(m.y, HOTEL_STOREY_M, 0.02, pixel);
	vec3 tone = vec3(0.030, 0.031, 0.033);
	if (finish == TOWER_CREAM) {
		tone = vec3(0.560, 0.480, 0.370);
	} else if (finish == TOWER_WHITE) {
		tone = vec3(0.600, 0.585, 0.545);
	} else if (finish == TOWER_CONCRETE) {
		tone = vec3(0.330, 0.320, 0.300);
	}
	sunk = 0.008 * joint;
	return tone * (0.80 + 0.26 * run) * (0.94 + 0.12 * noise(m * 1.3)) * (1.0 - 0.16 * joint) * mix(stain, 1.0, 0.5);
}
