// Walls of the generated buildings. The data comes from tools/osm-import
// (buildings.rs) in COLOR: r = seed of the building, g = kind, plus 32 on walls
// that face a street, 64 on shop fronts and 128 on those that live by night, b = floors, a = width of a bay of
// windows in 1/32 m, of a shop front in 1/16 m, or 0 on a blind wall. UV.x counts
// bays from the corner; on blind walls it is metres, and each shop front starts at
// a multiple of 200 m. UV.y is metres above the street. Painted concrete keeps its
// colour in r; a gallery has the height of its foot and its own in b and a, in
// eighths of a metre. building_style.gdshaderinc turns the seed into a way to
// build: tile, brick and concrete, plaster, mouldings or glass. A landmark has
// its number in r and its height in b, in half metres.
shader_type spatial;

#include "res://world/paint.gdshaderinc"
#include "res://world/building_style.gdshaderinc"
#include "res://world/street_glow.gdshaderinc"

const float GROUND_FLOOR = 4.0;
const int FACES_STREET = 32;
const int SHOP_FRONT = 64;
const int NIGHT_LIFE = 128;

// Ways to close an opening.
const int SLIDING = 0;
const int SHUTTERS = 1;
const int RIBBON = 2;
const int CURTAIN_WALL = 3;
const int BALCONY_DOOR = 4;
const int LOBBY = 5;
const int GARAGE = 6;
const int DOOR = 7;
const int SMALL_PANES = 8;
const int BREEZE_BLOCKS = 9;

/// 0 by day, 1 at night: how many lights are on inside.
uniform float night = 1.0;
uniform float wetness = 0.0;
uniform float window_power = 1.0;
/// Shop names and wall tags drawn by shop_signs.gd: r = letters, g = trim.
uniform sampler2D sign_map : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;

varying vec3 at;
varying vec3 out_dir;
varying flat vec4 data;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = NORMAL;
	data = COLOR;
	// The importer measures walls from right to left as seen from the street.
	UV.x = -UV.x;
}

// 1 inside the box, smooth over a pixel.
float box(vec2 p, vec2 low, vec2 high, vec2 aa) {
	vec2 a = smoothstep(low - aa, low + aa, p) * (1.0 - smoothstep(high - aa, high + aa, p));
	return a.x * a.y;
}

// Light seen through a window: a ray into the box behind it. `p` is where it
// enters, in metres from the room's corner; `size` is width, height and depth.
float room_light(vec3 ray, vec3 out_world, vec3 p, vec3 size, bool office, float luck) {
	vec3 r = vec3(dot(ray, cross(vec3(0.0, 1.0, 0.0), out_world)), ray.y, max(dot(ray, -out_world), 0.05));
	vec3 room = mix(p, size - p, step(vec3(0.0), r)) / max(abs(r), vec3(0.001));
	float reach = min(min(room.x, room.y), room.z);
	vec3 hit = p + r * reach;
	float depth = 1.0 - 0.35 * hit.z / size.z;
	if (reach == room.y && r.y > 0.0) {
		// The ceiling: rows of tubes in offices, one lamp in homes.
		if (office) {
			float tubes = step(fract(hit.z / 1.6), 0.16) * step(fract(hit.x / 1.35 + 0.1), 0.8);
			return 0.62 * depth + 2.2 * tubes;
		}
		vec2 lamp = hit.xz - size.xz * vec2(0.5, 0.45);
		return (0.55 + 0.9 * exp(-dot(lamp, lamp) * 1.6)) * depth;
	}
	if (reach == room.y) {
		return 0.25 * depth;
	}
	if (reach == room.z) {
		// The far wall, with a cupboard or a picture against it.
		vec2 q = hit.xy / size.xy;
		float width = 0.18 + 0.25 * fract(luck);
		float left = fract(luck * 3.1) * (1.0 - width);
		float thing = step(left, q.x) * step(q.x, left + width) * step(q.y, 0.35 + 0.35 * fract(luck * 7.7));
		return mix(0.62, 0.22, thing) * (0.75 + 0.35 * q.y);
	}
	return 0.45 * depth * (0.8 + 0.3 * hit.y / size.y);
}

// The colours of neon tubes.
vec3 neon_tone(float luck) {
	const vec3 TUBES[6] = {vec3(1.0, 0.06, 0.42), vec3(0.05, 0.75, 1.0), vec3(1.0, 0.42, 0.04), vec3(0.55, 0.12, 1.0), vec3(1.0, 0.05, 0.05), vec3(0.10, 1.0, 0.35)};
	return TUBES[int(luck * 5.99)];
}

// A picture on its own: a plain ground with two or three shapes over it.
vec3 picture(vec2 q, float luck) {
	vec3 ground = 0.20 + 0.15 * cos(6.283 * (luck * 5.3 + vec3(0.0, 0.07, 0.16)));
	vec3 other = 0.22 + 0.17 * cos(6.283 * (luck * 9.1 + 0.4 + vec3(0.0, 0.18, 0.40)));
	vec2 middle = vec2(0.3 + 0.4 * fract(luck * 17.0), 0.35 + 0.3 * fract(luck * 29.0));
	float shape = step(length((q - middle) * vec2(1.0, 1.3)), 0.18 + 0.14 * fract(luck * 41.0));
	shape = max(shape, step(q.y, 0.2 + 0.25 * fract(luck * 53.0)) * 0.7);
	return mix(ground, other, shape) * (0.75 + 0.5 * noise(q * 9.0 + luck * 70.0));
}

// What is sold under each name, which decides the inside: the first 28 names of
// shop_signs.gd, then those from FIRST_MORE on.
const int GOODS = 0;
const int EATERY = 1;
const int MIRRORS = 2;
const int DESK = 3;
const int BOOKS = 4;
const int NICHES = 5;
const int WASHERS = 6;
const int PICTURES = 7;
const int SHOPS = 60;
const int FIRST_MORE = 38;
const int TRADES[SHOPS] = {
	1, 1, 0, 3, 1, 4, 1, 5, 0, 2, 3, 0, 5, 6, 1, 4, 1, 5, 3, 3, 0, 1, 2, 7, 1, 5, 0, 7, 1, 1,
	0, 0, 0, 5, 5, 3, 2, 3, 2, 5, 5, 5, 7, 3, 3, 3, 3, 0, 3, 1, 2, 3, 1, 1, 0, 0, 2, 5, 0, 7
};
/// Three bars from the 33rd name on and the rest from the 70th.
const int NIGHT_NAMES = 20;

// Goods on the walls, in rows, with a clear band above.
vec3 shelves(vec2 q, float luck, int trade) {
	vec2 item = q / (trade == BOOKS ? vec2(0.07, 0.34) : mix(vec2(0.16, 0.36), vec2(0.34, 0.50), luck));
	vec2 id = floor(item);
	float tone = hash(id + luck * 13.0);
	vec3 thing = 0.34 + 0.24 * cos(6.283 * (tone * 1.7 + luck + vec3(0.0, 0.25, 0.55)));
	if (trade == BOOKS) {
		thing = mix(vec3(0.42, 0.13, 0.08), vec3(0.12, 0.24, 0.34), step(0.4, tone));
		thing = mix(thing, vec3(0.55, 0.47, 0.32), step(0.7, tone));
	}
	thing *= 0.5 + 0.8 * hash(id + luck * 29.0);
	float tall = trade == BOOKS ? 0.68 + 0.24 * hash(id + 3.0) : 0.35 + 0.5 * hash(id + 3.0);
	thing *= step(0.12, fract(item.x)) * step(fract(item.y), tall);
	vec3 board = trade == BOOKS ? vec3(0.24, 0.13, 0.06) : vec3(0.22, 0.19, 0.16);
	return mix(mix(board, thing, step(0.08, fract(item.y))), vec3(0.62), step(2.0, q.y));
}

