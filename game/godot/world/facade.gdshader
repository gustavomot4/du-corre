// Walls of the generated buildings. The data comes from tools/osm-import
// (buildings.rs) in COLOR: r = seed of the building, g = kind, plus 32 on walls
// that face a street, 64 on shop fronts and 128 on those that live by night, b = floors, a = width of a bay of
// windows in 1/32 m, of a shop front in 1/16 m, or 0 on a blind wall. UV.x counts
// bays from the corner; on blind walls it is metres, and each shop front starts at
// a multiple of 200 m. UV.y is metres above the street. Painted concrete keeps its
// colour in r; a gallery has the height of its foot and its own in b and a, in
// eighths of a metre. A shop front has the number of its name in b, or of its brand
// when g has 16. building_style.gdshaderinc turns the seed into a way to
// build: tile, brick and concrete, plaster, mouldings or glass. A landmark has
// its number in r and its height in b, in half metres; the Copan, which of its walls.
shader_type spatial;

#include "res://world/paint.gdshaderinc"
#include "res://world/building_style.gdshaderinc"
#include "res://world/masonry.gdshaderinc"
#include "res://world/shop_rooms.gdshaderinc"
#include "res://world/brands.gdshaderinc"
#include "res://world/street_glow.gdshaderinc"
#include "res://world/copan_sizes.gdshaderinc"

const float GROUND_FLOOR = 4.0;
/// The front belongs to a brand: b is its place in game/data/shops.toml.
const int BRAND = 16;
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
/// The arch of a porch, and a floor of parked cars.
const int PORCH = 10;
const int PARKED = 11;

/// 0 by day, 1 at night: how many lights are on inside.
uniform float night = 1.0;
uniform float wetness = 0.0;
uniform float window_power = 1.0;
/// Shop names and wall tags drawn by shop_signs.gd: r = letters, g = trim.
uniform sampler2D sign_map : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;
/// DcShops.table(): colours, room and hours of every name and brand.
uniform sampler2D shop_table : filter_nearest, repeat_disable, hint_default_black;
/// Hour of the day, for opening and closing.
uniform float hour = 21.0;

varying vec3 at;
varying vec3 out_dir;
varying flat vec4 data;
/// How far a wall of the Copan came forward, m.
varying float pulled;

