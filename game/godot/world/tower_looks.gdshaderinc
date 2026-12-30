// Glass and concrete of the towers round the Copan, the ones of
// `landmarks/towers.rs`, `altino.rs`, `martinelli.rs` and `prado.rs`: `detail` of
// `Trim::Ashlar` from 28 on. Change both together.

const int FIRST_TOWER = 28;
const int TOWER_GLASS = 28;
const int TOWER_LOUVRES = 29;
const int TOWER_CREAM = 30;
const int TOWER_WHITE = 31;
const int TOWER_CONCRETE = 32;
const int TOWER_BAYS = 34;
const int TOWER_SQUARES = 35;
const int DECO_BAYS = 36;
const int DECO = 37;
const int ROSE_BAYS = 38;
const int ROSE_BASE = 39;
const int ROSE_STONE = 40;
const int SAND_BAYS = 41;
const int KIOSK_WOOD = 42;
const int TERRACE_TILES = 43;
const int OWNERS_HOUSE = 44;
const int RED_LEDGE = 45;
const int STATE_FLAG = 46;
// The Platina 220, of `landmarks/platina.rs`.
const int PLATINA_WHITE = 60;
const int PLATINA_FRONT = 61;
const int PLATINA_OFFICES = 62;
const int PLATINA_FLATS = 63;
// The malls of Tatuapé, of `landmarks/tatuape.rs`.
const int MALL_STRIPES = 64;
const int MALL_TERRACOTTA = 65;
const float GLASS_STOREY_M = 3.30;
const float HOTEL_STOREY_M = 2.95;
// Of the Edifício Itália: 38 floors between its bands, and its ribs.
const float LENS_STOREY_M = 3.437;
const float LENS_RIB_M = 1.25;

// Altino Arantes, Martinelli and the towers of Rua São Bento: a bay and a storey.
const vec2 DECO_CELL_M = vec2(2.35, 3.45);
const vec2 ROSE_CELL_M = vec2(2.90, 3.42);
const vec2 SAND_CELL_M = vec2(1.75, 3.60);
const vec2 HOUSE_CELL_M = vec2(1.85, 3.60);
const vec3 DECO_WHITE = vec3(0.560, 0.548, 0.512);
const vec3 ROSE_RENDER = vec3(0.500, 0.312, 0.258);
const vec3 SAND = vec3(0.440, 0.365, 0.262);

// Someone still at work, or a lobby left on: warm or cold, one room each.
vec3 lit_room(vec2 room, float part) {
	float chance = hash(room + 11.0);
	vec3 lamp = mix(vec3(1.0, 0.70, 0.38), vec3(0.82, 0.92, 1.0), step(0.6, hash(room + 5.0)));
	return chance < part ? lamp * (0.25 + 0.55 * hash(room + 2.0)) : vec3(0.0);
}

// A sash in a wall: how much of the pixel is its hole, its frame and its bars.
vec3 sash(vec2 q, vec2 low, vec2 high, float leaves, float frame, float pixel) {
	vec2 middle = 0.5 * (low + high);
	vec2 far = abs(q - middle) - 0.5 * (high - low);
	float d = max(far.x, far.y);
	float hole = within(d, 0.0, pixel);
	float bar = within(-d, 0.05, pixel);
	bar = max(bar, lines(q.x - low.x, (high.x - low.x) / leaves, 0.03, pixel));
	bar = max(bar, within(abs(q.y - mix(low.y, high.y, 0.68)), 0.03, pixel));
	return vec3(hole, within(d, frame, pixel) - hole, bar * hole);
}

vec3 old_glass(vec2 room, float y) {
	float blind = step(0.55, hash(room + 3.0)) * step(1.2 + 1.4 * hash(room), y);
	return mix(vec3(0.020, 0.024, 0.028), vec3(0.200, 0.185, 0.150), blind);
}