// The room behind a shop front, `size` metres, seen along `ray` from the point
// `p` of its open side.
vec3 shop_light(vec3 ray, vec3 out_world, vec3 p, vec3 size, float luck, int trade) {
	vec3 r = vec3(dot(ray, cross(vec3(0.0, 1.0, 0.0), out_world)), ray.y, max(dot(ray, -out_world), 0.05));
	vec3 room = mix(p, size - p, step(vec3(0.0), r)) / max(abs(r), vec3(0.001));
	float reach = min(min(room.x, room.y), room.z);
	vec3 hit = p + r * reach;
	bool eatery = trade == EATERY;
	vec3 plaster = 0.36 + 0.13 * cos(6.283 * (luck * 3.7 + vec3(0.0, 0.13, 0.30)));
	// A counter across the room, or little tables, stand before the walls.
	if (eatery || trade == DESK) {
		float z = eatery ? size.z - 1.5 : 2.6;
		vec3 h = p + r * z / r.z;
		if (z / r.z < reach && h.y < 1.05 && h.x > 0.3 && h.x < size.x - 1.1) {
			vec3 front = eatery ? mix(vec3(0.62, 0.22, 0.05), vec3(0.75, 0.70, 0.55), step(0.5, luck)) : vec3(0.30, 0.17, 0.08);
			float cakes = eatery ? step(0.45, h.y) * step(h.y, 0.92) * step(0.1, fract(h.x / 0.9)) : 0.0;
			vec3 food = mix(vec3(0.72, 0.42, 0.13), vec3(0.50, 0.16, 0.10), hash(floor(h.xy / vec2(0.16, 0.2))));
			return mix(front * (0.7 + 0.3 * step(0.98, h.y)), food * 1.2, cakes);
		}
		if (eatery) {
			for (int k = 0; k < 2; k++) {
				float d = 1.0 + 1.1 * float(k);
				vec2 t = p.xy + r.xy / r.z * d;
				float x = (fract(t.x / 1.5 + float(k) * 0.5) - 0.5) * 1.5;
				float table = step(abs(t.y - 0.74), 0.025) * step(abs(x), 0.36) + step(abs(x), 0.03) * step(t.y, 0.74);
				float chair = step(abs(abs(x) - 0.55), 0.02) * step(t.y, 0.88) + step(abs(abs(x) - 0.44), 0.12) * step(abs(t.y - 0.45), 0.02);
				if (d / r.z < reach && t.x > 0.1 && t.x < size.x - 0.1 && table + chair > 0.0) {
					return table > 0.0 ? vec3(0.55, 0.50, 0.42) : vec3(0.10, 0.05, 0.03);
				}
			}
		}
	}
	float depth = 1.0 - 0.3 * hit.z / size.z;
	if (reach == room.y) {
		if (r.y > 0.0) {
			if (eatery) {
				vec2 lamp = (fract(hit.xz / vec2(1.4, 1.6)) - 0.5) * vec2(1.4, 1.6);
				return vec3(0.34, 0.28, 0.20) * depth + vec3(2.4, 1.7, 0.9) * exp(-dot(lamp, lamp) * 60.0);
			}
			return vec3(0.7 * depth + 2.4 * step(abs(fract(hit.x / 1.8) - 0.5), 0.05) * step(fract(hit.z / 1.7), 0.75));
		}
		float check = step(0.5, fract((floor(hit.x / 0.5) + floor(hit.z / 0.5)) * 0.5));
		return mix(vec3(0.34), eatery ? vec3(0.42, 0.24, 0.15) : vec3(0.5), check) * depth;
	}
	bool far_wall = reach == room.z;
	vec2 q = far_wall ? hit.xy : hit.zy;
	vec3 color = plaster;
	if (trade == GOODS || trade == BOOKS) {
		color = luck > 0.86 && !far_wall ? vec3(0.62) : shelves(q, luck, trade);
	} else if (eatery) {
		// Tiles below, the board with the prices and shelves over the counter.
		vec2 tile = fract(q / 0.15);
		color = mix(plaster, vec3(0.70, 0.68, 0.60) * (0.8 + 0.2 * step(0.06, min(tile.x, tile.y))), step(q.y, 1.5));
		if (far_wall) {
			float board = step(1.9, q.y) * step(q.y, 2.65) * step(0.06, fract(q.x / 1.25));
			float words = step(0.45, fract(q.y / 0.13)) * step(hash(floor(vec2(q.x / 0.09, q.y / 0.13))), 0.62) * step(0.16, fract(q.x / 1.25));
			color = mix(color, mix(vec3(0.04, 0.05, 0.045), vec3(0.85, 0.80, 0.62), words), board);
		}
	} else if (trade == MIRRORS) {
		vec2 m = vec2(fract(q.x / 1.2) - 0.5, q.y - 1.5) * vec2(1.2, 1.0);
		float glass = step(max(abs(m.x) - 0.40, abs(m.y) - 0.62), 0.0);
		float bulbs = exp(-pow(max(abs(m.x) - 0.40, abs(m.y) - 0.62) - 0.05, 2.0) * 900.0);
		color = mix(plaster * 0.8, vec3(0.30, 0.36, 0.40) + 0.25 * smoothstep(-0.6, 0.6, m.y + m.x), glass);
		color += vec3(1.2, 1.0, 0.7) * bulbs * (0.4 + 0.6 * step(0.5, fract((q.x + q.y) / 0.16)));
		color = mix(color, vec3(0.05), step(q.y, 0.82) * step(0.72, q.y));
	} else if (trade == DESK) {
		// A panel with keys, slips and notices behind whoever serves.
		vec2 cell = q / vec2(0.21, 0.17);
		float slip = step(0.2, fract(cell.x)) * step(0.25, fract(cell.y)) * step(0.35, hash(floor(cell) + luck * 9.0));
		float panel = step(1.15, q.y) * step(q.y, 2.25) * (far_wall ? 1.0 : 0.0);
		color = mix(color, mix(vec3(0.16, 0.10, 0.06), vec3(0.66, 0.60, 0.42), slip), panel);
	} else if (trade == NICHES) {
		vec2 cell = q / vec2(0.62, 0.55);
		vec2 m = fract(cell) - 0.5;
		float open = step(max(abs(m.x), abs(m.y)), 0.42) * step(0.55, q.y) * step(q.y, 2.2);
		float tone = hash(floor(cell) + luck * 13.0);
		vec3 piece = 0.36 + 0.30 * cos(6.283 * (tone + vec3(0.0, 0.33, 0.67)));
		float shape = step(length((m + vec2(0.0, 0.18)) * vec2(1.0, 1.7 + tone)), 0.26);
		color = mix(plaster * 0.75, mix(vec3(0.80, 0.72, 0.56) * (1.0 - 0.5 * abs(m.y - 0.4)), piece, shape), open);
	} else if (trade == WASHERS) {
		vec2 m = vec2(fract(q.x / 0.72) - 0.5, fract(q.y / 0.95) - 0.5) * vec2(0.72, 0.95);
		float drum = length(m);
		color = vec3(0.68, 0.70, 0.72) * step(abs(m.x), 0.34) * step(abs(m.y), 0.45);
		color = mix(color, vec3(0.30), step(drum, 0.25));
		color = mix(color, vec3(0.07, 0.10, 0.14) + 0.16 * step(0.0, m.y - m.x), step(drum, 0.20));
		color = mix(color, plaster, step(1.9, q.y));
	} else {
		vec2 cell = vec2(q.x / 1.3, (q.y - 1.0) / 1.1);
		vec2 m = (fract(cell) - 0.5) / 0.7 + 0.5;
		float sheet = step(0.0, min(m.x, m.y)) * step(max(m.x, m.y), 1.0) * step(0.0, cell.y) * step(cell.y, 1.0);
		color = mix(vec3(0.70), picture(m, fract(luck * 3.0 + floor(cell.x) * 0.37)) * 1.3, sheet);
	}
	return color * depth;
}