void vertex() {
	pulled = 0.0;
	if (int(COLOR.r * 255.0 + 0.5) == WAVE && int(COLOR.g * 255.0 + 0.5) == LANDMARK) {
		// Of who plays, also while the sun draws its shadows.
		vec3 from = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz - MAIN_CAM_INV_VIEW_MATRIX[3].xyz;
		pulled = copan_pull(int(COLOR.b * 255.0 + 0.5), length(from));
		VERTEX += NORMAL * pulled;
	}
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

// One of the names, centred in a front `width` metres wide and `p.y` metres above
// the middle of the letters. Cells are `big` metres wide and shrink to fit.
vec2 sign_ink(vec2 p, float width, int index, float big, vec2 dx, vec2 dy) {
	float wide = min(big, width - 0.5);
	vec2 q = vec2((p.x - width * 0.5) / wide + 0.5, 0.5 - p.y * 8.0 / wide);
	if (q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0) {
		return vec2(0.0);
	}
	vec2 per_metre = SIGN_CELL * vec2(1.0, -8.0) / wide;
	return textureGrad(sign_map, sign_place(index, q), dx * per_metre, dy * per_metre).rg;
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
	vec2 per_metre = vec2(0.125, -TAG_HEIGHT) / 1.7;
	return textureGrad(sign_map, vec2((index + q.x) * 0.125, 1.0 - TAG_HEIGHT * q.y), dx * per_metre, dy * per_metre).r;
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
	/// How much of its height is a round top, m.
	float arch;
};

// 1 inside an opening, smooth over a pixel, given how much smaller than it is.
float hole(vec2 q, Opening o, float inset, vec2 aa) {
	float open = box(q, o.low + inset, o.high - inset, aa);
	if (o.arch < 0.02) {
		return open;
	}
	float wide = max((o.high.x - o.low.x) * 0.5 - inset, 0.01);
	float up = max((q.y - o.high.y + o.arch) / max(o.arch - inset, 0.01), 0.0);
	float d = length(vec2((q.x - (o.low.x + o.high.x) * 0.5) / wide, up)) - 1.0;
	float soft = max(aa.x, aa.y) / min(wide, o.arch);
	return open * mix(1.0, 1.0 - smoothstep(-soft, soft, d), step(0.0001, up));
}

// The opening of one bay on one floor. `level` is -1 on a street floor without
// shops.
Opening opening_at(int kind, int seed, int column, int level, float bay, float storey, bool front) {
	int family = family_of(seed);
	float luck = hash(vec2(float(column) + 0.5, float(seed) + 3.0));
	Opening o;
	o.depth = 0.16;
	o.type = SLIDING;
	o.arch = 0.0;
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
Coat wall_look(int kind, int seed, vec2 m, vec2 p, float bay, float storey, int column, int level, Opening o, float pixel, inout Relief relief) {
	int family = family_of(seed);
	vec3 tone = wall_tone(kind, seed);
	vec3 pale = trim_tone(kind, seed);
	float edge = min(p.x, bay - p.x);
	// Some let the damp in for years.
	float damp = hash(vec2(float(seed), 33.0));
	vec3 brick = pick(seed, 3) == 0 ? vec3(0.225, 0.115, 0.075) : vec3(0.265, 0.115, 0.062);
	if (level < 0) {
		// The plinth: stone, tile or the plaster of the rest.
		if (kind == OFFICE || family == 3) {
			float slab = hash(floor(m / vec2(0.9, 0.6)) + float(seed));
			vec3 stone = mix(vec3(0.17, 0.155, 0.145), vec3(0.24, 0.20, 0.165), hash(vec2(float(seed), 8.0)));
			stone *= 0.86 + 0.28 * slab;
			float joint = max(lines(m.x, 0.9, 0.004, pixel), lines(m.y, 0.6, 0.004, pixel));
			relief.height -= 0.004 * joint;
			return coat_of(GRAIN_GRANITE, stone * (1.0 - 0.4 * joint));
		}
		if (family < 2) {
			return tiled(mix(tone, vec3(0.12, 0.10, 0.09), 0.55), 0.1);
		}
		return rendered(tone * 0.86, false, 0.16);
	}
	if (kind == APARTMENTS) {
		if (family == 0) {
			// Glass tile in two tones, one under the windows.
			float under = step(p.y, o.low.y) * step(o.low.x, p.x) * step(p.x, o.high.x);
			vec3 other = pick(seed, 4) < 2 ? pale : tone * 0.55;
			return tiled(mix(tone, other, under), 0.05);
		}
		if (family == 1) {
			float frame = max(within(edge, 0.14, pixel), within(p.y, 0.30, pixel));
			// The frame of concrete stands out of the brick that fills it.
			relief.height += 0.02 * frame;
			return coat_of(frame > 0.5 ? GRAIN_BOARDS : GRAIN_BRICK, mix(brick, tone, frame));
		}
		if (family == 2) {
			float around = box(p, o.low - 0.09, o.high + 0.09, vec2(pixel)) * step(0.01, o.high.x - o.low.x);
			float band = max(around, within(p.y, 0.14, pixel));
			Coat coat = rendered(mix(tone, pale, band), true, 0.0);
			coat.bumps = 1.0 - 0.8 * band;
			relief.height += 0.015 * band;
			return coat;
		}
		if (family == 3) {
			float around = box(p, o.low - vec2(0.13, 0.16), o.high + vec2(0.13, 0.2), vec2(pixel));
			vec3 color = mix(tone, pale, around);
			if (level < 2) {
				// Rusticated courses on the first floors.
				float groove = lines(m.y, 0.5, 0.02, pixel);
				color = tone * 0.82 * (1.0 - 0.35 * groove);
				relief.height -= 0.02 * groove;
			}
			relief.height += 0.03 * around;
			return rendered(color, false, damp * 0.2 - 0.05);
		}
		// White towers with one stripe of another colour from top to bottom.
		vec3 accent = pick(seed, 3) == 0 ? vec3(0.16, 0.095, 0.055) : (pick(seed, 3) == 1 ? vec3(0.13, 0.135, 0.14) : tone * 0.6);
		float stripe = step(0.5, float(column % 3 == 2));
		float joint = lines(m.y, storey, 0.012, pixel);
		relief.height -= 0.008 * joint;
		return rendered(mix(tone, accent, stripe) * (1.0 - 0.12 * joint), pick(seed, 2) == 0, 0.0);
	}
	if (kind == OFFICE) {
		if (family == 3) {
			vec3 color = tone * (0.9 + 0.2 * hash(floor(m / vec2(bay * 0.5, storey * 0.5)) + float(seed)));
			float joint = max(lines(m.x, bay * 0.5, 0.005, pixel), lines(m.y, storey * 0.5, 0.005, pixel));
			relief.height -= 0.006 * joint;
			return coat_of(GRAIN_GRANITE, color * (1.0 - 0.35 * joint));
		}
		if (family == 1) {
			float joint = max(lines(m.x, bay, 0.008, pixel), lines(p.y, storey, 0.008, pixel));
			relief.height -= 0.012 * joint;
			// Render, or sheets of aluminium.
			Coat coat = coat_of(pick(seed, 2) == 0 ? GRAIN_NONE : GRAIN_PAINT, tone * (1.0 - 0.3 * joint));
			coat.shine = pick(seed, 2) == 0 ? 0.45 : coat.shine;
			return coat;
		}
		if (family == 4) {
			return tiled(tone, 0.05);
		}
		return coat_of(GRAIN_BOARDS, tone);
	}
	if (kind == SHOP) {
		if (family == 1) {
			return tiled(tone, 0.15);
		}
		if (family == 2) {
			float joint = max(lines(m.x, bay * 0.5, 0.01, pixel), lines(m.y, 1.55, 0.01, pixel));
			relief.height -= 0.012 * joint;
			Coat sheet = coat_of(GRAIN_NONE, tone * (1.0 - 0.4 * joint));
			sheet.shine = 0.4;
			return sheet;
		}
		if (family == 4) {
			return pick(seed, 2) == 0 ? coat_of(GRAIN_BRICK, brick) : coat_of(GRAIN_BLOCK, tone);
		}
		float around = box(p, o.low - vec2(0.12, 0.14), o.high + vec2(0.12, 0.2), vec2(pixel)) * step(0.5, float(family == 0));
		relief.height += 0.03 * around;
		return rendered(mix(tone, pale, around), family == 3, damp * 0.34 - 0.10);
	}
	if (kind == HOUSE) {
		Coat coat;
		// A wainscot of tile or stone against the splashing rain.
		if (family != 3 && m.y < 0.95) {
			if (pick(seed, 3) != 0) {
				return tiled(mix(tone, vec3(0.13, 0.075, 0.05), 0.65), 0.15);
			}
			vec3 stone = vec3(0.19, 0.175, 0.16) * (0.7 + 0.6 * hash(floor(m / vec2(0.31, 0.17))));
			float joint = max(lines(m.x, 0.31, 0.006, pixel), lines(m.y, 0.17, 0.006, pixel));
			relief.height -= 0.012 * joint;
			coat = rendered(stone * (1.0 - 0.4 * joint), false, 0.0);
			coat.bumps = 2.0;
			return coat;
		}
		float around = box(p, o.low - 0.1, o.high + 0.1, vec2(pixel)) * step(0.5, float(family == 3 || family == 0));
		if (family == 1 && pick(seed, 2) == 0) {
			coat = coat_of(GRAIN_BRICK, brick);
		} else {
			coat = rendered(mix(tone, pale, around), pick(seed, 2) == 0, (damp * 0.34 - 0.10) * (1.0 - around));
		}
		coat.bumps = 1.0 - 0.8 * around;
		relief.height += 0.02 * around;
		return coat;
	}
	if (kind == PUBLIC) {
		float band = step(p.y, 0.6);
		vec3 color = mix(tone, pick(seed, 2) == 0 ? vec3(0.11, 0.17, 0.25) : tone * 0.7, band * step(0.5, float(family < 2)));
		return rendered(color * (1.0 - 0.15 * lines(m.x, bay, 0.01, pixel)), family == 4, damp * 0.3 - 0.08);
	}
	if (family < 2) {
		return coat_of(GRAIN_BRICK, brick);
	}
	if (family == 2) {
		return coat_of(GRAIN_BLOCK, vec3(0.24, 0.235, 0.225));
	}
	return rendered(tone, family == 3, 0.24);
}

#include "res://world/typology_looks.gdshaderinc"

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

struct Front {
	vec3 tone;
	vec3 glow;
	float shine;
	float solid;
	vec2 lean;
};

// Whether a door with these hours is open; `closes` above 24 is after midnight.
float is_open(float opens, float closes) {
	return max(step(opens, hour) * step(hour, closes), step(hour + 24.0, closes));
}

// Metres from the left end of a front and above the pavement.
vec2 on_front(vec2 uv, float width, float index) {
	return vec2(clamp(width + uv.x + (index - 1.0) * 200.0, 0.0, width), uv.y);
}

// The pillars between the shops keep the finish of the building or of the shop.
Coat shop_coat(vec2 uv, int code, int cell, float s, vec3 wall) {
	float index = -floor(uv.x / 200.0);
	bool chain = (code & BRAND) != 0;
	vec3 paint_tone = texelFetch(shop_table, ivec2(cell, chain ? 3 : 0), 0).rgb * 0.6;
	if (chain) {
		return tiled(paint_tone, 0.3);
	}
	float finish = hash(vec2(index, s + 7.0));
	vec3 owned = mix(plaster_tone(int(finish * 97.0)), paint_tone, 0.55);
	if (finish < 0.4) {
		return rendered(wall, false, 0.0);
	}
	return finish < 0.75 ? tiled(owned, 0.15) : rendered(owned, true, 0.0);
}

// One shop: glass, a sign above it, or a shutter already down. Each front is its own
// quad, starting at a multiple of 200 m along u.
Front shop_front(vec2 uv, float width, int code, int cell, float s, vec4 skin, float stain, vec3 ray, vec3 outside, vec3 along, vec2 dx, vec2 dy, vec2 aa, float distance_m) {
	Front made;
	float pixel = max(aa.x, aa.y);
	float index = -floor(uv.x / 200.0);
	vec2 p = on_front(uv, width, index);
	float luck = hash(vec2(index, s));
	bool bar_front = (code & NIGHT_LIFE) != 0;
	bool chain = (code & BRAND) != 0;
	int row = chain ? 3 : 0;
	vec4 one = texelFetch(shop_table, ivec2(cell, row), 0);
	vec4 two = texelFetch(shop_table, ivec2(cell, row + 1), 0);
	vec4 three = texelFetch(shop_table, ivec2(cell, row + 2), 0);
	int room = int(one.a + 0.5);
	vec3 paint_tone = one.rgb;
	vec3 letter_tone = two.rgb;
	float opens = two.a;
	float closes = chain ? three.a : three.r;
	// Nobody opens on the dot, except who never closes.
	float late = closes - opens > 23.5 || closes == opens ? 0.0 : (luck - 0.5) * 1.3;
	float open = closes == opens ? 0.0 : is_open(opens + late, closes + late);
	// Six in ten leave the sign on for the street until one in the morning.
	float sleeping = step(1.0, hour) * step(hour, 12.0);
	float sign_on = max(open, step(hash(vec2(index, s + 3.0)), chain ? 0.95 : 0.6) * (1.0 - sleeping));
	if (closes == opens) {
		sign_on = 0.0;
	}

	float finish = hash(vec2(index, s + 7.0));
	vec3 owned = mix(plaster_tone(int(finish * 97.0)), paint_tone * 0.6, 0.55);
	vec3 wall = skin.rgb * stain;
	// How much of the wall's own relief is left, and the relief of the rest.
	made.solid = 1.0;
	made.lean = vec2(0.0);
	wall *= mix(0.55, 1.0, smoothstep(0.0, 0.35, p.y));
	float tall = chain ? 2.66 : mix(2.35, 2.8, hash(vec2(index, s + 17.0)));
	vec2 low = vec2(0.28, luck < 0.5 || chain ? 0.08 : 0.42);
	vec2 high = vec2(width - 0.28, tall);
	float glass = box(p, low, high, aa);
	// The glass stands back from the pillars.
	vec3 r = vec3(dot(ray, along), ray.y, max(dot(ray, -outside), 0.08));
	vec2 q = p + r.xy / r.z * 0.22;
	float pane = glass * box(q, low, high, aa);
	wall = mix(wall, wall * (q.y > high.y ? 0.35 : 0.6), glass * (1.0 - pane));

	vec3 view = vec3(0.45);
	bool night_room = bar_front || room == BAR;
	if (open > 0.5 && pane > 0.0) {
		vec3 enter = vec3(clamp(q, vec2(0.0), vec2(width, 3.1)), 0.0);
		if (night_room) {
			view = bar_light(ray, outside, enter, vec3(width, 3.1, 6.0), luck);
		} else if (distance_m > 75.0) {
			view = shop_from_afar(room, paint_tone);
		} else {
			view = shop_light(ray, outside, enter, vec3(width, 3.1, 5.0), luck, room, paint_tone, letter_tone);
			view = mix(view, shop_from_afar(room, paint_tone), smoothstep(50.0, 75.0, distance_m));
		}
	}
	// Glass panes with posts, one of them the door. Some shops just roll up.
	bool rolled = night_room || room == GREENGROCER || room == WORKSHOP || room == CHURCH_HALL || room == SOUND || (room == EATERY && luck > 0.35);
	float panes = max(2.0, floor(width / 1.4));
	float posts = 1.0 - smoothstep(0.02, 0.035 + aa.x, abs(fract(q.x / width * panes + 0.5) - 0.5) * width / panes);
	posts = max(posts, 1.0 - smoothstep(0.02, 0.035 + aa.y, abs(q.y - 2.1)));
	posts = rolled ? 0.0 : posts;
	vec3 inside = night_room ? vec3(1.0) : mix(vec3(1.0, 0.82, 0.58), vec3(0.86, 0.94, 1.0), step(0.5, hash(vec2(index, s + 2.0))));
	inside = room == BAKERY || room == PIZZA || room == LANTERNS ? vec3(1.0, 0.80, 0.56) : (room == PHARMACY || room == BUTCHER || room == MARKET ? vec3(0.92, 0.97, 1.0) : inside);

	// The shutter: bare steel or painted, with the name, posters or a tag on it.
	float drawn = hash(vec2(index, s + 29.0));
	// Each slat bulges, and dents from years of kicks and bumpers run across them.
	float slat = fract(q.y / 0.11);
	float near = 1.0 - smoothstep(0.02, 0.06, pixel);
	float ribs = mix(0.92, (1.0 - 0.55 * within(min(slat, 1.0 - slat) * 0.11, 0.006, pixel)) * (0.90 + 0.14 * slat), near);
	vec2 dent = vec2(noise(p * 1.7 + s), noise(p * 1.7 + s + 9.0)) - 0.5;
	vec2 slats_lean = vec2(0.0, (slat - 0.5) * 0.85) * near + dent * 0.14 * exp(-max(q.y - 0.4, 0.0) * 0.8);
	vec3 slats = drawn < 0.45 || chain ? paint_tone * 0.42 : (drawn < 0.7 ? vec3(0.17, 0.175, 0.18) : mix(vec3(0.17), owned, 0.6));
	if (drawn < 0.45 && !chain && closes != opens) {
		vec2 painted = sign_ink(p - vec2(0.0, 1.55), width, cell, 5.0, dx, dy);
		slats = mix(slats, letter_tone * 0.5, painted.r * 0.85);
	} else if (drawn < 0.6) {
		// Handbills in a row, half of them torn.
		vec2 bill = (p - vec2(0.7, 0.75)) / vec2(0.52, 0.74);
		vec2 id = floor(bill);
		vec2 m = fract(bill);
		float there = step(0.0, id.x) * step(id.x, floor((width - 1.4) / 0.52) - 1.0) * step(0.0, id.y) * step(id.y, 1.0) * step(0.35, hash(id + s));
		there *= step(max(abs(m.x - 0.5), abs(m.y - 0.5)), 0.46) * step(noise(m * 5.0 + id * 3.0 + s), 0.74);
		slats = mix(slats, picture(m, fract(hash(vec2(id.x * 0.0 + s, id.y)) * 3.0)) * 0.9, there);
	}
	// Rust climbs from the pavement, more in some than in others.
	float rust = noise(p * vec2(9.0, 2.0) + s) * 0.55 + noise(p * vec2(31.0, 13.0) + s) * 0.25 + 0.42 * exp(-max(q.y, 0.0) * 3.4);
	rust = smoothstep(0.62, 0.86, rust + 0.16 * (hash(vec2(index, s + 27.0)) - 0.5));
	vec3 closed = mix(slats, vec3(0.105, 0.052, 0.028), 0.45 * rust) * ribs;
	closed = mix(closed, hash(vec2(s, 9.1)) > 0.3 ? vec3(0.012) : vec3(0.30, 0.30, 0.32), 0.9 * tag_ink(vec2(uv.x, uv.y), s, 0.30, dx, dy));
	vec3 metalwork = chain ? letter_tone * 0.4 : (finish < 0.6 ? vec3(0.22, 0.225, 0.23) : vec3(0.03));
	wall = mix(wall, mix(closed, mix(vec3(0.02), metalwork, posts), open), pane);
	made.shine = mix(skin.a, mix(mix(0.52, 0.85, rust), rolled ? 0.7 : 0.08, open), pane);
	made.solid = 1.0 - glass;
	made.lean = slats_lean * (1.0 - open) * pane;
	vec3 glow = inside * view * pane * open * (1.0 - posts) * mix(0.15, night_room ? 1.5 : 1.2, night);

	if (chain) {
		// The whole band is the company's: its advert in the middle, its colours on.
		const float FOOT = 2.80;
		const float TALL = 1.04;
		float wide = min(TALL * 4.0, width - 0.1);
		float up = wide * 0.25;
		float foot = FOOT + (TALL - up) * 0.5;
		float band = box(p, vec2(0.04, FOOT), vec2(width - 0.04, FOOT + TALL), aa);
		vec2 ad = vec2((p.x - (width - wide) * 0.5) / wide, 1.0 - (p.y - foot) / up);
		vec2 per_metre = vec2(1.0 / wide, -1.0 / up);
		vec3 board = brand_ad(cell, clamp(ad, vec2(0.0), vec2(1.0)), dx * per_metre, dy * per_metre);
		wall = mix(wall, board * 0.65, band);
		glow = mix(glow, board * sign_on * mix(0.12, 1.15, night), band);
		// Its symbol again, big, on the glass by the door.
		vec2 stick = vec2((q.x - 0.45) / 0.95, 1.0 - (q.y - 0.85) / 0.95);
		if (min(stick.x, stick.y) > 0.0 && max(stick.x, stick.y) < 1.0 && open > 0.5) {
			vec2 grow = vec2(0.25, -1.0) / 0.95;
			vec3 symbol = brand_ad(cell, vec2(stick.x * 0.25, stick.y), dx * grow, dy * grow);
			wall = mix(wall, symbol * 0.6, pane);
			glow = mix(glow, symbol * mix(0.08, 0.35, night), pane);
		}
		made.solid *= 1.0 - band;
		made.shine = mix(made.shine, 0.6, band);
		made.tone = wall;
		made.glow = glow;
		return made;
	}

	// The sign: a box with light inside, painted sheet under lamps, or letters of
	// their own. Always in the colours of the trade, one in four the other way round.
	float sign_area = box(p, vec2(0.12, 2.92), vec2(width - 0.12, 3.72), aa);
	vec2 ink = sign_ink(p - vec2(0.0, 3.325), width, cell, 6.0, dx, dy);
	float marks = max(ink.r, ink.g * 0.8);
	float swapped = step(0.76, hash(vec2(index, s + 43.0)));
	vec3 board = mix(paint_tone, letter_tone, swapped) * mix(0.8, 1.1, hash(vec2(index, s + 47.0)));
	vec3 letter = mix(letter_tone, paint_tone, swapped);
	float kind_of = hash(vec2(index, s + 41.0));
	if (width > 7.0 && kind_of > 0.35) {
		// Room to spare: the ends of the board in the other colour, cut at a slant.
		float from_end = min(p.x, width - p.x) - 0.12 - (p.y - 2.92) * 0.55;
		board = mix(letter, board, smoothstep(-pixel, pixel, from_end - 0.35));
	}
	if (bar_front) {
		// Neon: tubes for the letters, a halo round them and a line along the
		// opening. One in six has a bad contact.
		vec3 tube = neon_tone(hash(vec2(index, s + 51.0)));
		vec3 second = neon_tone(hash(vec2(index, s + 53.0)));
		float bad = step(hash(vec2(index, s + 57.0)), 0.16);
		float alive = (1.0 - bad * step(0.72, hash(vec2(floor(TIME * 9.0), index))) * 0.85) * max(open, 0.08);
		wall = mix(wall, mix(vec3(0.015), tube * 0.5, marks), sign_area);
		vec2 off = abs(p - vec2(width * 0.5, 3.32)) - vec2(width * 0.5 - 0.22, 0.30);
		float frame = abs(max(off.x, off.y));
		float line = within(frame, 0.018, pixel) + 0.10 * exp(-frame * 9.0);
		float arch = max(abs(p.x - width * 0.5) - width * 0.5 + 0.2, abs(p.y) - tall - 0.06);
		line += (within(abs(arch), 0.02, pixel) + 0.12 * exp(-abs(arch) * 7.0)) * step(p.y, 2.95);
		glow += (mix(tube, vec3(1.0), 0.25) * marks * 2.6 * sign_area + second * line * 1.7) * alive * mix(0.05, 1.0, night);
	} else if (kind_of < 0.5) {
		wall = mix(wall, mix(board, letter, marks) * 0.6, sign_area);
		glow += mix(board * 0.85, letter * 1.05, marks) * sign_on * night * sign_area;
	} else if (kind_of < 0.8) {
		// Sun and rain wear the paint, and three lamps on arms light it from above.
		vec3 sheet = mix(board, letter, marks) * (0.75 + 0.3 * noise(p * vec2(1.3, 4.0) + s));
		wall = mix(wall, sheet * 0.6, sign_area);
		float lamp = abs(fract(p.x / width * 3.0) - 0.5) * width / 3.0;
		float cone = exp(-pow(lamp / (0.35 + (3.75 - p.y) * 0.9), 2.0)) * mix(0.45, 1.0, (p.y - 2.9) / 0.8);
		glow += sheet * vec3(1.0, 0.86, 0.66) * cone * 0.9 * sign_on * night * sign_area;
	} else {
		// Letters that stand on a dark board and shine by themselves.
		vec3 dark = board * 0.07 + 0.012;
		vec3 light = dot(letter, vec3(0.33)) > dot(board, vec3(0.33)) ? letter : board;
		wall = mix(wall, mix(dark, light * 0.6, marks), sign_area);
		glow += mix(light, vec3(1.0), 0.15) * marks * 2.0 * sign_on * night * sign_area;
	}
	made.solid *= 1.0 - sign_area;
	made.shine = mix(made.shine, 0.6, sign_area);
	made.tone = wall;
	made.glow = glow;
	return made;
}

#include "res://world/landmark_looks.gdshaderinc"
#include "res://world/neighbour_looks.gdshaderinc"
#include "res://world/copan_looks.gdshaderinc"
#include "res://world/office_looks.gdshaderinc"

vec3 facade_coats(int i) {
	vec3 found = vec3(0.20, 0.27, 0.34);
	found = i == 1 ? vec3(0.18, 0.255, 0.235) : found;
	found = i == 2 ? vec3(0.27, 0.195, 0.125) : found;
	found = i == 3 ? vec3(0.15, 0.155, 0.165) : found;
	return found;
}

void fragment() {
	int seed = int(data.r * 255.0 + 0.5);
	int code = int(data.g * 255.0 + 0.5);
	// The way it is built, and what it is for.
	int style = code & 15;
	int typology = typology_of(style, seed);
	int variant = variant_of(seed);
	bool typed = typology >= 0;
	int kind = typed ? use_of(typology) : style;
	int family = typed ? -1 : family_of(seed);
	bool front = (code & FACES_STREET) != 0;
	float floors = max(data.b * 255.0, 1.0);
	int look = int(data.b * 255.0 + 0.5);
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

	vec3 wall = wall_tone(style, seed);
	vec3 spray = hash(vec2(s, 9.1)) > 0.3 ? vec3(0.012) : vec3(0.30, 0.30, 0.32);
	float shine = 0.88;
	float metal = 0.0;
	vec3 glow = vec3(0.0);
	vec3 ray = normalize(at - CAMERA_POSITION_WORLD);
	vec3 outside = normalize(out_dir);
	vec3 along = cross(vec3(0.0, 1.0, 0.0), outside);
	Relief relief = Relief(vec2(0.0), 0.0);
	// Glass is flat, whatever the wall round it.
	float solid = 1.0;

	// What the wall is made of, before anything that is on it.
	Coat coat = coat_of(GRAIN_NONE, wall);
	vec2 on_wall = m;
	float shop_width = data.a * 255.0 / 16.0;
	int shop_cell = int(data.b * 255.0 + 0.5);
	bool blind = data.a == 0.0;
	float bare = hash(vec2(s, 61.0));
	float storey = kind == HOUSE ? 2.9 : 3.1;
	float base = kind != HOUSE && floors > 3.5 ? GROUND_FLOOR : 0.0;
	int level = max(int(floor((m.y - base) / storey)), -1);
	// Seen from the street the bays count from right to left.
	int column = int(floor(-UV.x));
	vec2 p = vec2(fract(UV.x) * bay, level < 0 ? m.y : m.y - base - float(level) * storey);
	int last = int(floors) - (base > 0.0 ? 2 : 1);
	Opening o = Opening(vec2(0.0), vec2(0.0), 0.0, 0, 0.0);
	if (shop) {
		coat = shop_coat(UV, code, shop_cell, s, wall);
		on_wall = on_front(UV, shop_width, -floor(UV.x / 200.0));
	} else if (kind == PAINTED) {
		coat = rendered(paint(data.r), false, 0.0);
	} else if (kind == GALLERY) {
		coat = coat_of(GRAIN_BOARDS, vec3(0.30, 0.29, 0.27));
	} else if (kind == LANDMARK) {
		coat = seed >= FIRST_OFFICE && !is_neighbour(seed) ? coat_of(GRAIN_NONE, vec3(0.3)) : seed == WAVE ? copan_coat(look) : (seed >= FIRST_NEIGHBOUR ? neighbour_coat(seed, m, relief) : landmark_coat(seed, m, relief));
	} else if (blind) {
		vec3 cement = vec3(0.225, 0.215, 0.20);
		if (bare < 0.45) {
			coat = bare < 0.15 ? coat_of(GRAIN_BLOCK, cement) : (bare < 0.27 ? coat_of(GRAIN_BRICK, vec3(0.255, 0.112, 0.062)) : rendered(cement, false, 0.0));
			coat.bumps = bare < 0.27 ? 1.0 : 2.0;
			coat.shine = 0.94;
		} else {
			coat = rendered(wall * 0.92, bare > 0.75, 0.02 + 0.22 * hash(vec2(s, 62.0)));
		}
	} else if (typed) {
		o = level < 0 ? opening_at(kind, seed, column, level, bay, storey, front) : typed_opening(typology, variant, column, level, last, bay, storey, front);
		coat = typed_coat(typology, variant, m, p, bay, storey, column, level, o, pixel, relief);
	} else {
		o = opening_at(kind, seed, column, level, bay, storey, front);
		coat = wall_look(kind, seed, m, p, bay, storey, column, level, o, pixel, relief);
	}
	// In a single place, for the sake of who has to build this shader.
	vec4 skin = laid(coat, on_wall, s, dx, dy, relief);

	if (shop) {
		Front seen = shop_front(UV, shop_width, code, shop_cell, s, skin, stain, ray, outside, along, dx, dy, aa, distance_m);
		wall = seen.tone;
		glow = seen.glow;
		shine = seen.shine;
		relief.lean = relief.lean * seen.solid + seen.lean;
	} else if (kind == PAINTED) {
		wall = skin.rgb * (0.58 + 0.45 * stain);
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
		// Glass from the slab to the beam of raw concrete, with the upper floor behind
		// the middle of it. landmarks/museum.rs has the same measures and draws the
		// posts from close by.
		float slab = 0.75 + (tall - 2.70) * 0.52;
		vec2 pane = y < slab ? vec2(0.75, slab - 0.06) : vec2(slab + 0.06, tall - 1.95);
		float glass = smoothstep(pane.x - aa.y, pane.x + aa.y, y) * (1.0 - smoothstep(pane.y - aa.y, pane.y + aa.y, y));
		const float PANE = 1.485;
		float blur = smoothstep(0.25, 0.8, aa.x / PANE * 2.0);
		float post = 1.0 - smoothstep(0.035, 0.05 + aa.x, abs(fract(UV.x / PANE + 0.5) - 0.5) * PANE);
		post = mix(post, 0.06, blur);
		bool frame = y > 0.75 && y < tall - 1.95 && glass < 0.5;
		vec3 concrete = skin.rgb * (0.45 + 0.6 * stain);
		solid = 1.0 - glass;
		vec3 view = vec3(0.24, 0.23, 0.22);
		if (glass > 0.0 && blur < 1.0) {
			vec3 ray = normalize(at - CAMERA_POSITION_WORLD);
			vec3 seen = gallery_light(ray, normalize(out_dir), vec2(UV.x, y - pane.x + 0.1), pane.y - pane.x + 0.2, y < slab ? 9.0 : 24.0);
			view = mix(seen, view, blur);
		}
		concrete = frame ? vec3(0.045) : concrete;
		// By day the glass is dull green and gives the sky back.
		vec4 across = mirrored_city(reflect(ray, outside), m.y);
		float facing = 1.0 - clamp(dot(-ray, outside), 0.0, 1.0);
		vec3 day = (across.rgb * across.a * 0.35 + vec3(0.050, 0.068, 0.070)) * (0.4 + 0.6 * facing) * (1.0 - night);
		wall = mix(concrete, mix(vec3(0.02, 0.024, 0.028) + day, vec3(0.045), post), glass);
		shine = mix(0.85, mix(0.08, 0.5, post), glass);
		glow = vec3(1.0, 0.93, 0.82) * view * glass * (1.0 - post) * mix(0.12, 1.35, night);
		glow += concrete * (1.0 - glass) * night * 0.10;
	} else if (kind == LANDMARK) {
		Wall famous;
		if (seed == WAVE) {
			famous = copan_wall(look, m, bay, pulled, ray, outside, normalize(along), aa, stain, skin.rgb, relief);
		} else if (seed >= FIRST_OFFICE && !is_neighbour(seed)) {
			famous = office_wall(seed, m, ray, outside, aa, stain);
		} else if (seed >= FIRST_NEIGHBOUR) {
			famous = neighbour_wall(seed, m, bay, floors * 0.5, ray, outside, normalize(along), aa, stain, front, skin.rgb, relief);
		} else {
			famous = landmark_wall(seed, m, bay, floors * 0.5, ray, outside, normalize(along), aa, stain, front, skin.rgb, relief);
		}
		wall = famous.tone;
		glow = famous.glow * 1.5;
		shine = famous.shine;
		metal = famous.metal;
	} else if (blind) {
		// A blind wall, against a neighbour that is gone or lower: bare render,
		// patches, the ghosts of the slabs, and whoever came with paint.
		bool tower = floors > 7.5;
		wall = skin.rgb;
		shine = skin.a;
		// Where the render was mended, in a slightly different tone.
		float mend = smoothstep(0.62, 0.65, noise(m * vec2(0.16, 0.22) + s) + 0.10 * noise(m * 2.3));
		wall *= stain * (0.94 + 0.10 * mend);
		relief.height += 0.004 * mend;
		wall *= 1.0 - 0.13 * lines(m.y - GROUND_FLOOR, 3.1, 0.05, pixel);
		if (tower && hash(vec2(s, 63.0)) < 0.16) {
			float frame = smoothstep(6.0, 6.1, m.y) * (1.0 - smoothstep(floors * 3.1 - 2.5, floors * 3.1 - 2.4, m.y));
			wall = mix(wall, mural(m, s) * (0.7 + 0.4 * stain), frame);
		}
		vec3 band = hash(vec2(s, 9.1)) < 0.5 ? vec3(0.42, 0.45, 0.5) : vec3(0.55, 0.36, 0.28);
		wall *= mix(vec3(1.0), band, within(m.y, 1.1, aa.y) * step(0.5, hash(vec2(s, 23.9))));
		wall = mix(wall, spray, 0.85 * tag_ink(m, s, 0.28, dx, dy));
	} else {
		float top_level = floors - (base > 0.0 ? 1.0 : 0.0);
		float usable = step(float(level) + 0.5, top_level) * step(level < 0 ? 0.0 : -0.5, level < 0 ? base - 0.5 : 0.0);
		wall = skin.rgb * stain;
		shine = skin.a;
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
		float window = hole(p, o, 0.0, aa) * usable * step(0.05, size.y);
		solid = 1.0 - window;
		vec3 r = vec3(dot(ray, along), ray.y, max(dot(ray, -outside), 0.08));
		vec2 q = p + r.xy / r.z * o.depth;
		float pane = window * hole(q, o, 0.0, aa);
		// The sides of the hole: dark above, lit by the sky below.
		vec3 cheek = wall * (q.y > o.high.y ? 0.38 : (q.y < o.low.y ? 1.02 : 0.62));
		vec3 color = mix(wall, cheek, window * (1.0 - blur));

		vec2 room = vec2(float(column), float(level));
		float luck = hash(room + s * 1.37);
		float drawn = hash(room + s * 0.7);
		int type = o.type;
		// Aluminium, bronze or white paint, the same in the whole building.
		vec3 frames = pick(seed, 4) == 0 ? vec3(0.028, 0.028, 0.030) : (pick(seed, 4) == 1 ? vec3(0.095, 0.062, 0.035) : (pick(seed, 4) == 2 ? vec3(0.42, 0.42, 0.40) : vec3(0.24, 0.245, 0.25)));
		frames = typed ? typed_frames(typology, variant) : frames;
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
				leaf = skin.rgb * mix(0.10, 1.05, mix(solid, 0.62, smoothstep(0.03, 0.12, pixel)));
			}
			color = mix(color, leaf * (0.85 + 0.2 * stain), pane);
			shine = mix(shine, 0.6, pane);
			cover = 0.0;
			window = 0.0;
			wall = color;
		} else if (type == PORCH || type == PARKED) {
			vec4 seen = parked_floor(q, bay, storey, room, r, pixel);
			vec3 lamp = vec3(0.80, 0.92, 1.0);
			if (type == PORCH) {
				// The wall behind, with the door and the lamp of who is in.
				float door = box(q, vec2(bay * 0.5 - 0.45, 0.0), vec2(bay * 0.5 + 0.45, 2.1), aa) * float(column % 2 == 0);
				float glass = box(q, vec2(bay * 0.5 - 0.6, 1.0), vec2(bay * 0.5 + 0.6, 2.0), aa) * float(column % 2);
				seen.rgb = mix(mix(skin.rgb * 0.30, vec3(0.060, 0.032, 0.018), door), vec3(0.020, 0.022, 0.025), glass);
				seen.a = (0.35 + 1.4 * exp(-length(q - vec2(bay * 0.5 + 0.7, 2.0)) * 2.2) + 0.9 * glass) * step(luck, 0.6);
				lamp = vec3(1.0, 0.72, 0.42);
			}
			wall = mix(color, seen.rgb, pane);
			glow += lamp * mix(seen.rgb + 0.05, vec3(0.4), 0.3) * seen.a * pane * night * 1.3;
			shine = mix(shine, 0.8, pane);
			window = 0.0;
		} else {
			float middle = (o.low.x + o.high.x) * 0.5;
			float frame = pane * (1.0 - hole(q, o, 0.045, aa));
			float bar;
			if (type == CURTAIN_WALL) {
				// A sheet of glass, with an opaque strip in front of every slab.
				bar = within(abs(q.y - 0.75), 0.02, pixel);
			} else if (type == RIBBON) {
				bar = lines(q.x - 0.1, max(bay * 0.5, 0.9), 0.022, pixel);
			} else if (type == SMALL_PANES) {
				bar = max(lines(q.x - o.low.x, typology == T_STEEL ? 0.85 : 0.42, 0.014, pixel), lines(q.y - o.low.y, typology == T_STEEL ? 0.72 : 0.32, 0.014, pixel));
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
				tint = facade_coats(pick(seed, 4));
				coat = family == 0 ? 0.85 : 0.55;
				if (typed) {
					vec4 film = typed_glass(typology, variant);
					tint = film.rgb;
					coat = film.a;
				}
				behind = mix(behind, tint * 0.10, 0.7);
				if (q.y < 0.75 && (family == 0 || typology == T_MIRROR)) {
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
				paint_tone = typed ? typed_shutters(variant) : paint_tone;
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
			wall = mix(framed, mix(skin.rgb * stain, mix(vec3(0.035, 0.040, 0.046), tint * 0.3, coat) + day * 0.8, cover), blur);
			shine = mix(mix(shine, 0.07, glass), mix(shine, 0.22, cover), blur);
			metal = coat * mix(glass, cover, blur) * open_sky;
			wall = mix(wall, tint, metal);
			glow += lamp * mix(glass * lit * strength, vec3(cover * lit_share * 0.3 * night).x, blur * 0.8) * 1.5;
			if (blur < 0.6) {
				NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(along * tilt.x + vec3(0.0, tilt.y, 0.0), 0.0)).xyz * glass);
			}
		}
		if (typed && level >= 0) {
			typed_finish(typology, variant, m, p, r, bay, storey, column, level, last, pixel, front, wall, glow, shine, metal);
		} else if (kind == OFFICE && family == 4 && level >= 0) {
			// Slabs of concrete that keep the sun off the glass.
			float slat = step(0.62, fract((p.y + r.y / r.z * 0.1) / 0.45)) * window;
			wall = mix(wall, wall_tone(kind, seed) * 0.9 * stain, slat * (1.0 - blur));
			glow *= 1.0 - slat * (1.0 - blur);
		}
	}

	NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(leaning(relief, at, m, pixel) * solid, 0.0)).xyz);
	ALBEDO = wall * mix(1.0, 0.8, wetness);
	ROUGHNESS = shine;
	METALLIC = metal;
	EMISSION = glow * window_power;
	if (lamp_power > 0.0) {
		EMISSION += ALBEDO * street_glow(at, out_dir, UV.y, distance_m);
	}
}