// Of the old bank, the Martinelli and what stands between them.
vec3 downtown_skin(int finish, vec2 m, float stain, float pixel, out float shine, out float sunk, out vec3 lit) {
	shine = 0.84;
	sunk = 0.0;
	lit = vec3(0.0);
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
	if (finish >= PLATINA_WHITE && finish <= PLATINA_FLATS) {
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
	float soot = mix(stain, 1.0, 0.35);
	float run = 0.86 + 0.20 * noise(vec2(m.x * 1.3, m.y * 0.06)) + 0.05 * noise(m * 2.1);
	if (finish == STATE_FLAG) {
		// Thirteen stripes, and the red corner with the map in its white disc.
		vec2 q = vec2(abs(m.x) > 1.0 ? sign(m.x) : m.x, m.y) * 0.5 + 0.5;
		vec3 cloth = mix(vec3(0.012), vec3(0.560), step(0.5, mod(floor((1.0 - q.y) * 13.0), 2.0)));
		if (q.x < 0.40 && q.y > 5.0 / 13.0) {
			vec2 c = vec2((q.x - 0.20) * 1.5, q.y - 9.0 / 13.0);
			cloth = length(c) < 0.24 ? (length(c * vec2(0.8, 1.35)) < 0.15 ? vec3(0.020, 0.050, 0.220) : vec3(0.560)) : vec3(0.420, 0.012, 0.014);
		}
		lit = cloth * 0.35;
		return cloth;
	}
	if (finish == DECO_BAYS || finish == DECO) {
		vec3 stone = DECO_WHITE * run * soot;
		vec3 flood = vec3(1.0, 0.95, 0.84) * 0.42;
		if (finish == DECO) {
			lit = stone * flood;
			return stone;
		}
		vec2 room = floor(m / DECO_CELL_M);
		vec2 q = m - room * DECO_CELL_M;
		vec3 w = sash(q, vec2(0.42, 0.95), vec2(1.93, 2.95), 3.0, 0.0, pixel);
		// The plate under each window lies a little back.
		float plate = within(abs(q.x - 0.5 * DECO_CELL_M.x) - 0.76, 0.0, pixel) * (1.0 - w.x);
		stone *= 1.0 - 0.14 * plate;
		sunk = 0.22 * w.x + 0.06 * plate;
		vec3 pane = mix(old_glass(room, q.y), vec3(0.055, 0.056, 0.055), w.z);
		pane *= 1.0 - 0.6 * within(-(q.y - 2.95), 0.22, pixel);
		shine = mix(0.84, 0.16, w.x * (1.0 - w.z));
		lit = stone * flood * (1.0 - w.x) + lit_room(room, 0.10) * w.x * (1.0 - w.z);
		return mix(stone, pane, w.x);
	}
	if (finish == ROSE_BAYS) {
		vec3 stone = ROSE_RENDER * run * soot;
		float course = lines(m.y, 0.57, 0.010, pixel);
		stone *= 1.0 - 0.10 * course;
		vec2 room = floor(m / ROSE_CELL_M);
		vec2 q = m - room * ROSE_CELL_M;
		vec3 w = sash(q, vec2(0.92, 0.72), vec2(1.98, 2.62), 2.0, 0.17, pixel);
		float sill = within(max(abs(q.x - 1.45) - 0.80, abs(q.y - 0.60) - 0.10), 0.0, pixel);
		stone = mix(stone, ROSE_RENDER * 1.16 * soot, max(w.y, sill));
		sunk = 0.24 * w.x - 0.05 * max(w.y, sill);
		// Shutters of wood, open or shut.
		float shut = step(0.62, hash(room + 15.0));
		vec3 pane = mix(old_glass(room, q.y), vec3(0.110, 0.060, 0.045) * (1.0 - 0.4 * lines(q.y, 0.09, 0.02, pixel)), shut);
		pane = mix(pane, vec3(0.360, 0.330, 0.290), w.z * (1.0 - shut));
		shine = mix(0.84, 0.22, w.x * (1.0 - shut));
		lit = lit_room(room, 0.10) * w.x * (1.0 - w.z) * (1.0 - shut) + stone * vec3(1.0, 0.72, 0.52) * 0.10 * (1.0 - w.x);
		return mix(stone, pane, w.x);
	}
	if (finish == ROSE_BASE) {
		vec3 stone = ROSE_RENDER * 0.94 * run * soot;
		float groove = lines(m.y, 0.62, 0.028, pixel);
		stone *= 1.0 - 0.34 * groove;
		sunk = 0.03 * groove;
		float column = floor(m.x / ROSE_CELL_M.x);
		float x = m.x - column * ROSE_CELL_M.x;
		// Shops, two rows of windows and a tall one under the ledge.
		vec2 y = m.y < 4.6 ? vec2(-1.5, 4.1) : (m.y < 7.9 ? vec2(5.3, 7.3) : (m.y < 11.4 ? vec2(8.4, 10.7) : vec2(12.7, 16.0)));
		float half_wide = m.y < 4.6 ? 1.02 : (m.y < 11.4 ? 0.78 : 0.62);
		vec2 room = vec2(column, y.x);
		vec3 w = sash(vec2(x, m.y), vec2(1.45 - half_wide, y.x), vec2(1.45 + half_wide, y.y), m.y < 4.6 ? 1.0 : 2.0, m.y < 4.6 ? 0.0 : 0.15, pixel);
		stone = mix(stone, ROSE_RENDER * 1.12 * soot, w.y);
		sunk = mix(sunk, 0.30, w.x);
		vec3 pane = mix(old_glass(room, m.y - y.x), vec3(0.050, 0.030, 0.026), w.z);
		shine = mix(0.84, 0.18, w.x);
		lit = lit_room(room, m.y < 4.6 ? 0.75 : 0.15) * w.x * (1.0 - w.z) + stone * vec3(1.0, 0.72, 0.50) * 0.16 * (1.0 - w.x);
		return mix(stone, pane, w.x);
	}
	if (finish == ROSE_STONE || finish == RED_LEDGE) {
		vec3 stone = finish == RED_LEDGE ? vec3(0.300, 0.085, 0.060) : ROSE_RENDER * 1.08;
		float groove = finish == RED_LEDGE ? 0.0 : lines(m.y, 0.62, 0.024, pixel);
		sunk = 0.02 * groove;
		lit = stone * vec3(1.0, 0.72, 0.52) * 0.10;
		return stone * run * soot * (1.0 - 0.28 * groove);
	}
	if (finish == SAND_BAYS) {
		vec2 room = floor(m / SAND_CELL_M);
		float y = m.y - room.y * SAND_CELL_M.y;
		float solid = 1.0 - smoothstep(1.25 - pixel, 1.25 + pixel, y);
		float bar = max(lines(m.x + 0.875, SAND_CELL_M.x, 0.03, pixel), within(abs(y - 2.7), 0.03, pixel));
		vec3 pane = mix(old_glass(vec2(floor(m.x / 5.25), room.y), y), vec3(0.120, 0.105, 0.080), bar);
		shine = mix(0.20, 0.84, solid);
		lit = lit_room(vec2(floor(m.x / 5.25), room.y), 0.16) * (1.0 - solid) * (1.0 - bar);
		return mix(pane, SAND * 0.82 * run * soot, solid);
	}
	if (finish == KIOSK_WOOD) {
		// Boards below, small panes above, and a rail between.
		float board = lines(m.x, 0.14, 0.012, pixel);
		vec3 wood = vec3(0.058, 0.026, 0.015) * (0.75 + 0.5 * noise(m * vec2(9.0, 0.8))) * (1.0 - 0.5 * board);
		vec2 q = vec2(m.x, m.y - 1.45);
		float hole = within(max(abs(q.x - 0.90) - 0.72, abs(q.y - 0.60) - 0.62), 0.0, pixel);
		float bar = max(lines(q.x - 0.18, 0.36, 0.022, pixel), lines(q.y + 0.02, 0.41, 0.022, pixel));
		shine = mix(0.55, 0.14, hole * (1.0 - bar));
		lit = vec3(1.0, 0.72, 0.40) * 0.55 * hole * (1.0 - bar);
		return mix(wood, mix(vec3(0.030, 0.028, 0.024), wood, bar), hole);
	}
	if (finish == TERRACE_TILES) {
		vec2 tile = floor(m / 0.22);
		float joint = max(lines(m.x, 0.22, 0.008, pixel), lines(m.y, 0.22, 0.008, pixel));
		vec3 clay = mod(tile.x + tile.y, 2.0) < 1.0 ? vec3(0.300, 0.222, 0.110) : vec3(0.262, 0.188, 0.090);
		clay = mix(clay, vec3(0.281, 0.205, 0.100), smoothstep(0.05, 0.2, pixel));
		return clay * (0.8 + 0.3 * noise(m * 0.5)) * (1.0 - 0.3 * joint);
	}
	// The house on the roof: rose walls, white frames, dark sashes.
	vec3 plaster = vec3(0.540, 0.300, 0.250) * run * soot;
	vec2 room = floor(m / HOUSE_CELL_M);
	vec2 q = m - room * HOUSE_CELL_M;
	vec3 w = sash(q, vec2(0.48, 0.55), vec2(1.37, 2.70), 2.0, 0.14, pixel);
	plaster = mix(plaster, vec3(0.560, 0.530, 0.470) * soot, w.y);
	sunk = 0.14 * w.x - 0.04 * w.y;
	shine = mix(0.84, 0.2, w.x);
	lit = lit_room(room, 0.3) * w.x * (1.0 - w.z) + plaster * vec3(1.0, 0.74, 0.55) * 0.22 * (1.0 - w.x);
	return mix(plaster, mix(old_glass(room, q.y), vec3(0.420, 0.395, 0.350), w.z), w.x);
}

vec3 tower_skin(int finish, vec2 m, float stain, float pixel, out float shine, out float sunk, out vec3 lit) {
	shine = 0.82;
	sunk = 0.0;
	lit = vec3(0.0);
	if (finish >= FIRST_MARKET) {
		return market_skin(finish, m, stain, pixel, shine, sunk, lit);
	}
	if (finish >= FIRST_JULIO) {
		return julio_skin(finish, m, stain, pixel, shine, sunk, lit);
	}
	if (finish >= FIRST_STATION) {
		return station_skin(finish, m, stain, pixel, shine, sunk, lit);
	}
	if (finish >= DECO_BAYS) {
		return downtown_skin(finish, m, stain, pixel, shine, sunk, lit);
	}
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