// Inside a bar: a dark room with bottles lit from behind at the far end, tubes
// of colour along the walls, and a crowd in two rows that sways.
vec3 bar_light(vec3 ray, vec3 out_world, vec3 p, vec3 size, float luck) {
	vec3 r = vec3(dot(ray, cross(vec3(0.0, 1.0, 0.0), out_world)), ray.y, max(dot(ray, -out_world), 0.05));
	vec3 tint = neon_tone(fract(luck * 7.3));
	vec3 other = neon_tone(fract(luck * 13.7 + 0.2));
	vec3 warm = vec3(1.0, 0.56, 0.22);
	for (int k = 0; k < 2; k++) {
		float z = 0.9 + 1.5 * float(k);
		vec2 h = p.xy + r.xy / r.z * z;
		float place = h.x / 0.58 + float(k) * 0.4 + luck * 9.0;
		float who = hash(vec2(floor(place), luck * 31.0 + float(k)));
		float sway = 0.04 * sin(TIME * (1.2 + who) + who * 40.0);
		float tall = 1.50 + 0.24 * fract(who * 9.0);
		vec2 q = vec2((fract(place) - 0.5) * 0.58 + sway, h.y - tall);
		// Head, neck, shoulders that fall away, and the rest straight down.
		float head = length(q * vec2(1.15, 0.9)) - 0.10;
		float wide = 0.05 + 0.16 * smoothstep(-0.13, -0.30, q.y) - 0.03 * smoothstep(-0.45, -0.75, q.y);
		float body = max(abs(q.x) - wide, q.y + 0.08);
		float d = min(head, body);
		if (who > 0.45 && h.x > 0.05 && h.x < size.x - 0.05 && d < 0.0) {
			float rim = smoothstep(-0.06, 0.0, d) * smoothstep(-0.6, 0.0, q.y);
			vec3 cloth = 0.05 + 0.05 * cos(6.283 * (who * 11.0 + vec3(0.0, 0.33, 0.67)));
			return cloth * (0.10 + 0.16 * tint) + mix(tint, other, fract(who * 3.0)) * 0.12 * rim;
		}
	}
	vec3 room = mix(p, size - p, step(vec3(0.0), r)) / max(abs(r), vec3(0.001));
	float reach = min(min(room.x, room.y), room.z);
	vec3 hit = p + r * reach;
	if (reach == room.y && r.y > 0.0) {
		vec2 lamp = (fract(hit.xz / vec2(1.3, 1.7)) - 0.5) * vec2(1.3, 1.7);
		return tint * 0.03 + warm * 2.6 * exp(-dot(lamp, lamp) * 70.0);
	}
	if (reach == room.y) {
		float shine = 0.5 + 0.5 * step(0.5, fract((floor(hit.x / 0.45) + floor(hit.z / 0.45)) * 0.5));
		return (tint * 0.045 + warm * 0.05) * shine;
	}
	bool far_wall = reach == room.z;
	float x = far_wall ? hit.x : hit.z;
	float wide = far_wall ? size.x : size.z;
	// Pools of light from above and one tube at the height of a door.
	float pool = exp(-pow((fract(x / 1.5) - 0.5) * 1.5, 2.0) * 5.0) * smoothstep(0.6, 3.0, hit.y);
	float tube = exp(-abs(hit.y - 2.55) * 14.0) + step(abs(hit.y - 2.55), 0.022) * 1.6;
	vec3 color = tint * (0.03 + 0.10 * pool) + other * tube * 0.55;
	float shelf = step(0.35, x) * step(x, wide - 0.35) * step(1.05, hit.y) * step(hit.y, 2.25);
	if (far_wall || luck > 0.5) {
		vec2 item = vec2(x / 0.115, (hit.y - 1.05) / 0.40);
		vec2 id = floor(item);
		float neck = mix(0.33, 0.12, smoothstep(0.45, 0.6, fract(item.y)));
		float glassy = step(abs(fract(item.x) - 0.5), neck) * step(fract(item.y), 0.55 + 0.25 * hash(id));
		vec3 drink = mix(vec3(0.75, 0.30, 0.04), vec3(0.10, 0.42, 0.16), step(0.6, hash(id + 2.0)));
		drink = mix(drink, vec3(0.75, 0.72, 0.62), step(0.85, hash(id + 4.0)));
		vec3 rack = warm * 0.55 * (0.35 + 0.65 * smoothstep(0.0, 0.5, fract(item.y))) * step(0.07, fract(item.y));
		color = mix(color, mix(rack, drink * 0.45, glassy), shelf);
		// The counter in front of it.
		color = mix(color, vec3(0.09, 0.045, 0.02) + warm * 0.12 * step(0.95, hit.y), step(hit.y, 1.0));
	} else {
		// Posters in frames.
		vec2 q = vec2(fract(x / 1.15) - 0.5, (hit.y - 1.6) / 0.9);
		float sheet = step(abs(q.x), 0.32) * step(abs(q.y), 0.5);
		color = mix(color, picture(q + 0.5, fract(luck * 3.0 + floor(x / 1.15) * 0.37)) * 0.55, sheet);
	}
	return color;
}

// The museum floor behind the glass: no walls, pictures on sheets of glass that
// stand in rows, each on a concrete block. `p` is where the ray enters.
vec3 gallery_light(vec3 ray, vec3 out_world, vec2 p, float height, float deep) {
	vec3 r = vec3(dot(ray, cross(vec3(0.0, 1.0, 0.0), out_world)), ray.y, max(dot(ray, -out_world), 0.05));
	float up = r.y > 0.0 ? (height - p.y) / r.y : p.y / max(-r.y, 0.0001);
	float reach = min(up, deep / r.z);
	for (int k = 0; k < 5; k++) {
		float d = (2.4 + 4.1 * float(k)) / r.z;
		if (d > reach) {
			break;
		}
		vec2 h = p + r.xy * d;
		float row = h.x / 2.9 + float(k) * 0.37;
		float luck = hash(vec2(floor(row), float(k) + 3.0));
		vec2 size = vec2(0.75 + 1.15 * fract(luck * 7.0), 0.8 + 0.9 * fract(luck * 13.0));
		vec2 q = vec2((fract(row) - 0.5) * 2.9, h.y - 1.62);
		if (luck > 0.14 && abs(q.x) < size.x * 0.5 && abs(q.y) < size.y * 0.5) {
			return picture(q / size + 0.5, luck) * (1.15 - 0.11 * float(k));
		}
		if (luck > 0.14 && abs(q.x) < 0.2 && h.y < 0.36) {
			return vec3(0.30, 0.29, 0.27);
		}
	}
	vec3 hit = vec3(p, 0.0) + r * reach;
	if (reach < up) {
		// The glass on the other side, with the night behind it.
		return vec3(0.075, 0.08, 0.09) * (0.8 + 0.4 * step(0.06, fract(hit.x / 1.55)));
	}
	if (r.y > 0.0) {
		float track = step(abs(fract(hit.z / 2.6) - 0.5), 0.035) * step(fract(hit.x / 0.9), 0.4);
		return vec3(0.40, 0.39, 0.36) * (1.0 - 0.012 * hit.z) + 2.6 * track;
	}
	return vec3(0.13, 0.125, 0.12) + 0.09 * step(0.82, noise(hit.xz * vec2(0.5, 1.3)));
}

// One of the names, centred in a front `width` metres wide. Cells are 6 m
// by 0.75 m and shrink to fit.
vec2 sign_ink(vec2 p, float width, float index, vec2 dx, vec2 dy) {
	float scale = min(1.0, (width - 0.5) / 6.0);
	vec2 q = vec2((p.x - width * 0.5) / (6.0 * scale) + 0.5, 0.5 - p.y / (0.75 * scale));
	if (q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0) {
		return vec2(0.0);
	}
	vec2 cell = vec2(mod(index, 2.0), floor(index / 2.0));
	vec2 per_metre = SIGN_CELL * vec2(1.0, -1.0) / (vec2(6.0, 0.75) * scale);
	return textureGrad(sign_map, (cell + q) * SIGN_CELL, dx * per_metre, dy * per_metre).rg;
}

// Tags sprayed at arm's height on shutters and blind walls.
float tag_ink(vec2 uv, float seed, float share, vec2 dx, vec2 dy) {
	vec2 place = vec2(floor(uv.x / 3.1), 0.0);
	float luck = hash(place + seed * 3.7);
	vec2 q = (vec2(fract(uv.x / 3.1) * 3.1, uv.y) - vec2(0.3 + luck, 0.5)) / 1.7;
	if (luck > share || q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0) {
		return 0.0;
	}
	float index = floor(hash(place + seed + 0.3) * 7.99);
	vec2 per_metre = vec2(0.125, -2.0 * SIGN_CELL.y) / 1.7;
	return textureGrad(sign_map, vec2((index + q.x) * 0.125, 1.0 - 2.0 * SIGN_CELL.y * q.y), dx * per_metre, dy * per_metre).r;
}

// What a window mirrors: the other side of the street, made of boxes, up to an
// uneven skyline. Returns its colour and, in a, whether there is a building.
vec4 mirrored_city(vec3 bounce, float height) {
	float turn = atan(bounce.x, bounce.z) * 5.0;
	float slot = floor(turn);
	float roof = (0.10 + 0.55 * hash(vec2(slot, 4.0))) * clamp(1.15 - height / 90.0, 0.15, 1.0);
	float rise = bounce.y - roof;
	float tone = 0.10 + 0.20 * hash(vec2(slot, 9.0));
	float floors = step(0.45, fract(bounce.y * 24.0));
	return vec4(vec3(tone, tone * 0.96, tone * 0.90) * (0.72 + 0.4 * floors), 1.0 - smoothstep(-0.012, 0.012, rise));
}

struct Opening {
	/// Corners in the bay, metres.
	vec2 low;
	vec2 high;
	/// From the face of the wall to the glass.
	float depth;
	int type;
};

// The opening of one bay on one floor. `level` is -1 on a street floor without
// shops.
Opening opening_at(int kind, int seed, int column, int level, float bay, float storey, bool front) {
	int family = family_of(seed);
	float luck = hash(vec2(float(column) + 0.5, float(seed) + 3.0));
	Opening o;
	o.depth = 0.16;
	o.type = SLIDING;
	float side = min(0.22 * bay, 0.8);
	o.low = vec2(side, 0.95);
	o.high = vec2(bay - side, 2.30);
	if (level < 0) {
		// The street floor: entrance, garage, screens or a wall.
		float glassy = kind == OFFICE || kind == PUBLIC ? 0.68 : 0.24;
		if (!front) {
			o.low = vec2(bay * 0.32, 2.4);
			o.high = vec2(bay * 0.68, luck < 0.5 ? 3.0 : 2.4);
			return o;
		}
		o.low = vec2(0.22, 0.0);
		o.high = vec2(bay - 0.22, 3.15);
		o.depth = 0.5;
		if (luck < glassy) {
			o.type = LOBBY;
		} else if (luck < glassy + 0.16) {
			o.type = GARAGE;
			o.high.y = 2.7;
		} else if (luck < glassy + 0.28) {
			o.type = BREEZE_BLOCKS;
			o.low.y = 0.9;
			o.depth = 0.12;
		} else {
			o.high = o.low;
		}
		return o;
	}
	if (front && has_balcony(kind, seed, column)) {
		o.type = BALCONY_DOOR;
		o.low = vec2(bay * 0.07, 0.05);
		o.high = vec2(bay * 0.93, 2.4);
		o.depth = 0.12;
	} else if (kind == APARTMENTS) {
		if (family == 0) {
			o.low.x = 0.14;
			o.high.x = bay - 0.14;
		} else if (family == 4) {
			o.low = vec2(0.28, 0.5);
			o.high = vec2(bay - 0.28, 2.4);
		}
		if (column % 4 == 3 && !front) {
			// Bathrooms and laundries.
			o.low = vec2(bay * 0.36, 1.55);
			o.high = vec2(bay * 0.64, 2.25);
		}
	} else if (kind == OFFICE) {
		if (family == 0) {
			o.type = CURTAIN_WALL;
			o.low = vec2(0.03, 0.0);
			o.high = vec2(bay - 0.03, storey);
			o.depth = 0.03;
		} else if (family == 1) {
			o.type = RIBBON;
			o.low = vec2(-0.1, 0.9);
			o.high = vec2(bay + 0.1, 2.35);
			o.depth = 0.12;
		} else if (family == 2) {
			o.type = CURTAIN_WALL;
			o.low = vec2(0.14, 0.12);
			o.high = vec2(bay - 0.14, storey - 0.12);
			o.depth = 0.45;
		} else if (family == 3) {
			o.low = vec2(0.36, 0.75);
			o.high = vec2(bay - 0.36, 2.45);
			o.depth = 0.38;
			o.type = CURTAIN_WALL;
		} else {
			o.low = vec2(0.12, 0.9);
			o.high = vec2(bay - 0.12, 2.5);
			o.depth = 0.35;
		}
	} else if (kind == HOUSE) {
		if (level == 0 && front && luck < 0.30) {
			o.type = DOOR;
			o.low = vec2(bay * 0.5 - 0.48, 0.0);
			o.high = vec2(bay * 0.5 + 0.48, 2.15);
		} else {
			o.low = vec2(bay * 0.5 - 0.75, 1.0);
			o.high = vec2(bay * 0.5 + 0.75, 2.2);
			o.type = family == 1 || family == 3 ? SHUTTERS : SLIDING;
		}
	} else if (kind == SHOP) {
		if (family == 0) {
			o.type = SHUTTERS;
			o.low = vec2(bay * 0.5 - 0.55, 0.45);
			o.high = vec2(bay * 0.5 + 0.55, 2.55);
			o.depth = 0.22;
		} else if (family == 2) {
			o.type = RIBBON;
			o.low = vec2(-0.1, 0.8);
			o.high = vec2(bay + 0.1, 2.4);
		} else {
			o.low = vec2(0.45, 0.9);
			o.high = vec2(bay - 0.45, 2.3);
		}
	} else if (kind == PUBLIC) {
		o.type = family < 3 ? RIBBON : SLIDING;
		o.low = vec2(family < 3 ? -0.1 : 0.35, 1.0);
		o.high = vec2(family < 3 ? bay + 0.1 : bay - 0.35, 2.5);
	} else {
		// Sheds: a row of small panes under the roof, and rolling doors.
		if (level == 0 && front && luck < 0.34) {
			o.type = GARAGE;
			o.low = vec2(0.35, 0.0);
			o.high = vec2(bay - 0.35, 2.75);
		} else {
			o.type = SMALL_PANES;
			o.low = vec2(0.5, 1.75);
			o.high = vec2(bay - 0.5, 2.7);
		}
	}
	return o;
}

// The wall between the openings of a building, by the way it was built. `m` is
// metres along and up, `p` metres inside the bay and the storey. rgb and shine.
vec4 wall_look(int kind, int seed, vec2 m, vec2 p, float bay, float storey, int column, int level, Opening o, float pixel) {
	int family = family_of(seed);
	vec3 tone = wall_tone(kind, seed);
	vec3 pale = trim_tone(kind, seed);
	float edge = min(p.x, bay - p.x);
	vec3 brick = pick(seed, 3) == 0 ? vec3(0.225, 0.115, 0.075) : vec3(0.265, 0.115, 0.062);
	if (level < 0) {
		// The plinth: stone, tile or the plaster of the rest.
		if (kind == OFFICE || family == 3) {
			float slab = hash(floor(m / vec2(0.9, 0.6)) + float(seed));
			vec3 stone = mix(vec3(0.17, 0.155, 0.145), vec3(0.24, 0.20, 0.165), hash(vec2(float(seed), 8.0)));
			stone *= 0.86 + 0.28 * slab;
			return vec4(stone * (1.0 - 0.4 * max(lines(m.x, 0.9, 0.004, pixel), lines(m.y, 0.6, 0.004, pixel))), 0.35);
		}
		if (family < 2) {
			return vec4(mix(tone, vec3(0.12, 0.10, 0.09), 0.55) * small_tile(m, 0.1, pixel), 0.5);
		}
		return vec4(tone * 0.86, 0.88);
	}
	if (kind == APARTMENTS) {
		if (family == 0) {
			// Glass tile in two tones, one under the windows.
			float under = step(p.y, o.low.y) * step(o.low.x, p.x) * step(p.x, o.high.x);
			vec3 other = pick(seed, 4) < 2 ? pale : tone * 0.55;
			return vec4(mix(tone, other, under) * small_tile(m, 0.05, pixel), 0.42);
		}
		if (family == 1) {
			float frame = max(within(edge, 0.14, pixel), within(p.y, 0.30, pixel));
			return vec4(mix(brick * brick_work(m, pixel), tone * cast_concrete(m, pixel), frame), 0.9);
		}
		if (family == 2) {
			float around = box(p, o.low - 0.09, o.high + 0.09, vec2(pixel)) * step(0.01, o.high.x - o.low.x);
			float band = within(p.y, 0.14, pixel);
			return vec4(mix(tone, pale, max(around, band)), 0.9);
		}
		if (family == 3) {
			float around = box(p, o.low - vec2(0.13, 0.16), o.high + vec2(0.13, 0.2), vec2(pixel));
			vec3 color = mix(tone, pale, around);
			if (level < 2) {
				// Rusticated courses on the first floors.
				color = tone * 0.82 * (1.0 - 0.35 * lines(m.y, 0.5, 0.02, pixel));
			}
			return vec4(color, 0.88);
		}
		// White towers with one stripe of another colour from top to bottom.
		vec3 accent = pick(seed, 3) == 0 ? vec3(0.16, 0.095, 0.055) : (pick(seed, 3) == 1 ? vec3(0.13, 0.135, 0.14) : tone * 0.6);
		float stripe = step(0.5, float(column % 3 == 2));
		return vec4(mix(tone, accent, stripe) * (1.0 - 0.12 * lines(m.y, storey, 0.012, pixel)), 0.85);
	}
	if (kind == OFFICE) {
		if (family == 3) {
			float grain = 0.86 + 0.28 * mix(hash(floor(m * 140.0)), 0.5, smoothstep(0.004, 0.015, pixel));
			vec3 color = tone * grain * (0.9 + 0.2 * hash(floor(m / vec2(bay * 0.5, storey * 0.5)) + float(seed)));
			return vec4(color * (1.0 - 0.35 * max(lines(m.x, bay * 0.5, 0.005, pixel), lines(m.y, storey * 0.5, 0.005, pixel))), 0.28);
		}
		if (family == 1) {
			return vec4(tone * (1.0 - 0.3 * max(lines(m.x, bay, 0.008, pixel), lines(p.y, storey, 0.008, pixel))), pick(seed, 2) == 0 ? 0.45 : 0.85);
		}
		if (family == 4) {
			return vec4(tone * small_tile(m, 0.05, pixel), 0.45);
		}
		return vec4(tone * cast_concrete(m, pixel), 0.8);
	}
	if (kind == SHOP) {
		if (family == 1) {
			return vec4(tone * small_tile(m, 0.15, pixel), 0.3);
		}
		if (family == 2) {
			return vec4(tone * (1.0 - 0.4 * max(lines(m.x, bay * 0.5, 0.01, pixel), lines(m.y, 1.55, 0.01, pixel))), 0.4);
		}
		if (family == 4) {
			return vec4(pick(seed, 2) == 0 ? brick * brick_work(m, pixel) : tone * block_work(m, pixel), 0.92);
		}
		float around = box(p, o.low - vec2(0.12, 0.14), o.high + vec2(0.12, 0.2), vec2(pixel));
		return vec4(mix(tone, pale, around * step(0.5, float(family == 0))), 0.9);
	}
	if (kind == HOUSE) {
		vec3 color = family == 1 && pick(seed, 2) == 0 ? brick * brick_work(m, pixel) : tone;
		// A wainscot of tile or stone against the splashing rain.
		if (family != 3 && m.y < 0.95) {
			color = pick(seed, 3) == 0 ? vec3(0.19, 0.175, 0.16) * (0.7 + 0.6 * hash(floor(m / vec2(0.31, 0.17)))) : mix(tone, vec3(0.13, 0.075, 0.05), 0.65) * small_tile(m, 0.15, pixel);
		}
		float around = box(p, o.low - 0.1, o.high + 0.1, vec2(pixel));
		return vec4(mix(color, pale, around * step(0.5, float(family == 3 || family == 0))), 0.9);
	}
	if (kind == PUBLIC) {
		float band = step(p.y, 0.6);
		vec3 color = mix(tone, pick(seed, 2) == 0 ? vec3(0.11, 0.17, 0.25) : tone * 0.7, band * step(0.5, float(family < 2)));
		return vec4(color * (1.0 - 0.15 * lines(m.x, bay, 0.01, pixel)), 0.85);
	}
	vec3 shed = family < 2 ? brick * brick_work(m, pixel) : (family == 2 ? vec3(0.24, 0.235, 0.225) * block_work(m, pixel) : tone);
	return vec4(shed, 0.92);
}

// A mural: broad shapes in a few strong colours that fill a blind wall.
vec3 mural(vec2 m, float seed) {
	vec2 q = m / 9.0 + vec2(hash(vec2(seed, 1.0)), hash(vec2(seed, 2.0))) * 7.0;
	q += 0.55 * vec2(noise(q * 1.3), noise(q * 1.3 + 9.0));
	float a = noise(q + 3.0);
	float b = noise(q * 1.7 + 20.0);
	float hue = hash(vec2(seed, 5.0));
	vec3 ground = 0.17 + 0.15 * cos(6.283 * (hue + vec3(0.0, 0.33, 0.67)));
	vec3 one = 0.20 + 0.18 * cos(6.283 * (hue + 0.42 + vec3(0.0, 0.33, 0.67)));
	vec3 two = 0.20 + 0.18 * cos(6.283 * (hue + 0.68 + vec3(0.0, 0.33, 0.67)));
	vec3 color = mix(ground, one, step(0.52, a));
	color = mix(color, two, step(0.60, b));
	float line = min(abs(a - 0.52), abs(b - 0.60));
	return mix(vec3(0.02), color, smoothstep(0.008, 0.014, line));
}

#include "res://world/landmark_looks.gdshaderinc"

void fragment() {
	int seed = int(data.r * 255.0 + 0.5);
	int code = int(data.g * 255.0 + 0.5);
	int kind = code & 15;
	bool front = (code & FACES_STREET) != 0;
	float floors = max(data.b * 255.0, 1.0);
	float s = float(seed);
	float distance_m = length(VERTEX);
	bool shop = (code & SHOP_FRONT) != 0;
	float bay = shop || data.a == 0.0 || kind == GALLERY ? 1.0 : data.a * 255.0 / 32.0;
	// Metres along the wall and above the street.
	vec2 m = vec2(UV.x * bay, UV.y);
	vec2 dx = dFdx(m);
	vec2 dy = dFdy(m);
	vec2 aa = (abs(dx) + abs(dy)) * 0.7 + 0.0005;
	float pixel = max(aa.x, aa.y);
	float stain = grime(m, s);

	vec3 wall = wall_tone(kind, seed);
	vec3 spray = hash(vec2(s, 9.1)) > 0.3 ? vec3(0.012) : vec3(0.30, 0.30, 0.32);
	float shine = 0.88;
	float metal = 0.0;
	vec3 glow = vec3(0.0);
	vec3 ray = normalize(at - CAMERA_POSITION_WORLD);
	vec3 outside = normalize(out_dir);
	vec3 along = cross(vec3(0.0, 1.0, 0.0), outside);

	if (shop) {
		// A row of fronts: glass, a sign above it, or a shutter already down.
		// Each front is its own quad, starting at a multiple of 200 m along u.
		float width = data.a * 255.0 / 16.0;
		float index = -floor(UV.x / 200.0);
		vec2 p = vec2(clamp(width + UV.x + (index - 1.0) * 200.0, 0.0, width), UV.y);
		float luck = hash(vec2(index, s));
		bool bar_front = (code & NIGHT_LIFE) != 0;
		float open = bar_front ? step(luck, mix(0.55, 1.0, night)) : step(luck, mix(0.95, 0.5, night));
		// Pillars between the shops keep the finish of the building or of the shop.
		float finish = hash(vec2(index, s + 7.0));
		vec3 owned = plaster_tone(int(finish * 97.0));
		wall = finish < 0.4 ? wall : owned * (finish < 0.75 ? small_tile(p, 0.15, pixel) : 1.0);
		wall *= stain;
		wall *= mix(0.55, 1.0, smoothstep(0.0, 0.35, p.y));
		float tall = mix(2.35, 2.8, hash(vec2(index, s + 17.0)));
		vec2 low = vec2(0.28, luck < 0.5 ? 0.08 : 0.42);
		vec2 high = vec2(width - 0.28, tall);
		float glass = box(p, low, high, aa);
		// The glass stands back from the pillars.
		vec3 r = vec3(dot(ray, along), ray.y, max(dot(ray, -outside), 0.08));
		vec2 q = p + r.xy / r.z * 0.22;
		float pane = glass * box(q, low, high, aa);
		wall = mix(wall, wall * (q.y > high.y ? 0.35 : 0.6), glass * (1.0 - pane));
		float sign_area = box(p, vec2(0.12, 2.92), vec2(width - 0.12, 3.72), aa);
		vec3 brand = 0.5 + 0.5 * cos(6.283 * (hash(vec2(index, s + 5.0)) + vec3(0.0, 0.33, 0.67)));
		brand = mix(vec3(dot(brand, vec3(0.33))), brand, 0.75);
		vec3 inside = mix(vec3(1.0, 0.82, 0.58), vec3(0.86, 0.94, 1.0), step(0.5, hash(vec2(index, s + 2.0))));
		// No name twice in a building. Bars as in style.rs, for their blade signs.
		int number = int(index + 0.5);
		int drawn = bar_front ? (seed * 7 + number * 3) % NIGHT_NAMES : (seed * 23 + number * 17) % SHOPS;
		int name = bar_front ? drawn + (drawn < 3 ? 33 : 67) : drawn + (drawn < 28 ? 0 : FIRST_MORE - 28);
		vec3 view = vec3(0.45);
		if (open > 0.5 && pane > 0.0) {
			vec3 enter = vec3(clamp(q, vec2(0.0), vec2(width, 3.1)), 0.0);
			view = bar_front ? bar_light(ray, outside, enter, vec3(width, 3.1, 6.0), luck) : shop_light(ray, outside, enter, vec3(width, 3.1, 5.0), luck, TRADES[bar_front ? 0 : drawn]);
		}
		// Glass panes with posts, one of them the door.
		float panes = max(2.0, floor(width / 1.4));
		float posts = 1.0 - smoothstep(0.02, 0.035 + aa.x, abs(fract(q.x / width * panes + 0.5) - 0.5) * width / panes);
		posts = max(posts, 1.0 - smoothstep(0.02, 0.035 + aa.y, abs(q.y - 2.1)));
		if (bar_front) {
			// Rolled up all the way, with nothing between the bar and the street.
			posts = 0.0;
			inside = vec3(1.0);
		}
		float shutter = 0.75 + 0.25 * step(0.5, fract(q.y / 0.11));
		vec3 slats = finish < 0.5 ? vec3(0.17, 0.175, 0.18) : mix(vec3(0.17), owned, 0.6);
		vec3 closed = slats * mix(shutter, 0.88, smoothstep(12.0, 40.0, distance_m));
		closed = mix(closed, spray, 0.9 * tag_ink(m, s, 0.45, dx, dy));
		vec3 metalwork = finish < 0.6 ? vec3(0.22, 0.225, 0.23) : vec3(0.03);
		wall = mix(wall, mix(closed, mix(vec3(0.02), metalwork, posts), open), pane);
		shine = mix(shine, mix(0.55, 0.08, open), pane);
		glow += inside * view * pane * open * (1.0 - posts) * mix(0.15, bar_front ? 1.5 : 1.2, night);
		// Either a light box with dark letters or lit letters on a dark board.
		vec2 ink = sign_ink(p - vec2(0.0, 3.325), width, float(name), dx, dy);
		float boxed = step(0.45, hash(vec2(index, s + 41.0)));
		float pale = step(0.6, hash(vec2(index, s + 43.0)));
		vec3 board = mix(brand * 0.10, mix(brand * 0.65, vec3(0.75, 0.72, 0.64), pale), boxed);
		vec3 letter = mix(mix(brand, vec3(1.0), 0.45), mix(vec3(0.92), brand * 0.12, pale), boxed);
		float marks = max(ink.r, ink.g * 0.8);
		wall = mix(wall, mix(board, letter, marks) * 0.6, sign_area);
		float bright = open * night * sign_area;
		if (bar_front) {
			// Neon: tubes for the letters, a halo round them and a line along the
			// opening. One in six has a bad contact.
			vec3 tube = neon_tone(hash(vec2(index, s + 51.0)));
			vec3 second = neon_tone(hash(vec2(index, s + 53.0)));
			float bad = step(hash(vec2(index, s + 57.0)), 0.16);
			float alive = 1.0 - bad * step(0.72, hash(vec2(floor(TIME * 9.0), index))) * 0.85;
			wall = mix(wall, vec3(0.015), sign_area * (1.0 - marks));
			vec2 off = abs(p - vec2(width * 0.5, 3.32)) - vec2(width * 0.5 - 0.22, 0.30);
			float frame = abs(max(off.x, off.y));
			float line = within(frame, 0.018, pixel) + 0.10 * exp(-frame * 9.0);
			float arch = max(abs(p.x - width * 0.5) - width * 0.5 + 0.2, abs(p.y) - tall - 0.06);
			line += (within(abs(arch), 0.02, pixel) + 0.12 * exp(-abs(arch) * 7.0)) * step(p.y, 2.95);
			glow += (mix(tube, vec3(1.0), 0.25) * marks * 2.6 * sign_area + second * line * 1.7) * alive * mix(0.05, 1.0, night);
		} else {
			glow += mix(board * boxed * 0.85, letter * mix(2.2, 0.95, boxed), marks) * bright;
		}
	} else if (kind == PAINTED) {
		wall = paint(data.r) * (0.58 + 0.45 * stain);
		// The joints of the formwork show through the paint.
		float close = 1.0 - smoothstep(14.0, 45.0, distance_m);
		wall *= 1.0 - 0.22 * close * step(fract(m.y / 1.22), 0.012) - 0.10 * close * step(fract(UV.x / 0.31), 0.05);
		wall *= 0.94 + 0.1 * mix(0.5, noise(UV * 9.0), close);
		shine = 0.6;
		// Flood lights at the foot pick the coloured ones out of the skyline.
		float vivid = max(wall.r, max(wall.g, wall.b)) - min(wall.r, min(wall.g, wall.b));
		float lift = 0.16 + 0.55 * exp(-max(UV.y - 1.0, 0.0) * 0.13) + 0.22 * smoothstep(20.0, 23.0, UV.y);
		glow = wall * vec3(1.0, 0.86, 0.7) * night * lift * smoothstep(0.08, 0.3, vivid);
	} else if (kind == GALLERY) {
		float tall = data.a * 255.0 / 8.0;
		float y = UV.y - data.b * 255.0 / 8.0;
		// Two floors of glass from slab to slab between bands of raw concrete.
		float slab = tall * 0.47;
		vec2 pane = y < slab ? vec2(0.95, slab - 0.35) : vec2(slab + 0.35, tall - 1.15);
		float glass = smoothstep(pane.x - aa.y, pane.x + aa.y, y) * (1.0 - smoothstep(pane.y - aa.y, pane.y + aa.y, y));
		float blur = smoothstep(0.25, 0.8, aa.x / 1.55 * 2.0);
		float post = 1.0 - smoothstep(0.035, 0.05 + aa.x, abs(fract(UV.x / 1.55 + 0.5) - 0.5) * 1.55);
		post = mix(post, 0.06, blur);
		// Boards left their mark on the concrete.
		vec3 concrete = vec3(0.30, 0.29, 0.27) * (0.45 + 0.6 * stain);
		concrete *= 1.0 - 0.12 * (1.0 - blur) * step(fract(y / 0.22), 0.07);
		vec3 view = vec3(0.24, 0.23, 0.22);
		if (glass > 0.0 && blur < 1.0) {
			vec3 ray = normalize(at - CAMERA_POSITION_WORLD);
			vec3 seen = gallery_light(ray, normalize(out_dir), vec2(UV.x, y - pane.x + 0.1), pane.y - pane.x + 0.2, y < slab ? 9.0 : 24.0);
			view = mix(seen, view, blur);
		}
		wall = mix(concrete, mix(vec3(0.02, 0.024, 0.028), vec3(0.05), post), glass);
		shine = mix(0.85, mix(0.08, 0.5, post), glass);
		glow = vec3(1.0, 0.93, 0.82) * view * glass * (1.0 - post) * mix(0.12, 1.35, night);
		glow += concrete * (1.0 - glass) * night * 0.10;
	} else if (kind == LANDMARK) {
		Wall famous = landmark_wall(seed, m, bay, floors * 0.5, ray, outside, normalize(along), aa, stain, front);
		wall = famous.tone;
		glow = famous.glow * 1.5;
		shine = famous.shine;
		metal = famous.metal;
	} else if (data.a == 0.0) {
		// A blind wall, against a neighbour that is gone or lower: bare render,
		// patches, the ghosts of the slabs, and whoever came with paint.
		bool tower = floors > 7.5;
		float bare = hash(vec2(s, 61.0));
		if (bare < 0.45) {
			wall = vec3(0.225, 0.215, 0.20) * (bare < 0.15 ? block_work(m, pixel) : 1.0);
		} else {
			wall *= 0.92;
		}
		// Where the render was mended, in a slightly different tone.
		float mend = smoothstep(0.62, 0.65, noise(m * vec2(0.16, 0.22) + s) + 0.10 * noise(m * 2.3));
		wall *= stain * (0.94 + 0.10 * mend);
		wall *= 1.0 - 0.13 * lines(m.y - GROUND_FLOOR, 3.1, 0.05, pixel);
		if (tower && hash(vec2(s, 63.0)) < 0.16) {
			float frame = smoothstep(6.0, 6.1, m.y) * (1.0 - smoothstep(floors * 3.1 - 2.5, floors * 3.1 - 2.4, m.y));
			wall = mix(wall, mural(m, s) * (0.7 + 0.4 * stain), frame);
		}
		vec3 band = hash(vec2(s, 9.1)) < 0.5 ? vec3(0.42, 0.45, 0.5) : vec3(0.55, 0.36, 0.28);
		wall *= mix(vec3(1.0), band, within(m.y, 1.1, aa.y) * step(0.5, hash(vec2(s, 23.9))));
		wall = mix(wall, spray, 0.85 * tag_ink(m, s, 0.28, dx, dy));
	} else {
		float storey = kind == HOUSE ? 2.9 : 3.1;
		float base = kind != HOUSE && floors > 3.5 ? GROUND_FLOOR : 0.0;
		int level = int(floor((m.y - base) / storey));
		// Seen from the street the bays count from right to left.
		int column = int(floor(-UV.x));
		vec2 p = vec2(fract(UV.x) * bay, m.y - base - float(level) * storey);
		if (level < 0) {
			level = -1;
			p.y = m.y;
		}
		float top_level = floors - (base > 0.0 ? 1.0 : 0.0);
		float usable = step(float(level) + 0.5, top_level) * step(level < 0 ? 0.0 : -0.5, level < 0 ? base - 0.5 : 0.0);
		Opening o = opening_at(kind, seed, column, level, bay, storey, front);
		vec4 look = wall_look(kind, seed, m, p, bay, storey, column, level, o, pixel);
		wall = look.rgb * stain;
		shine = look.a;
		// Rain washes the sills, and leaves the dirt right below them.
		float below = o.low.y - p.y;
		wall *= 1.0 - 0.22 * step(0.0, below) * exp(-below * 2.2) * step(o.low.x, p.x) * step(p.x, o.high.x) * noise(vec2(m.x * 9.0, s));
		if (level < 0 || base == 0.0) {
			// Mud and exhaust at the foot.
			wall *= mix(0.62, 1.0, smoothstep(0.0, 0.7, m.y + 0.25 * noise(m * 3.0)));
		}

		// Far away single windows are smaller than a pixel: use their average.
		float blur = smoothstep(0.25, 0.9, max(aa.x / bay, aa.y / storey) * 2.0);
		vec2 size = max(o.high - o.low, vec2(0.0));
		float cover = size.x * size.y / (bay * (level < 0 ? GROUND_FLOOR : storey)) * usable;
		float window = box(p, o.low, o.high, aa) * usable * step(0.05, size.y);
		vec3 r = vec3(dot(ray, along), ray.y, max(dot(ray, -outside), 0.08));
		vec2 q = p + r.xy / r.z * o.depth;
		float pane = window * box(q, o.low, o.high, aa);
		// The sides of the hole: dark above, lit by the sky below.
		vec3 cheek = wall * (q.y > o.high.y ? 0.38 : (q.y < o.low.y ? 1.02 : 0.62));
		vec3 color = mix(wall, cheek, window * (1.0 - blur));

		vec2 room = vec2(float(column), float(level));
		float luck = hash(room + s * 1.37);
		float drawn = hash(room + s * 0.7);
		int type = o.type;
		// Aluminium, bronze or white paint, the same in the whole building.
		vec3 frames = pick(seed, 4) == 0 ? vec3(0.028, 0.028, 0.030) : (pick(seed, 4) == 1 ? vec3(0.095, 0.062, 0.035) : (pick(seed, 4) == 2 ? vec3(0.42, 0.42, 0.40) : vec3(0.24, 0.245, 0.25)));
		if (type == GARAGE || type == DOOR || type == BREEZE_BLOCKS) {
			vec3 leaf;
			if (type == GARAGE) {
				leaf = (pick(seed, 3) == 0 ? vec3(0.10, 0.075, 0.05) : vec3(0.19, 0.195, 0.20)) * mix(0.55 + 0.6 * step(0.25, fract(q.y / 0.13)), 0.95, smoothstep(0.02, 0.1, pixel));
			} else if (type == DOOR) {
				leaf = vec3(0.135, 0.070, 0.038) * (0.8 + 0.4 * noise(q * vec2(30.0, 2.0)));
				leaf *= 1.0 - 0.45 * max(within(abs(abs(q.x - bay * 0.5) - 0.3), 0.012, pixel), within(abs(fract(q.y / 0.7) - 0.5) * 0.7, 0.012, pixel));
			} else {
				// Hollow blocks that let the air through.
				vec2 hole = (abs(fract(p / 0.2) - 0.5)) * 0.2;
				float solid = 1.0 - within(max(hole.x, hole.y), 0.062, pixel);
				leaf = look.rgb * mix(0.10, 1.05, mix(solid, 0.62, smoothstep(0.03, 0.12, pixel)));
			}
			color = mix(color, leaf * (0.85 + 0.2 * stain), pane);
			shine = mix(shine, 0.6, pane);
			cover = 0.0;
			window = 0.0;
			wall = color;
		} else {
			float middle = (o.low.x + o.high.x) * 0.5;
			float frame = pane * (1.0 - box(q, o.low + 0.045, o.high - 0.045, aa));
			float bar;
			if (type == CURTAIN_WALL) {
				// A sheet of glass, with an opaque strip in front of every slab.
				bar = within(abs(q.y - 0.75), 0.02, pixel);
			} else if (type == RIBBON) {
				bar = lines(q.x - 0.1, max(bay * 0.5, 0.9), 0.022, pixel);
			} else if (type == SMALL_PANES) {
				bar = max(lines(q.x, 0.42, 0.014, pixel), lines(q.y, 0.32, 0.014, pixel));
			} else if (type == LOBBY) {
				bar = max(lines(q.x - o.low.x, size.x / max(2.0, floor(size.x / 1.1)), 0.02, pixel), within(abs(q.y - 2.3), 0.025, pixel));
			} else {
				bar = within(abs(q.x - middle), 0.022, pixel);
			}
			frame = max(frame, pane * bar);

			float room_width = bay;
			float room_x = q.x;
			float lit_share = type == LOBBY ? 1.0 : (kind == APARTMENTS || kind == HOUSE ? 0.36 : 0.22);
			if (kind == OFFICE && level >= 0) {
				// Offices light up by the floor: cleaning crews and late shifts.
				room.x = floor(float(column) / 5.0);
				room_width = bay * 5.0;
				room_x = (4.0 - float(column - int(room.x) * 5)) * bay + q.x;
				luck = hash(room + s * 1.37);
				lit_share = hash(vec2(float(level), s + 3.0)) < 0.35 ? 0.75 : 0.10;
			}
			float lit = step(luck, lit_share) * night;
			float warm = hash(room + s * 2.11 + 4.0);
			vec3 lamp = kind == OFFICE ? vec3(0.80, 0.92, 1.0) : mix(vec3(1.0, 0.62, 0.30), vec3(1.0, 0.86, 0.66), warm);
			if (kind == APARTMENTS && warm > 0.9 && level >= 0) {
				lamp = vec3(0.40, 0.58, 1.0); // Someone watching TV.
			}
			float strength = mix(0.35, 1.0, hash(room + 11.0 + s));

			// Curtains and blinds, each household its own. They show by day too.
			float cloth = 0.0;
			float blind = 0.0;
			if (type != LOBBY && type != SMALL_PANES) {
				float edge = 0.13 + 0.3 * fract(drawn * 7.0);
				float aside = abs((q.x - middle) / max(size.x, 0.1));
				cloth = kind == OFFICE ? 0.0 : smoothstep(edge, edge + 0.02, aside);
				cloth = max(cloth, step(drawn, kind == OFFICE ? 0.0 : 0.22));
				blind = step(o.high.y - size.y * fract(drawn * 3.7) * 0.9, q.y) * step(kind == OFFICE ? 0.45 : 0.62, fract(drawn * 5.3)) * (1.0 - cloth);
			}
			float inside = 0.45;
			if (lit > 0.0 && blur < 1.0) {
				inside = room_light(ray, outside, vec3(clamp(room_x, 0.0, room_width), clamp(q.y, 0.0, storey), 0.0), vec3(room_width, storey, 3.8 + 2.0 * warm), kind == OFFICE, luck * 60.0);
				inside = mix(inside, 0.34 + 0.1 * sin(q.x * 46.0 + drawn * 20.0), cloth);
				inside = mix(inside, 0.30 + 0.07 * sin(q.y * 125.0), blind);
			}
			strength *= inside;

			// The glass: what hangs behind it, and the street it mirrors.
			vec3 cloth_tone = mix(vec3(0.21, 0.20, 0.18), plaster_tone(int(drawn * 90.0)) * 0.55, step(0.6, fract(drawn * 11.0)));
			vec3 behind = vec3(0.020, 0.023, 0.026);
			behind = mix(behind, cloth_tone * (0.8 + 0.2 * sin(q.x * 46.0 + drawn * 20.0)), cloth * 0.75);
			behind = mix(behind, vec3(0.17, 0.165, 0.155) * mix(0.8 + 0.25 * step(0.5, fract(q.y / 0.05)), 0.92, smoothstep(0.01, 0.04, pixel)), blind * 0.8);
			// The top of a deep window lies in the shade of the wall.
			behind *= mix(1.0, 0.55, smoothstep(o.high.y - 0.4, o.high.y, q.y) * step(0.1, o.depth));
			float coat = 0.0;
			vec3 tint = vec3(0.30);
			if (type == CURTAIN_WALL && kind == OFFICE) {
				const vec3 COATS[4] = {vec3(0.20, 0.27, 0.34), vec3(0.18, 0.255, 0.235), vec3(0.27, 0.195, 0.125), vec3(0.15, 0.155, 0.165)};
				tint = COATS[pick(seed, 4)];
				coat = family_of(seed) == 0 ? 0.85 : 0.55;
				behind = mix(behind, tint * 0.10, 0.7);
				if (q.y < 0.75 && family_of(seed) == 0) {
					behind = tint * 0.16;
					lit = 0.0;
				}
			}
			vec2 tilt = (vec2(hash(room + 71.0), hash(vec2(float(column), float(level)) + 72.0)) - 0.5) * 0.045 * (1.0 - blur);
			vec3 glass_out = normalize(outside + along * tilt.x + vec3(0.0, tilt.y, 0.0));
			vec4 other_side = mirrored_city(reflect(ray, glass_out), m.y);
			float facing = 1.0 - clamp(dot(-ray, glass_out), 0.0, 1.0);
			float mirror = mix(0.05 + 0.6 * pow(facing, 4.0), 0.75, coat);
			vec3 day = other_side.rgb * mix(vec3(1.0), tint * 2.2, coat) * (1.0 - night) * mirror * other_side.a;
			vec3 pane_color = behind + day;
			float open_sky = 1.0 - other_side.a;
			float glass = pane * (1.0 - frame);

			vec3 framed = mix(color, mix(pane_color, frames, frame), pane);
			if (type == SHUTTERS) {
				// Wooden leaves folded back on both sides, or closed.
				float leaves = step(0.55, drawn) * window;
				vec3 paint_tone = pick(seed, 2) == 0 ? vec3(0.055, 0.105, 0.075) : vec3(0.125, 0.068, 0.038);
				vec3 slat = paint_tone * mix(0.6 + 0.6 * step(0.35, fract(p.y / 0.07)), 0.95, smoothstep(0.012, 0.05, pixel));
				framed = mix(framed, slat, leaves);
				glass *= 1.0 - leaves;
			}
			bool barred = level == 0 && base == 0.0 && (kind == HOUSE || kind == SHOP) && type != LOBBY && hash(room + s + 90.0) < 0.7;
			if (barred) {
				// Iron bars on everything a hand can reach.
				float iron = max(lines(p.x, 0.12, 0.008, pixel), lines(p.y - 0.1, 0.55, 0.01, pixel)) * window;
				framed = mix(framed, vec3(0.03), iron * (1.0 - smoothstep(0.03, 0.10, pixel)));
				framed *= mix(1.0, 0.8, window * smoothstep(0.03, 0.10, pixel));
				glass *= 1.0 - iron;
			}
			wall = mix(framed, mix(look.rgb * stain, mix(vec3(0.035, 0.040, 0.046), tint * 0.3, coat) + day * 0.8, cover), blur);
			shine = mix(mix(shine, 0.07, glass), mix(shine, 0.22, cover), blur);
			metal = coat * mix(glass, cover, blur) * open_sky;
			wall = mix(wall, tint, metal);
			glow += lamp * mix(glass * lit * strength, vec3(cover * lit_share * 0.3 * night).x, blur * 0.8) * 1.5;
			if (blur < 0.6) {
				NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(along * tilt.x + vec3(0.0, tilt.y, 0.0), 0.0)).xyz * glass);
			}
		}
		if (kind == OFFICE && family_of(seed) == 4 && level >= 0) {
			// Slabs of concrete that keep the sun off the glass.
			float slat = step(0.62, fract((p.y + r.y / r.z * 0.1) / 0.45)) * window;
			wall = mix(wall, wall_tone(kind, seed) * 0.9 * stain, slat * (1.0 - blur));
			glow *= 1.0 - slat * (1.0 - blur);
		}
	}

	ALBEDO = wall * mix(1.0, 0.8, wetness);
	ROUGHNESS = shine;
	METALLIC = metal;
	EMISSION = glow * window_power;
	if (lamp_power > 0.0) {
		EMISSION += ALBEDO * street_glow(at, out_dir, UV.y, distance_m);
	}
}
