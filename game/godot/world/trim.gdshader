// What sticks out of the walls: balconies, ledges, canopies, awnings, air
// conditioners, water tanks, yard walls and gates. The data comes from
// tools/osm-import (dressing.rs) in COLOR: r = seed of the building, g = material,
// b = one number of its own, a = kind of building, or the colours of a sign. UV is
// metres along the piece and above its foot; 0 to 1 on signs and clocks.
shader_type spatial;

#include "res://world/building_style.gdshaderinc"
#include "res://world/masonry.gdshaderinc"
#include "res://world/brands.gdshaderinc"
#include "res://world/street_glow.gdshaderinc"
#include "res://world/street_paper.gdshaderinc"
#include "res://world/copan_sizes.gdshaderinc"
#include "res://world/church_looks.gdshaderinc"
#include "res://world/east_looks.gdshaderinc"
#include "res://world/station_looks.gdshaderinc"
#include "res://world/julio_looks.gdshaderinc"
#include "res://world/market_looks.gdshaderinc"
#include "res://world/bento_looks.gdshaderinc"
#include "res://world/arena_looks.gdshaderinc"
#include "res://world/tower_looks.gdshaderinc"
#include "res://world/masonry_looks.gdshaderinc"
#include "res://world/park_looks.gdshaderinc"
#include "res://world/stayed_looks.gdshaderinc"
#include "res://world/rail_looks.gdshaderinc"
#include "res://world/gable_looks.gdshaderinc"
#include "res://world/street_art.gdshaderinc"
#include "res://world/railway_looks.gdshaderinc"
#include "res://world/canal_looks.gdshaderinc"
#include "res://world/forest_looks.gdshaderinc"

const int WALL = 0;
const int MOULDING = 1;
const int CONCRETE = 2;
const int GLASS = 3;
const int CONDITIONER = 4;
const int TANK = 5;
const int AWNING = 6;
const int CANOPY = 7;
const int PLASTER = 8;
const int BLOCKS = 9;
const int BRICK = 10;
const int STONE = 11;
const int SLATS = 12;
const int SHEET = 13;
const int WOOD = 14;
const int METAL = 15;
const int HOARDING = 16;
const int HEDGE = 17;
const int WINDOW = 18;
const int SLATE = 19;
const int COPPER = 20;
const int CLAY = 21;
const int SIGN = 22;
const int CLOCK = 23;
const int LAMP = 24;
const int STAIRS = 25;
const int KIOSK = 26;
const int BARBER_POLE = 33;
const int EMBLEM = 34;
const int ADVERT = 35;
const int MOSAIC = 36;
const int TRACERY = 37;
const int ASHLAR = 38;
const int PAINT = 60;
const int MASONRY = 61;
const int JOINERY = 62;
const int ORNAMENT = 63;
const int PARK = 39;
const int STAYED = 44;
const int RAIL = 45;
const int BOARD = 46;
/// `detail` of an emblem that is the cross of a pharmacy.
const int CROSS = 255;
/// Of ordinary buildings: tools/osm-import/src/typology_dress.rs.
const int HELIPAD = 70;
const int FASCIA = 71;
const int CLADDING = 72;
const int SHEETING = 73;
const int GOODS_OUT = 74;
const int TRACK = 80;
const int STEELWORK = 81;
const int BALLAST = 82;
const int MURAL_WALL = 83;
const int GABLE = 84;
const int LINING = 85;
const int STREET_WALL = 96;
const int FOREST = 120;
const int RACK = 27;
const int FRIDGE = 28;
const int SHUTTER = 29;
const int ROSE = 30;

uniform float night = 1.0;
uniform float wetness = 0.0;
uniform float window_power = 1.0;
/// Hour of the day, for the clock of the avenue and the shutters of the newsstands.
uniform float hour = 21.0;
/// Drawn by shop_signs.gd: r = letters, g = trim.
/// Drawn by road_boards.gd: four words in a row, 48 rows.
uniform sampler2D board_map : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;
uniform sampler2D sign_map : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;

/// DcShops.table(): the colours of every name.
uniform sampler2D shop_table : filter_nearest, repeat_disable, hint_default_black;

varying vec3 at;
varying vec3 out_dir;
varying flat vec4 data;

/// When the newsstands go home and come back, and how long a shutter takes, h.
const vec2 STAND_SHUT = vec2(19.0, 6.0);
const float SHUTTER_H = 0.15;
/// The lamp inside them.
const vec3 STAND_LIGHT = vec3(1.0, 0.86, 0.62);

// 1 when the shutters of a newsstand are down. One in four never sleeps, and
// life.rs leaves someone selling in the same ones.
float shutter_down(int seed) {
	if (seed < 64) {
		return 0.0;
	}
	// Each a little earlier or later than the others.
	float late = float(seed % 16) * 0.03;
	float now = mod(hour, 24.0);
	float down = smoothstep(STAND_SHUT.x + late, STAND_SHUT.x + late + SHUTTER_H, now);
	return max(down, 1.0 - smoothstep(STAND_SHUT.y - late - SHUTTER_H, STAND_SHUT.y - late, now));
}

// Whether a shop has its goods out: from a while after it opens to a while before
// it closes. `cell` is its name in DcShops.table().
bool goods_are_out(int cell) {
	float opens = texelFetch(shop_table, ivec2(cell, 1), 0).a;
	float closes = texelFetch(shop_table, ivec2(cell, 2), 0).r;
	if (closes == opens) {
		return false;
	}
	const float LATE = 0.7;
	return (hour > opens + LATE && hour < closes - LATE) || hour + 24.0 < closes - LATE;
}

void vertex() {
	if (int(COLOR.g * 255.0 + 0.5) == GOODS_OUT && !goods_are_out(int(COLOR.b * 255.0 + 0.5))) {
		VERTEX = vec3(0.0);
	}
	if (int(COLOR.g * 255.0 + 0.5) == SHUTTER) {
		VERTEX.y += UV.y * (1.0 - shutter_down(int(COLOR.r * 255.0 + 0.5)));
	}
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = NORMAL;
	data = COLOR;
}

// 1 within `half_size` of the middle, on both axes.
float box_edge(vec2 p, vec2 half_size, float pixel) {
	return within(abs(p.x), half_size.x, pixel) * within(abs(p.y), half_size.y, pixel);
}

int figure_bars_on(int i) {
	int found = 119;
	found = i == 1 ? 36 : found;
	found = i == 2 ? 93 : found;
	found = i == 3 ? 109 : found;
	found = i == 4 ? 46 : found;
	found = i == 5 ? 107 : found;
	found = i == 6 ? 123 : found;
	found = i == 7 ? 37 : found;
	found = i == 8 ? 127 : found;
	found = i == 9 ? 111 : found;
	return found;
}

vec2 figure_middle(int i) {
	vec2 found = vec2(0.5, 0.94);
	found = i == 1 ? vec2(0.1, 0.72) : found;
	found = i == 2 ? vec2(0.9, 0.72) : found;
	found = i == 3 ? vec2(0.5, 0.5) : found;
	found = i == 4 ? vec2(0.1, 0.28) : found;
	found = i == 5 ? vec2(0.9, 0.28) : found;
	found = i == 6 ? vec2(0.5, 0.06) : found;
	return found;
}

// One figure in seven bars, `p` in 0..1 on both axes.
float figure(vec2 p, int number, vec2 aa) {
	int on = figure_bars_on(clamp(number, 0, 9));
	float lit = 0.0;
	for (int k = 0; k < 7; k++) {
		bool lying = k == 0 || k == 3 || k == 6;
		vec2 half_size = lying ? vec2(0.40, 0.055) : vec2(0.10, 0.20);
		vec2 d = abs(p - figure_middle(k)) - half_size;
		vec2 inside = 1.0 - smoothstep(-aa, aa, d);
		lit = max(lit, inside.x * inside.y * float((on >> k) & 1));
	}
	return lit;
}

vec3 stand_tone_sheets(int i) {
	vec3 found = vec3(0.014, 0.105, 0.042);
	found = i == 1 ? vec3(0.012, 0.076, 0.250) : found;
	found = i == 2 ? vec3(0.262, 0.283, 0.305) : found;
	found = i == 3 ? vec3(0.156, 0.014, 0.023) : found;
	found = i == 4 ? vec3(0.584, 0.310, 0.012) : found;
	return found;
}

vec3 stand_tone(int seed) {
	return stand_tone_sheets(seed % 5);
}

// Stickers here and there on a wall, with how much of it they hide in `a`. `m` in
// metres, y up.
vec4 stuck_paper(vec2 m, vec2 dx, vec2 dy, float s, float share) {
	const vec2 PLACE = vec2(0.27, 0.16);
	const vec2 SIZE = vec2(0.18, 0.09);
	vec2 id = floor(m / PLACE);
	if (hash(id + s) > share) {
		return vec4(0.0);
	}
	vec2 q = m - (id + 0.5) * PLACE;
	q -= (vec2(hash(id + 3.1 + s), hash(id + 7.7 + s)) - 0.5) * vec2(0.06, 0.05);
	float turn = (hash(id + 5.3 + s) - 0.5) * 0.24;
	mat2 way = mat2(vec2(cos(turn), -sin(turn)), vec2(sin(turn), cos(turn)));
	q = way * q / SIZE;
	const vec2 FLIP = vec2(1.0, -1.0);
	int number = int(hash(id + 11.0 + s) * float(PAPER_STICKERS)) % PAPER_STICKERS;
	vec4 print = paper_sticker(number, q * FLIP + 0.5, way * dx / SIZE * FLIP, way * dy / SIZE * FLIP);
	print.rgb = mix(print.rgb, vec3(0.42, 0.40, 0.36), 0.45 * hash(id + 13.0 + s));
	print.a = smoothstep(0.3, 0.7, print.a) * step(max(abs(q.x), abs(q.y)), 0.5);
	return print;
}

// Whether UV.x runs to the right of who looks at the wall, 1 or -1. The two faces of
// a fence share one measure, so letters would come out backwards on one of them.
float reading_way(vec2 dx, vec2 dy) {
	vec3 along = (dFdx(at) * dy.y - dFdy(at) * dx.y) * sign(dx.x * dy.y - dy.x * dx.y);
	return dot(along, vec3(out_dir.z, 0.0, -out_dir.x)) < 0.0 ? -1.0 : 1.0;
}

vec3 part_coat_tesserae(int i) {
	vec3 found = vec3(0.500, 0.485, 0.440);
	found = i == 1 ? vec3(0.255, 0.245, 0.220) : found;
	found = i == 2 ? vec3(0.092, 0.090, 0.086) : found;
	found = i == 3 ? vec3(0.385, 0.362, 0.312) : found;
	return found;
}

// What the parts of masonry are made of.
Coat part_coat(int part, int kind, int seed, int detail) {
	if (part == WALL) {
		return rendered(wall_tone(kind, seed), false, 0.0);
	}
	if (part == MOULDING) {
		return rendered(trim_tone(kind, seed), false, 0.0);
	}
	if (part == CONCRETE || part == STAYED) {
		return coat_of(GRAIN_BOARDS, vec3(0.250, 0.242, 0.226));
	}
	if (part == BLOCKS) {
		return coat_of(GRAIN_BLOCK, vec3(0.235, 0.230, 0.220));
	}
	if (part == BRICK) {
		return coat_of(GRAIN_BRICK, vec3(0.255, 0.115, 0.065));
	}
	if (part == STONE) {
		Coat stone = rendered(vec3(0.19, 0.175, 0.155), false, 0.0);
		stone.bumps = 2.0;
		return stone;
	}
	if (part == PLASTER) {
		return rendered(plaster_tone(detail), seed % 3 == 0, 0.04 + 0.22 * hash(vec2(float(seed), 62.0)));
	}
	if (part == ASHLAR || part == TRACERY || part == PARK) {
		return coat_of(GRAIN_PAINT, vec3(1.0));
	}
	if (part == MASONRY) {
		return masonry_coat(detail);
	}
	if (part == ORNAMENT) {
		return rendered(masonry_tone(carved_stone(seed)), false, 0.0);
	}
	if (part == MOSAIC) {
		return detail == 3 ? rendered(part_coat_tesserae(3), false, 0.0) : tiled(part_coat_tesserae(detail % 4), 0.02);
	}
	return coat_of(GRAIN_NONE, vec3(0.3));
}

#include "res://world/goods_looks.gdshaderinc"

vec3 trim_cloths(int i) {
	vec3 found = vec3(0.22, 0.030, 0.026);
	found = i == 1 ? vec3(0.030, 0.105, 0.060) : found;
	found = i == 2 ? vec3(0.026, 0.060, 0.170) : found;
	found = i == 3 ? vec3(0.340, 0.180, 0.030) : found;
	found = i == 4 ? vec3(0.055, 0.052, 0.050) : found;
	found = i == 5 ? vec3(0.220, 0.150, 0.090) : found;
	return found;
}

vec3 trim_paints(int i) {
	vec3 found = vec3(0.030, 0.030, 0.032);
	found = i == 1 ? vec3(0.34, 0.34, 0.33) : found;
	found = i == 2 ? vec3(0.070, 0.045, 0.030) : found;
	found = i == 3 ? vec3(0.040, 0.085, 0.060) : found;
	return found;
}

vec3 trim_colours(int i) {
	vec3 found = vec3(0.010, 0.014, 0.015);
	found = i == 1 ? vec3(0.075, 0.077, 0.080) : found;
	found = i == 2 ? vec3(0.360, 0.360, 0.350) : found;
	found = i == 3 ? vec3(0.520, 0.525, 0.520) : found;
	found = i == 4 ? vec3(0.008, 0.215, 0.050) : found;
	found = i == 5 ? vec3(0.760, 0.560, 0.012) : found;
	found = i == 6 ? vec3(0.010, 0.022, 0.190) : found;
	found = i == 7 ? vec3(0.620, 0.612, 0.590) : found;
	found = i == 8 ? vec3(0.035, 0.036, 0.038) : found;
	found = i == 9 ? vec3(0.560, 0.125, 0.018) : found;
	found = i == 10 ? vec3(0.560, 0.400, 0.355) : found;
	found = i == 11 ? vec3(0.430, 0.265, 0.125) : found;
	found = i == 12 ? vec3(0.150, 0.155, 0.160) : found;
	return found;
}

vec3 trim_petals(int i) {
	vec3 found = vec3(0.430, 0.012, 0.022);
	found = i == 1 ? vec3(0.560, 0.120, 0.190) : found;
	found = i == 2 ? vec3(0.600, 0.560, 0.470) : found;
	found = i == 3 ? vec3(0.560, 0.300, 0.035) : found;
	return found;
}

float trim_shade(int i) {
	float found = 1.0;
	found = i == 1 ? 0.86 : found;
	found = i == 2 ? 0.66 : found;
	found = i == 3 ? 0.43 : found;
	return found;
}

vec3 trim_boards(int i) {
	vec3 found = vec3(0.050, 0.022, 0.012);
	found = i == 1 ? vec3(0.400, 0.012, 0.010) : found;
	found = i == 2 ? vec3(0.012, 0.030, 0.110) : found;
	found = i == 3 ? vec3(0.010, 0.050, 0.190) : found;
	found = i == 4 ? vec3(0.020, 0.008, 0.016) : found;
	found = i == 5 ? vec3(0.008, 0.014, 0.022) : found;
	found = i == 6 ? vec3(0.022, 0.012, 0.006) : found;
	found = i == 7 ? vec3(0.008, 0.018, 0.010) : found;
	found = i == 8 ? vec3(0.520, 0.125, 0.008) : found;
	return found;
}

vec3 trim_letters(int i) {
	vec3 found = vec3(1.0, 0.62, 0.20);
	found = i == 1 ? vec3(1.0, 0.62, 0.04) : found;
	found = i == 2 ? vec3(0.85, 0.92, 1.0) : found;
	found = i == 3 ? vec3(0.92, 0.95, 1.0) : found;
	found = i == 4 ? vec3(1.0, 0.10, 0.48) : found;
	found = i == 5 ? vec3(0.10, 0.78, 1.0) : found;
	found = i == 6 ? vec3(1.0, 0.45, 0.06) : found;
	found = i == 7 ? vec3(0.15, 1.0, 0.38) : found;
	found = i == 8 ? vec3(1.0, 0.95, 0.86) : found;
	return found;
}

vec3 trim_sheets(int i) {
	vec3 found = vec3(0.360, 0.028, 0.024);
	found = i == 1 ? vec3(0.030, 0.085, 0.260) : found;
	found = i == 2 ? vec3(0.440, 0.290, 0.020) : found;
	found = i == 3 ? vec3(0.420, 0.420, 0.410) : found;
	found = i == 4 ? vec3(0.055, 0.056, 0.060) : found;
	found = i == 5 ? vec3(0.030, 0.170, 0.075) : found;
	found = i == 6 ? vec3(0.440, 0.135, 0.020) : found;
	found = i == 7 ? vec3(0.260, 0.268, 0.275) : found;
	return found;
}

vec3 trim_plastics(int i) {
	vec3 found = vec3(0.115, 0.265, 0.165);
	found = i == 1 ? vec3(0.420, 0.415, 0.390) : found;
	found = i == 2 ? vec3(0.360, 0.220, 0.070) : found;
	found = i == 3 ? vec3(0.130, 0.205, 0.285) : found;
	return found;
}

vec3 trim_lamps(int i) {
	vec3 found = vec3(1.0, 0.03, 0.02);
	found = i == 1 ? vec3(1.0, 0.72, 0.38) : found;
	found = i == 2 ? vec3(0.75, 0.90, 1.0) : found;
	found = i == 3 ? vec3(1.0, 0.20, 0.55) : found;
	return found;
}

vec3 trim_toys(int i) {
	vec3 found = vec3(0.52, 0.030, 0.025);
	found = i == 1 ? vec3(0.020, 0.130, 0.420) : found;
	found = i == 2 ? vec3(0.620, 0.380, 0.020) : found;
	found = i == 3 ? vec3(0.040, 0.300, 0.070) : found;
	found = i == 4 ? vec3(0.520, 0.090, 0.280) : found;
	found = i == 5 ? vec3(0.560, 0.170, 0.020) : found;
	found = i == 6 ? vec3(0.160, 0.060, 0.350) : found;
	found = i == 7 ? vec3(0.420, 0.430, 0.420) : found;
	return found;
}

void fragment() {
	int seed = int(data.r * 255.0 + 0.5);
	int part = int(data.g * 255.0 + 0.5);
	int detail = int(data.b * 255.0 + 0.5);
	int kind = int(data.a * 255.0 + 0.5);
	float s = float(seed);
	float distance_m = length(VERTEX);
	vec2 m = UV;
	vec2 dx = dFdx(m);
	vec2 dy = dFdy(m);
	vec2 aa = fwidth(m) * 0.7 + 0.0005;
	float pixel = max(aa.x, aa.y);
	float up = out_dir.y;
	float stain = grime(m + at.xz * 0.13, s);
	vec3 tone = vec3(0.3);
	vec3 glow = vec3(0.0);
	float shine = 0.88;
	float metal = 0.0;
	Relief relief = Relief(vec2(0.0), 0.0);
	vec4 skin = laid(part_coat(part, kind, seed, detail), m, s, dx, dy, relief);

	if (part == WALL || part == CONCRETE || part == BLOCKS || part == BRICK) {
		tone = skin.rgb * stain;
	} else if (part == MOULDING) {
		tone = skin.rgb * mix(stain, 1.0, 0.3);
	} else if (part == MOSAIC) {
		tone = skin.rgb * mix(stain, 1.0, 0.25);
		// Half a century of rain and exhaust took the shine, and stays underneath.
		shine = mix(skin.a, 0.75, 0.6);
		if (up < -0.5 && detail == 0) {
			tone = mix(tone, vec3(0.480, 0.405, 0.290), 0.50 + 0.35 * noise(m * vec2(0.5, 2.0) + s));
			// Under a sunshade falls the light of the window behind it: UV.y starts
			// again at ten metres for each floor.
			vec2 room = vec2(floor(-m.x / COPAN_BAY), floor(m.y * 0.1) - 1.0);
			float into = mod(m.y, 10.0);
			if (room.y >= 0.0) {
				glow = tone * copan_lamp(room) * copan_home(room, COPAN_FRONT_SHARE) * night * mix(0.75, 0.12, clamp(into / 1.35, 0.0, 1.0));
			}
		}
	} else if (part == GLASS) {
		// Laminated guards, green at the edge, between thin posts.
		float post = max(lines(m.x, 1.3, 0.02, pixel), within(abs(m.y - 1.06), 0.03, pixel));
		tone = mix(vec3(0.075, 0.105, 0.100), vec3(0.24, 0.245, 0.25), post);
		tone = mix(tone, vec3(0.30, 0.29, 0.27), 1.0 - smoothstep(0.0, 0.02, m.y));
		shine = mix(0.07, 0.45, post);
	} else if (part == CONDITIONER) {
		// The grille with the fan behind it.
		vec2 c = m - vec2(detail == 1 ? 1.1 : 0.28, detail == 1 ? 0.75 : 0.27);
		float ring = length(c);
		float size = detail == 1 ? 0.55 : 0.21;
		float seen = 1.0 - smoothstep(0.02, 0.08, pixel);
		tone = vec3(0.40, 0.395, 0.37) * mix(0.75, 1.0, stain);
		float grille = within(ring, size, pixel) * step(abs(up), 0.5);
		tone = mix(tone, vec3(0.05) + 0.10 * lines(ring, 0.03, 0.006, pixel), grille * seen);
		shine = 0.6;
	} else if (part == TANK) {
		// Fibreglass blue, or old asbestos grey.
		vec3 body = pick(seed, 4) == 0 ? vec3(0.23, 0.23, 0.22) : vec3(0.035, 0.115, 0.270);
		tone = body * (0.8 + 0.25 * stain) * (1.0 - 0.25 * lines(m.y, 0.27, 0.02, pixel));
		shine = 0.55;
	} else if (part == AWNING) {
		vec3 cloth = trim_cloths((seed + detail * 7) % 6);
		float stripes = step(0.5, fract(m.x / 0.5)) * step(0.5, hash(vec2(s, float(detail))));
		tone = mix(cloth, vec3(0.42, 0.41, 0.38), stripes) * (0.82 + 0.25 * stain);
		// Cloth lets a little of the shop through at night.
		glow = tone * night * 0.10;
	} else if (part == CANOPY) {
		tone = vec3(0.285, 0.275, 0.255) * stain;
		if (up < -0.5) {
			vec2 lamp = abs(vec2(fract(m.x / 2.4) - 0.5, 0.0)) * 2.4;
			float spot = within(length(vec2(lamp.x, m.y - 0.75)), 0.11, pixel);
			glow = vec3(1.0, 0.90, 0.72) * night * (spot * 2.2 + 0.05);
		}
	} else if (part == STONE) {
		float joint = max(lines(m.x, 0.34, 0.006, pixel), lines(m.y, 0.19, 0.006, pixel));
		tone = skin.rgb * (0.7 + 0.6 * hash(floor(m / vec2(0.34, 0.19)) + s)) * (1.0 - 0.4 * joint) * stain;
		relief.height -= 0.012 * joint;
	} else if (part == PLASTER) {
		tone = skin.rgb * stain;
		shine = skin.a;
		tone *= mix(0.6, 1.0, smoothstep(0.0, 0.5, m.y + 0.2 * noise(m * 3.0)));
	} else if (part == SLATS || part == SHEET) {
		// Sliding gates: vertical bars close together, or folded sheet.
		tone = trim_paints(detail % 4);
		float ribs = part == SLATS ? 0.35 + 0.8 * step(0.4, fract(m.x / 0.1)) : 0.72 + 0.4 * step(0.5, fract(m.x / 0.22));
		tone *= mix(ribs, part == SLATS ? 0.83 : 0.92, smoothstep(0.02, 0.07, pixel));
		tone *= 1.0 - 0.35 * max(within(abs(m.y - 0.12), 0.03, pixel), lines(m.y, 1.1, 0.02, pixel));
		tone *= 0.8 + 0.25 * stain;
		shine = 0.5;
	} else if (part == WOOD) {
		tone = vec3(0.150, 0.080, 0.042) * (0.75 + 0.4 * noise(vec2(m.x * 3.0, m.y * 22.0)));
		tone *= 1.0 - 0.5 * lines(m.y, 0.14, 0.006, pixel);
		shine = 0.6;
	} else if (part == METAL) {
		tone = vec3(0.045, 0.045, 0.048);
		shine = 0.5;
	} else if (part == MASONRY) {
		float joint;
		tone = skin.rgb * masonry_courses(detail, m, stain, pixel, joint);
		relief.height += joint;
		shine = detail == LEAD || detail == GILDED ? 0.42 : (detail == MARBLE ? 0.4 : skin.a);
		if (seed != HOUSE_OF_1905) {
			// Lamps hidden at the foot of the walls.
			glow = tone * vec3(1.0, 0.76, 0.48) * night * 0.55 * exp(-max(m.y - 0.6, 0.0) * 0.20) * step(abs(up), 0.6);
		}
	} else if (part == JOINERY) {
		Joinery leaf = joinery(detail, m, float(kind) / 32.0, seed, pixel);
		tone = leaf.tone * mix(1.0, stain, 0.4);
		glow = leaf.glow * night;
		shine = leaf.shine;
		relief.height += leaf.height;
	} else if (part == ORNAMENT) {
		float gap = carving(detail, m, float(kind) / 32.0);
		bool open = detail == CARVED_RINGS || detail == CARVED_LOZENGE;
		if (open && gap > 0.0 && pixel < 0.12) {
			discard;
		}
		float carved = smoothstep(-pixel, pixel, gap);
		tone = skin.rgb * mix(stain, 1.0, 0.4) * mix(1.0, open ? 0.45 : 0.66, carved);
		relief.height += 0.03 * smoothstep(0.03, -0.03, gap);
		glow = seed == HOUSE_OF_1905 ? vec3(0.0) : tone * vec3(1.0, 0.76, 0.48) * night * 0.12;
	} else if (part == PAINT) {
		// Plain colours of the landmarks, in the order of landmarks/museum.rs.
		tone = trim_colours(clamp(detail, 0, 12)) * (detail == 0 ? 1.0 : 0.8 + 0.25 * stain);
		if (detail == 2) {
			// Red and white against the aeroplanes, as the thin masts in bars.gdshader.
			tone = mix(tone, vec3(0.40, 0.045, 0.025), step(0.5, fract(at.y / 22.0)));
			glow = tone * vec3(0.45, 0.62, 1.0) * night * 0.9;
		}
		// Render and wood are dull; the rest is enamel.
		shine = detail == 0 ? 0.03 : (detail >= 10 ? 0.92 : 0.55);
	} else if (part == HOARDING) {
		// Sheets round an empty lot, white or green, patched and pasted over.
		tone = mix(vec3(0.33, 0.33, 0.31), vec3(0.055, 0.130, 0.085), step(0.5, hash(vec2(s, 4.0))));
		float sheet = floor(m.x / 1.1);
		tone *= (0.8 + 0.25 * hash(vec2(sheet, s))) * (1.0 - 0.4 * lines(m.x, 1.1, 0.012, pixel));
		tone *= mix(0.85 + 0.2 * step(0.5, fract(m.x / 0.18)), 0.95, smoothstep(0.03, 0.1, pixel));
		// Posters come in runs: whoever pastes them has a bucket and a night.
		const vec2 POSTER = vec2(0.66, 1.0);
		const vec2 STEP = vec2(0.68, 1.12);
		vec2 from = m - vec2(0.0, 0.42);
		vec2 id = floor(from / STEP);
		vec2 q = (from - id * STEP) / POSTER;
		float run = floor(id.x / 4.0);
		vec2 bill = vec2(run, id.y) + s;
		float bills = 2.0 + floor(hash(bill + 9.0) * 3.0);
		if (id.y == 0.0 && hash(bill) < 0.62 && id.x - run * 4.0 < bills) {
			int number = int(hash(bill + 17.0) * float(PAPER_POSTERS)) % PAPER_POSTERS;
			vec2 way = vec2(reading_way(dx, dy), -1.0) / POSTER;
			vec4 print = paper_poster(number, vec2(way.x > 0.0 ? q.x : 1.0 - q.x, 1.0 - q.y), dx * way, dy * way);
			vec3 plain = 0.22 + 0.16 * cos(6.283 * (hash(bill + 5.0) + vec3(0.0, 0.33, 0.67)));
			float shown = box_edge(q - 0.5, vec2(0.5), pixel / POSTER.x);
			if (hash(id + s + 3.0) < 0.15) {
				shown *= step(q.x + q.y * 0.7 + 0.5 * noise(q * 7.0 + id), 1.25);
			}
			vec3 paper = mix(plain, print.rgb, print.a);
			paper = mix(paper, vec3(0.40, 0.385, 0.35), 0.10 + 0.30 * hash(id + s + 6.0));
			tone = mix(tone, paper * (0.75 + 0.25 * stain), shown);
		}
	} else if (part == HEDGE) {
		// Clipped leaves: light tips over dark gaps, ragged at the top.
		vec3 q = at * 13.0;
		float leaf = noise(q.xz + q.y * 0.7) * 0.5 + noise(q.xy * 1.9 + q.z * 1.3) * 0.5;
		float near = 1.0 - smoothstep(0.02, 0.12, pixel);
		tone = mix(vec3(0.030, 0.055, 0.018), vec3(0.085, 0.140, 0.040), mix(0.5, smoothstep(0.25, 0.75, leaf), near));
		tone *= mix(0.55, 1.05, smoothstep(0.0, 0.8, m.y)) * (0.8 + 0.4 * noise(at.xz * 0.7));
		if (detail >= 2) {
			// Roses among the leaves, a hand apart, darker in their heart.
			vec2 cell = vec2(m.x, m.y) / vec2(0.115, 0.095);
			vec2 id = floor(cell);
			vec2 c = fract(cell) - 0.5 - 0.35 * (vec2(hash(id + 2.0), hash(id + 7.0)) - 0.5);
			c += 0.10 * (vec2(noise(cell * 5.0), noise(cell * 5.0 + 9.0)) - 0.5);
			float open = step(hash(id + floor(at.xz * 1.1)), 0.34) * smoothstep(0.12, 0.30, m.y);
			float r = length(c);
			vec3 petal = trim_petals((detail - 2) % 4) * (0.45 + 0.7 * smoothstep(0.0, 0.25, r)) * (0.7 + 0.5 * hash(id + 5.0));
			tone = mix(tone, petal, open * mix(0.30, 1.0 - smoothstep(0.24, 0.32, r), near));
		}
		if (up < 0.5 && detail == 0) {
			NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(vec3(leaf - 0.5, noise(q.zy) - 0.3, noise(q.yx) - 0.5) * near, 0.0)).xyz);
		}
	} else if (part == WINDOW) {
		float post = max(lines(m.x, 0.95, 0.025, pixel), within(abs(m.y - 1.08), 0.03, pixel));
		tone = mix(vec3(0.020, 0.024, 0.027), vec3(0.22, 0.225, 0.23), post);
		glow = vec3(1.0, 0.86, 0.62) * night * 0.35 * (1.0 - post);
		if (detail > 0) {
			// A balcony that someone closed with glass: two in five have the lamp on.
			float luck = float(detail) / 255.0;
			vec3 lamp = mix(vec3(1.0, 0.66, 0.36), vec3(1.0, 0.90, 0.74), fract(luck * 13.0));
			glow = lamp * night * (1.0 - post) * (luck < 0.4 ? 0.22 + 0.2 * fract(luck * 29.0) : 0.012);
			tone = mix(tone, vec3(0.12, 0.115, 0.105), step(0.7, fract(luck * 7.0)) * (1.0 - post) * 0.6);
		}
		shine = mix(0.08, 0.5, post);
	} else if (part == SLATE) {
		vec2 q = m / vec2(0.26, 0.19);
		q.x += 0.5 * mod(floor(q.y), 2.0);
		float seen = 1.0 - smoothstep(0.03, 0.12, pixel);
		tone = vec3(0.088, 0.090, 0.096) * (0.78 + 0.44 * mix(0.5, hash(floor(q)), seen)) * (1.0 - 0.45 * seen * within(fract(q.y) * 0.19, 0.012, pixel));
		tone *= 0.8 + 0.3 * stain;
		shine = 0.5;
	} else if (part == CLAY) {
		float seen = 1.0 - smoothstep(0.03, 0.12, pixel);
		float ridge = 0.5 + 0.5 * cos(m.x / 0.21 * 6.283);
		tone = vec3(0.275, 0.120, 0.066) * mix(1.0, 0.55 + 0.65 * ridge, seen) * (0.8 + 0.4 * mix(0.5, hash(floor(m / vec2(0.21, 0.36))), seen));
		tone *= (0.72 + 0.4 * stain) * (1.0 - 0.3 * seen * within(fract(m.y / 0.36) * 0.36, 0.014, pixel));
	} else if (part == PARK) {
		float sunk;
		tone = park_skin(detail, m, at, out_dir, stain, pixel, shine, metal, sunk);
		relief = Relief(vec2(0.0), -sunk);
		glow = detail >= PARK_TUBE_ROAD && detail <= PARK_TUBE_TOP ? tone * tunnel_lamps(detail, m) * mix(1.0, 0.6, night) : tone * park_lamps(seed, detail, m, m.y, up) * night;
	} else if (part == COPPER && seed == CATHEDRAL) {
		tone = church_copper(m, float(kind), stain, pixel);
		shine = 0.62;
	} else if (part == COPPER && detail == 2) {
		// Round scales in rows, green and brown in stripes, as on the house of 1905.
		vec2 q = m / vec2(0.30, 0.22);
		q.x += 0.5 * mod(floor(q.y), 2.0);
		vec2 c = fract(q) - vec2(0.5, 0.75);
		float seen = 1.0 - smoothstep(0.03, 0.14, pixel);
		float rim = smoothstep(0.42, 0.56, length(c * vec2(1.0, 0.8)));
		vec3 skin_tone = mix(vec3(0.080, 0.105, 0.075), vec3(0.125, 0.085, 0.050), step(0.5, fract(floor(q.y) / 4.0)));
		tone = skin_tone * (0.75 + 0.5 * mix(0.5, hash(floor(q)), seen)) * (1.0 - 0.5 * rim * seen) * (0.8 + 0.25 * stain);
		shine = 0.5;
	} else if (part == COPPER) {
		// Green with age, or the pale metal of a modern dome.
		vec3 skin = detail == 0 ? mix(vec3(0.115, 0.215, 0.175), vec3(0.085, 0.080, 0.060), 0.6 * noise(at.xz * 2.0 + m.y)) : vec3(0.330, 0.325, 0.305);
		float seam = lines(m.x, detail == 0 ? 0.5 : 1.4, 0.02, pixel);
		tone = skin * (0.82 + 0.25 * stain) * (1.0 - 0.3 * seam);
		shine = 0.45;
	} else if (part == ASHLAR && (seed == THEATRE || seed == BRICOLA_FOOT || seed >= FIRST_MONUMENT)) {
		float sunk;
		vec3 lit = vec3(0.0);
		if (detail >= FIRST_TOWER) {
			tone = tower_skin(detail, m, stain, pixel, shine, sunk, lit);
		} else {
			tone = theatre_skin(detail, m, at, up, stain, pixel, shine, sunk) * mix(1.0, skin.r, detail == FINISH_BRONZE || detail >= FINISH_CUT ? 0.0 : 0.5);
		}
		tone *= up < -0.5 ? 0.6 : 1.0;
		if (detail == FINISH_FIGURE || detail == FINISH_BRONZE) {
			// Smooth, and with no metres to lay a grain on.
			relief = Relief(vec2(0.0), 0.0);
		}
		relief.height -= sunk;
		glow = tone * (seed == THEATRE ? theatre_lamps(detail, m.y, up) : monument_lamps(detail, up)) * night + lit * night;
	} else if (part == TRACERY && detail >= LACE_SALON) {
		vec4 solid;
		tone = theatre_lace(detail, m, pixel, night, solid, glow);
		glow += tone * solid.a * theatre_lamps(0, 11.0, 0.0) * night;
		shine = mix(0.25, 0.8, solid.a);
	} else if (part == ASHLAR) {
		float joint;
		tone = church_stone(m, m.y, stain, pixel, joint) * mix(1.0, skin.r, 0.6);
		relief.height -= 0.010 * joint;
		tone *= trim_shade(clamp(detail, 0, 3)) * (up < -0.5 ? 0.6 : 1.0);
		if (detail == 1 && up < 0.5) {
			// Seventeen steps up to the doors: each is dark at its foot.
			tone *= mix(0.74, 0.45 + 0.65 * smoothstep(0.0, 0.8, fract(m.y / 0.17647)), 1.0 - smoothstep(0.03, 0.12, pixel));
		}
	} else if (part == TRACERY) {
		float joint;
		// Metres above the pavement, which UV does not tell here.
		vec3 stone = church_stone(vec2(at.x + at.z, at.y), 0.0, stain, pixel, joint);
		if (detail == LACE_PARAPET) {
			vec2 q = vec2((fract(m.x / 0.8) - 0.5) * 0.8, (m.y - 0.5) * 1.2);
			float hole = foils(q, 4.0, 0.15, 0.125);
			if (hole < 0.0 && pixel < 0.35) {
				discard;
			}
			tone = stone * mix(1.0, 0.7, smoothstep(0.1, 0.35, pixel));
			glow = tone * church_lamps(20.0, 0.0) * night;
		} else if (detail == LACE_ARCADE) {
			vec2 q = vec2((fract(m.x / 0.72) - 0.5) * 0.72, m.y - 3.4);
			float hole = smoothstep(pixel, -pixel, pointed(q, 0.25));
			tone = stone * mix(1.0, 0.38 + 0.25 * smoothstep(-0.25, 0.25, q.x), hole);
			glow = tone * church_lamps(CHURCH_LEDGE_M + m.y, 0.0) * night;
		} else if (detail == LACE_DOORS) {
			// Oak in panels, three doors of two leaves.
			vec2 q = vec2(m.x * 2.95, m.y * 5.6);
			vec2 leaf = vec2(mod(q.x + 2.95, 0.98) - 0.49, mod(q.y, 1.12) - 0.56);
			float board = max(abs(leaf.x) - 0.36, abs(leaf.y) - 0.44);
			tone = vec3(0.075, 0.040, 0.021) * (0.75 + 0.5 * noise(vec2(q.x * 14.0, q.y * 1.5)));
			tone *= 1.0 - 0.55 * within(abs(board), 0.025, pixel * 3.0);
			tone *= 1.0 - 0.6 * lines(q.x + 2.95, 0.98, 0.012, pixel * 3.0);
			shine = 0.6;
		} else {
			Lace lace = church_lace(detail, m, pixel);
			tone = mix(lace.glass * lace.shade, stone * 1.02, lace.stone);
			shine = mix(0.22, 0.88, lace.stone);
			glow = stained(m * 7.0, float(detail)) * (1.0 - lace.stone) * night * 0.20;
			glow += tone * lace.stone * vec3(1.0, 0.66, 0.30) * night * 0.35 * clamp(0.85 - up, 0.0, 1.0);
		}
	} else if (part == STAYED) {
		Mast mast = stayed_mast(m, skin.rgb, stain, seed, detail, up, pixel);
		tone = mast.tone;
		glow = mast.glow * night;
		shine = mast.shine;
		metal = mast.metal;
		relief.height -= mast.dent;
	} else if (part == RAIL) {
		Mast rail = rail_look(m, at.xz, detail, up, pixel);
		tone = rail.tone;
		shine = rail.shine;
		metal = rail.metal;
		relief.height -= rail.dent;
	} else if (part == BOARD) {
		// Green, with a white line round it. All the white shines back at the lamps.
		// The boards for who visits the city on foot are brown: tools/osm-import/src/guides.rs.
		bool brown = seed >= 8;
		int turn = seed % 8;
		vec3 sheet = brown ? vec3(0.105, 0.036, 0.014) : vec3(0.006, 0.115, 0.045);
		float ink = 0.0;
		shine = 0.45;
		if (detail == 253) {
			tone = vec3(0.20, 0.21, 0.215) * (0.8 + 0.3 * stain);
			shine = 0.5;
			metal = 0.5;
		} else if (detail == 255) {
			vec2 half_m = vec2(brown ? 0.62 : 2.2, float(kind) / 64.0);
			float bend = brown ? 0.025 : 0.18;
			vec2 q = abs(vec2(m.x, m.y - half_m.y)) - half_m + bend;
			float edge = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - bend;
			ink = brown ? 0.0 : within(abs(edge + 0.075), 0.022, pixel);
			if (edge > 0.0) {
				discard;
			}
		} else if (detail == 254) {
			// Straight on, or leaning to the way out.
			float lean = (turn % 2 == 1 ? 1.0 : -1.0) * (turn == 0 ? 0.0 : (turn < 3 ? 0.78 : 1.5708));
			vec2 q = vec2(m.x * cos(lean) - m.y * sin(lean), m.x * sin(lean) + m.y * cos(lean));
			float shaft = max(abs(q.x) - 0.13, max(-0.78 - q.y, q.y - 0.3));
			float head = max(abs(q.x) * 0.8 + q.y - 0.82, max(0.1 - q.y, 0.42 - abs(q.x) - (0.82 - q.y) * 0.9));
			head = max(abs(q.x) * 0.85 + q.y - 0.80, 0.12 - q.y);
			ink = 1.0 - smoothstep(-pixel, pixel, min(shaft, head));
			if (ink < 0.5) {
				discard;
			}
		} else {
			vec2 cell = (vec2(float(detail % 4), float(detail / 4)) + vec2(m.x, 1.0 - m.y)) / vec2(4.0, 48.0);
			ink = texture(board_map, cell).r;
			if (ink < 0.45) {
				discard;
			}
		}
		if (detail != 253) {
			tone = mix(sheet, vec3(0.62, 0.63, 0.61), ink);
			glow = tone * night * (brown ? mix(0.10, 0.22, ink) : 0.55);
		}
	} else if (part == SIGN) {
		// UV goes from 0 to 1 over a board whose name is in `detail`.
		int colors = kind % 9;
		vec2 ink = texture(sign_map, sign_place(detail, vec2(clamp(m.x, 0.004, 0.996), 1.0 - clamp(m.y, 0.02, 0.98)))).rg;
		float marks = max(ink.r, ink.g * 0.5);
		vec3 board = trim_boards(colors);
		tone = mix(board, trim_letters(colors) * 0.6, marks);
		glow = (board * 0.9 + trim_letters(colors) * marks * (colors > 3 && colors < 8 ? 2.6 : 1.7)) * mix(0.12, 1.0, night);
		shine = 0.4;
	} else if (part == TRACK) {
		tone = track_bed(m, detail, at, pixel);
	} else if (part == BALLAST) {
		tone = track_stones(at.xz, 0.0, pixel);
	} else if (part == STEELWORK && detail == 0) {
		// The wheels polish the top, the rest rusts.
		tone = up > 0.5 ? vec3(0.42, 0.41, 0.40) : vec3(0.095, 0.050, 0.030);
		shine = up > 0.5 ? 0.28 : 0.85;
		metal = up > 0.5 ? 0.85 : 0.1;
	} else if (part == STEELWORK) {
		tone = (detail == 1 ? vec3(0.560, 0.330, 0.020) : vec3(0.215, 0.220, 0.215)) * mix(stain, 1.0, 0.4);
		shine = 0.6;
	} else if (part == MURAL_WALL) {
		tone = track_mural(detail % 8, m, pixel);
		shine = 0.8;
	} else if (part == GABLE) {
		vec2 wall = vec2(float(kind) / 8.0, float(seed) / 4.0);
		tone = gable_mural(detail, m, wall, wall.x + wall.y, pixel) * (0.72 + 0.32 * stain);
		shine = 0.88;
	} else if (part == LINING) {
		tone = canal_bank(m, at, pixel);
		shine = 0.9;
	} else if (part == STREET_WALL) {
		vec2 wall = vec2(float(kind), float(seed)) / 16.0;
		tone = street_art(detail % 16, m, wall, (float(detail / 16) + 0.5) / 16.0, pixel) * (0.84 + 0.18 * stain);
		shine = 0.86;
	} else if (part == HELIPAD) {
		// A ring with a letter in it, lamps along the edge.
		float r = length(m);
		float soft = pixel;
		float ring = within(abs(r - 0.74), 0.045, soft);
		vec2 q = abs(m);
		float letter = max(within(abs(q.x - 0.24), 0.055, soft) * step(q.y, 0.40), within(q.y, 0.05, soft) * step(q.x, 0.24));
		float rim = step(0.93, max(q.x, q.y));
		tone = mix(vec3(0.105, 0.125, 0.115), vec3(0.560, 0.545, 0.500), max(ring, letter)) * stain;
		tone = mix(tone, vec3(0.520, 0.300, 0.020), rim);
		vec2 lamp = abs(fract(m * 2.0) - 0.5);
		glow = vec3(0.15, 1.0, 0.35) * night * rim * step(min(lamp.x, lamp.y), 0.05) * 2.0;
	} else if (part == FASCIA) {
		vec4 one = texelFetch(shop_table, ivec2(detail, 0), 0);
		vec4 two = texelFetch(shop_table, ivec2(detail, 1), 0);
		vec2 ink = texture(sign_map, sign_place(detail, vec2(clamp(m.x, 0.004, 0.996), 1.0 - clamp(m.y, 0.02, 0.98)))).rg;
		vec2 inside = step(vec2(0.0), m) * step(m, vec2(1.0));
		float marks = max(ink.r, ink.g * 0.8) * inside.x * inside.y;
		// Six in ten leave it on for the street until one in the morning.
		float on = night * (hour > 1.0 && hour < 12.0 ? 0.0 : 1.0);
		if (kind == 1) {
			if (marks < 0.35) {
				discard;
			}
			vec3 letter = dot(two.rgb, vec3(1.0)) > dot(one.rgb, vec3(1.0)) ? two.rgb : one.rgb;
			letter = max(letter, vec3(0.45));
			tone = letter * 0.75;
			glow = letter * 1.9 * on;
		} else if (kind == 2) {
			// Tubes bent into letters, with the light they throw on the board.
			vec3 tube = dot(two.rgb, vec3(1.0)) > dot(one.rgb, vec3(1.0)) ? two.rgb : one.rgb;
			tube = max(tube, vec3(0.10));
			tone = mix(vec3(0.014), tube * 0.7, marks);
			glow = (mix(tube, vec3(1.0), 0.25) * marks * 2.2 + tube * 0.05) * on;
		} else {
			vec3 board = one.rgb;
			vec3 letter = two.rgb;
			if (kind == 3) {
				float cut = min(m.x, 1.0 - m.x) + 0.02 - (m.y - 0.5) * 0.06;
				board = mix(letter, board, smoothstep(-0.003, 0.003, cut));
			}
			tone = mix(board, letter, marks) * 0.6;
			glow = mix(board * 0.85, letter * 1.05, marks) * on;
		}
		shine = 0.45;
	} else if (part == CLADDING) {
		// Sheets of metal over an old front: `detail` is a colour and one of four ways.
		vec3 sheet = trim_sheets((detail >> 2) % 8);
		int way = detail % 4;
		float seen = 1.0 - smoothstep(0.02, 0.09, pixel);
		if (way == 0) {
			float rib = fract(m.x / 0.20);
			relief.lean.x = (step(0.5, rib) * step(rib, 0.62) - step(0.88, rib)) * 0.7 * seen;
			tone = sheet * mix(0.92, 0.74 + 0.30 * smoothstep(0.5, 0.62, rib), seen);
		} else if (way == 1) {
			float joint = max(lines(m.x, 1.45, 0.008, pixel), lines(m.y, 1.10, 0.008, pixel));
			relief.height -= 0.012 * joint;
			tone = sheet * (0.94 + 0.12 * hash(floor(m / vec2(1.45, 1.10)) + s)) * (1.0 - 0.6 * joint);
			tone = mix(tone, vec3(0.40), step(m.y, 0.16));
		} else if (way == 2) {
			float slat = fract(m.y / 0.16);
			relief.lean.y = (slat - 0.5) * 0.9 * seen;
			tone = sheet * mix(0.85, 0.55 + 0.55 * slat, seen);
		} else {
			vec2 q = fract(m / 0.10 + vec2(0.5 * mod(floor(m.y / 0.10), 2.0), 0.0)) - 0.5;
			float dot_open = within(length(q) * 0.10, 0.028, pixel);
			tone = sheet * (1.0 - mix(0.20, 0.75 * dot_open, seen)) * (1.0 - 0.4 * lines(m.x, 2.4, 0.012, pixel));
		}
		tone *= 0.72 + 0.32 * stain;
		shine = 0.38;
		glow = tone * night * 0.05;
	} else if (part == SHEETING) {
		// Ribs of plastic, green, white or amber, with leaves and soot on top.
		vec3 plastic = trim_plastics((seed + detail * 5) % 4);
		float seen = 1.0 - smoothstep(0.02, 0.07, pixel);
		float rib = fract(m.x / 0.076) - 0.5;
		relief.lean.x = rib * 1.3 * seen;
		float dirt = smoothstep(0.45, 0.85, noise(m * vec2(2.2, 1.1) + s) * 0.7 + 0.35 * (1.0 - m.y));
		tone = mix(plastic, vec3(0.070, 0.062, 0.050), 0.6 * dirt);
		// By day the sun comes through; by night, what is lit under it.
		glow = plastic * (1.0 - 0.7 * dirt) * mix(0.16, 0.06, night) * (up < 0.0 ? 2.0 : 0.6);
		shine = 0.35;
	} else if (part == GOODS_OUT) {
		tone = goods_look(seed, kind, m, pixel, up, glow, shine) * mix(stain, 1.0, 0.5);
		// The shop lights what is by its door.
		glow += tone * vec3(1.0, 0.88, 0.70) * night * 0.55;
	} else if (part == ROSE) {
		float r = length(m);
		if (detail == 2) {
			// Thirteen stripes, a red corner and a white disc in it.
			vec2 q = vec2(m.x, m.y + 0.10 * sin(m.x * 4.0 - TIME * 3.0) * (m.x + 1.0));
			tone = mix(vec3(0.02), vec3(0.62), step(0.5, fract((1.0 - q.y) * 3.25 + 0.5)));
			vec2 corner = abs(q - vec2(-0.66, 0.54)) - vec2(0.34, 0.46);
			if (max(corner.x, corner.y) < 0.0) {
				tone = mix(vec3(0.42, 0.01, 0.015), vec3(0.62), step(length((q - vec2(-0.66, 0.54)) * vec2(1.5, 1.0)), 0.34));
			}
			tone *= 0.85 + 0.2 * sin(m.x * 4.0 - TIME * 3.0);
			if (abs(q.y) > 1.0) {
				discard;
			}
			glow = tone * night * 0.35;
			shine = 0.9;
		} else {
			vec3 stone = wall_tone(LANDMARK, seed) * (0.8 + 0.25 * stain);
			float soft = max(fwidth(r), 0.004);
			vec2 bit = floor(m * vec2(26.0, 30.0));
			vec3 stained = 0.35 + 0.35 * cos(6.283 * (hash(bit) + vec3(0.0, 0.33, 0.67)));
			float open;
			if (detail == 0) {
				// Twelve petals round a small flower.
				float turn = abs(fract(atan(m.y, m.x) / 6.2832 * 12.0) - 0.5) * r * 0.52;
				float petals = smoothstep(0.022 + soft, 0.022, 0.13 * r - turn + 0.012);
				petals = (1.0 - petals) * step(0.36, r) * step(r, 0.84);
				open = max(petals, (1.0 - smoothstep(0.26, 0.26 + soft, r)) * step(0.03, abs(m.x)) * step(0.03, abs(m.y)));
				if (r > 1.0) {
					discard;
				}
				stone *= 1.0 - 0.45 * smoothstep(0.03 + soft, 0.03, abs(r - 0.93));
				tone = mix(stone, stained * 0.12, open);
				glow = stained * open * night * 1.1;
			} else {
				// Arches one inside the other, and two leaves of dark wood.
				vec2 q = vec2(abs(m.x), m.y);
				float arc = m.y < 0.05 ? q.x : max(q.x, length(vec2(q.x + 1.0, (m.y - 0.05) * 1.82)) - 1.0);
				if (arc > 1.0) {
					discard;
				}
				float ring = fract(arc * 7.0);
				tone = stone * mix(0.45, 1.05, ring) * mix(0.55, 1.0, arc);
				if (arc < 0.52) {
					tone = m.y < 0.08 ? vec3(0.055, 0.032, 0.018) * (0.7 + 0.5 * step(0.08, fract(q.x * 9.0))) : stained * 0.10;
					tone *= 1.0 - 0.7 * smoothstep(0.03, 0.01, q.x);
					glow = m.y < 0.08 ? vec3(0.0) : stained * night * 0.8;
				}
				glow += tone * vec3(1.0, 0.80, 0.52) * night * 0.5;
			}
			shine = 0.85;
		}
	} else if (part == CLOCK && detail == 1) {
		// A white dial with two hands, lit from behind.
		vec2 q = m * 2.0 - 1.0;
		float r = length(q);
		float soft = fwidth(r) + 0.01;
		if (r > 1.0) {
			discard;
		}
		vec2 turn = -6.2832 * vec2(mod(hour, 12.0) / 12.0, fract(hour)) + 1.5708;
		float ink = 0.0;
		for (int k = 0; k < 2; k++) {
			float hand = k == 0 ? turn.x : turn.y;
			vec2 way = vec2(cos(hand), sin(hand));
			float along = dot(q, way);
			float off = abs(dot(q, vec2(-way.y, way.x)));
			ink = max(ink, (1.0 - smoothstep(0.045, 0.045 + soft, off)) * step(-0.12, along) * step(along, k == 0 ? 0.50 : 0.78));
		}
		float mark = abs(fract(atan(q.y, q.x) / 6.2832 * 12.0 + 0.5) - 0.5) * r;
		ink = max(ink, (1.0 - smoothstep(0.05, 0.05 + soft, mark)) * step(0.72, r) * step(r, 0.88));
		ink = max(ink, smoothstep(0.93, 0.93 + soft, r));
		tone = mix(vec3(0.58, 0.56, 0.50), vec3(0.02), ink);
		glow = vec3(1.0, 0.90, 0.66) * (1.0 - ink) * night * 1.3;
		shine = 0.4;
	} else if (part == CLOCK) {
		tone = vec3(0.012, 0.012, 0.014);
		int minutes = int(mod(hour, 24.0) * 60.0 + 0.01);
		int figures[4] = {minutes / 600, minutes / 60 % 10, minutes % 60 / 10, minutes % 10};
		float lit = 0.0;
		vec2 soft = aa + 0.01;
		for (int k = 0; k < 4; k++) {
			vec2 p = (m - vec2(0.08 + 0.2 * float(k) + (k > 1 ? 0.08 : 0.0), 0.14)) / vec2(0.155, 0.72);
			if (p.x > -0.1 && p.x < 1.1) {
				lit = max(lit, figure(p, figures[k], soft / vec2(0.155, 0.72)));
			}
		}
		vec2 colon = abs(vec2(m.x - 0.505, abs(m.y - 0.5) - 0.13));
		lit = max(lit, within(max(colon.x * 2.5, colon.y), 0.035, pixel));
		tone = mix(tone, vec3(0.5, 0.45, 0.35), lit * 0.5);
		glow = vec3(1.0, 0.80, 0.48) * lit * mix(0.9, 2.4, night);
	} else if (part == LAMP) {
		tone = trim_lamps(detail % 4) * 0.4;
		glow = trim_lamps(detail % 4) * (detail == 0 ? 3.0 * night * step(0.35, fract(TIME * 0.4)) : 1.8 * night);
	} else if (part == STAIRS) {
		// A look into a box whose floor goes down half a metre a metre. The two
		// ways of UV on the ground come from how it changes on the screen.
		vec2 du = dFdx(m);
		vec2 dv = dFdy(m);
		vec3 px = dFdx(at);
		vec3 py = dFdy(at);
		float turn = du.x * dv.y - dv.x * du.y;
		turn = abs(turn) < 1e-9 ? 1e-9 : turn;
		vec3 across = (px * dv.y - py * du.y) / turn;
		vec3 inward = (py * du.x - px * dv.x) / turn;
		vec3 ray = normalize(at - CAMERA_POSITION_WORLD);
		vec3 r = vec3(dot(ray, normalize(across)), dot(ray, normalize(inward)), max(-ray.y, 0.02));
		const vec2 HOLE = vec2(2.56, 8.0);
		float stairs = 0.5 * m.y / max(r.z - 0.5 * r.y, 0.001);
		float side = (r.x > 0.0 ? HOLE.x - m.x : m.x) / max(abs(r.x), 0.001);
		float back = (HOLE.y - m.y) / max(r.y, 0.001);
		float reach = min(min(stairs, side), back);
		vec3 hit = vec3(m + r.xy * reach, r.z * reach);
		float light = mix(0.75 * exp(-hit.z * 0.55), 0.10, night);
		if (reach == stairs) {
			float step_at = fract(hit.y / 0.32);
			tone = vec3(0.21, 0.205, 0.195) * (0.62 + 0.55 * step(0.3, step_at));
			tone = mix(tone, vec3(0.42, 0.30, 0.03), within(abs(step_at - 0.36) * 0.32, 0.022, pixel * 1.5));
			// Handrail shadows down the middle.
			tone *= 1.0 - 0.5 * within(abs(hit.x - HOLE.x * 0.5), 0.05, pixel);
		} else if (reach == back) {
			tone = hit.z < 1.2 ? vec3(0.02, 0.06, 0.20) : vec3(0.32);
			light *= 0.8;
		} else {
			tone = vec3(0.36, 0.37, 0.36) * (1.0 - 0.25 * max(lines(hit.y, 0.2, 0.008, pixel * 1.5), lines(hit.z, 0.2, 0.008, pixel * 1.5)));
		}
		glow = tone * vec3(0.92, 0.97, 1.0) * (0.10 + 0.42 * smoothstep(0.2, 3.2, hit.z)) * mix(0.45, 1.0, night);
		tone *= light;
		shine = 0.9;
	} else if (part == KIOSK) {
		// Painted sheet, with what the years pasted on it. Lit from inside.
		vec3 skin = stand_tone(seed);
		float open = 1.0 - shutter_down(seed);
		if (detail == 2) {
			vec2 q = vec2(m.x, 1.0 - m.y);
			vec4 print = paper_strip(0, q, vec2(dx.x, -dx.y), vec2(dy.x, -dy.y));
			tone = mix(skin * 0.7, print.rgb, print.a);
			glow = tone * night * open * 0.45;
		} else if (detail >= 3) {
			tone = vec3(0.42, 0.40, 0.35) * (0.85 + 0.2 * stain);
			glow = tone * STAND_LIGHT * night * open * (detail == 4 ? 0.9 : 0.55);
			if (detail == 4) {
				// One tube along the ceiling.
				glow += vec3(1.0, 0.95, 0.85) * lines(m.y - 0.55, 40.0, 0.04, pixel) * night * open * 2.0;
			}
		} else {
			float fold = lines(m.x, 0.9, 0.010, pixel);
			tone = skin * (0.72 + 0.34 * stain) * (1.0 - 0.35 * fold);
			tone = mix(tone, vec3(0.12, 0.075, 0.05), 0.4 * (1.0 - smoothstep(0.0, 0.35, m.y)) * noise(m * 9.0 + s));
			if (detail == 1 && m.y < 2.0) {
				vec4 print = stuck_paper(m, dx, dy, s, 0.42);
				tone = mix(tone, print.rgb * (0.7 + 0.3 * stain), print.a);
			}
			shine = 0.6;
		}
	} else if (part == BARBER_POLE) {
		// Red, white and blue that climb for ever while the shop is open.
		float busy = step(9.0, hour) * step(hour, 20.5);
		float turn = fract(m.y / 0.36 + m.x / 0.40 - TIME * 0.35 * busy);
		vec3 stripe = turn < 0.25 ? vec3(0.62, 0.02, 0.02) : (turn > 0.5 && turn < 0.75 ? vec3(0.02, 0.06, 0.42) : vec3(0.82));
		tone = stripe * 0.8;
		glow = stripe * mix(0.05, 1.1, night) * mix(0.25, 1.0, busy);
		shine = 0.2;
	} else if (part == EMBLEM) {
		// A square sign that stands out from the wall, UV from 0 to 1.
		vec2 q = vec2(m.x, 1.0 - m.y);
		if (detail == CROSS) {
			vec2 c = abs(m - 0.5);
			float cross_in = min(max(c.x - 0.15, c.y - 0.42), max(c.x - 0.42, c.y - 0.15));
			float lit = 1.0 - smoothstep(-aa.x, aa.x, cross_in);
			// Rings of green tubes light up from the middle out.
			float beat = 0.55 + 0.45 * step(fract(TIME * 0.5) * 0.6, max(c.x, c.y) + 0.12);
			float tubes = 0.55 + 0.45 * step(0.5, fract(-cross_in / 0.07));
			tone = mix(vec3(0.02, 0.03, 0.025), vec3(0.05, 0.45, 0.16), lit);
			glow = vec3(0.06, 1.0, 0.30) * lit * tubes * beat * mix(0.35, 2.2, night);
		} else {
			tone = brand_ad(detail, vec2(q.x * 0.25, q.y), dFdx(q) * vec2(0.25, 1.0), dFdy(q) * vec2(0.25, 1.0));
			glow = tone * mix(0.10, 1.1, night);
			tone *= 0.65;
		}
		shine = 0.35;
	} else if (part == ADVERT) {
		// An outdoor of 4:1, UV in metres from its lower left corner and its width in
		// a. Paper in strips, with lamps on arms along the foot.
		float wide = data.a * 255.0 / 16.0;
		vec2 q = vec2(m.x / wide, 1.0 - m.y * 4.0 / wide);
		tone = brand_ad(detail, clamp(q, vec2(0.0), vec2(1.0)), dFdx(q), dFdy(q));
		tone *= (0.90 + 0.12 * noise(m * vec2(0.7, 0.4) + s)) * (1.0 - 0.10 * lines(m.x, wide / 8.0, 0.012, pixel));
		float lamp = abs(fract(m.x / wide * 4.0) - 0.5) * wide / 4.0;
		float cone = exp(-pow(lamp / (0.9 + m.y * 0.55), 2.0)) * mix(1.0, 0.55, clamp(m.y / (wide * 0.25), 0.0, 1.0));
		glow = tone * vec3(1.0, 0.92, 0.80) * night * (0.25 + 0.85 * cone);
		tone *= 0.65;
		shine = 0.7;
	} else if (part == RACK) {
		float open = 1.0 - shutter_down(seed);
		vec3 lamp = STAND_LIGHT * night * open;
		int what = detail & 7;
		if (what == 0) {
			// Covers side by side, their feet on planks a third of a metre apart.
			const vec2 COVER = vec2(0.21, 0.30);
			const vec2 STEP = vec2(0.235, 0.34);
			vec2 from = m - vec2(0.0, 0.35);
			vec2 id = floor(from / STEP);
			vec2 q = (from - id * STEP) / COVER;
			tone = vec3(0.10, 0.085, 0.07);
			if (from.y > 0.0 && id.y < 5.0) {
				float dice = hash(id * vec2(1.0, 3.7) + s);
				int number = int(dice * float(PAPER_COVERS)) % PAPER_COVERS;
				vec4 print = paper_cover(number, vec2(q.x, 1.0 - q.y), vec2(dx.x, -dx.y) / COVER, vec2(dy.x, -dy.y) / COVER);
				vec3 plain = 0.26 + 0.24 * cos(6.283 * (dice * 7.0 + vec3(0.0, 0.33, 0.67)));
				vec2 rim = abs(q - 0.5) - 0.5;
				vec2 soft = aa / COVER;
				float shown = (1.0 - smoothstep(-soft.x, soft.x, rim.x)) * (1.0 - smoothstep(-soft.y, soft.y, rim.y));
				// One in ten was sold.
				shown *= step(hash(id + s + 40.0), 0.9);
				tone = mix(tone, mix(plain, print.rgb, print.a), shown);
			}
			glow = tone * lamp * 1.25;
			shine = 0.45;
		} else if (what == 1) {
			// Sheets over sheets, tied with string.
			tone = vec3(0.40, 0.385, 0.34) * (0.78 + 0.3 * step(0.5, fract(m.y / 0.022)) * (1.0 - smoothstep(0.008, 0.03, pixel)));
			tone *= 1.0 - 0.5 * lines(m.x, 0.17, 0.006, pixel);
			glow = tone * lamp * 0.8;
		} else if (what == 2) {
			// Balls, bags of sweets and plastic dinosaurs, in their net.
			tone = trim_toys((detail >> 3) % 8);
			float net = max(lines(m.x + m.y, 0.05, 0.004, pixel), lines(m.x - m.y, 0.05, 0.004, pixel));
			tone = mix(tone, vec3(0.55), net * 0.6) * (0.75 + 0.5 * noise(m * 16.0));
			glow = tone * lamp;
			shine = 0.3;
		} else if (what == 3) {
			tone = mix(stand_tone(seed), vec3(0.36, 0.35, 0.32), 0.55) * (0.8 + 0.25 * stain);
			if (up < 0.5) {
				vec4 print = stuck_paper(m, dx, dy, s + 60.0, 0.75);
				tone = mix(tone, print.rgb, print.a);
			}
			glow = tone * lamp * 0.8;
		} else {
			int page = PAPER_COVERS + int(hash(floor(at.xz * 3.0) + s) * float(PAPER_PAGES)) % PAPER_PAGES;
			vec4 print = paper_cover(page, vec2(m.x, 1.0 - m.y), vec2(dx.x, -dx.y), vec2(dy.x, -dy.y));
			tone = mix(vec3(0.40, 0.385, 0.34), print.rgb, print.a);
			glow = tone * lamp;
		}
	} else if (part == FRIDGE) {
		if (detail == 1) {
			tone = vec3(0.36, 0.37, 0.38) * (0.85 + 0.2 * stain);
			glow = tone * STAND_LIGHT * night * (1.0 - shutter_down(seed)) * 0.4;
			shine = 0.35;
		} else {
			// Cans and bottles on five shelves, behind glass.
			vec2 can = vec2(m.x / 0.07, (m.y - 0.10) / 0.30);
			vec2 id = floor(can);
			vec2 q = fract(can);
			float tall = hash(vec2(floor(id.x / 3.0), id.y) + s) < 0.4 ? 0.82 : 0.5;
			float row = floor(id.x / 3.0) + id.y * 5.0 + s;
			vec3 label = 0.28 + 0.26 * cos(6.283 * (hash(vec2(row, 2.0)) + vec3(0.0, 0.33, 0.67)));
			float full = step(q.y, tall) * step(abs(q.x - 0.5), 0.42) * step(0.0, can.y);
			label *= 0.65 + 0.5 * (1.0 - abs(q.x - 0.4) * 2.0);
			tone = mix(vec3(0.30, 0.34, 0.36), label, mix(full, 0.45, smoothstep(0.03, 0.10, pixel)));
			tone *= 1.0 - 0.5 * lines(m.y - 0.10, 0.30, 0.008, pixel);
			float rim = max(step(m.x, 0.035), max(step(0.585, m.x), max(step(m.y, 0.08), step(1.80, m.y))));
			tone = mix(tone, vec3(0.05, 0.10, 0.28), rim);
			glow = tone * vec3(0.85, 0.95, 1.0) * mix(0.35, 1.5, night) * mix(1.0, 0.4, rim);
			shine = 0.12;
		}
	} else if (part == SHUTTER) {
		// Ribs that catch the light on their upper half. UV counts down from the roll.
		float rib = fract(m.y / 0.09);
		float seen = 1.0 - smoothstep(0.02, 0.07, pixel);
		tone = vec3(0.145, 0.148, 0.150) * (0.72 + 0.35 * stain) * mix(1.0, 0.80 + 0.3 * rib, seen);
		relief.lean.y = (rib - 0.5) * 0.85 * seen;
		// Written over, on two in three.
		vec2 ink_at = vec2(m.x, 2.15 - m.y);
		float ink = step(noise(ink_at * vec2(3.0, 5.0) + s), 0.30) * step(0.3, ink_at.y) * step(ink_at.y, 1.7) * step(hash(vec2(s, 71.0)), 0.66);
		tone = mix(tone, vec3(0.020, 0.020, 0.026), ink * 0.8 * seen);
		shine = 0.45;
		metal = 0.4;
	}
	if (seed == CATHEDRAL && kind == LANDMARK && (part == ASHLAR || part == COPPER)) {
		glow = tone * church_lamps(m.y, up) * night;
	}
	if (part == FOREST) {
		vec3 lean;
		tone = forest_skin(at, m, detail == 1, max(max(fwidth(at.x), fwidth(at.z)), fwidth(at.y)), lean);
		NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(lean, 0.0)).xyz);
		shine = 1.0;
		SPECULAR = 0.08;
	}
	if (up > 0.5 && part != HEDGE && part != FOREST && (part < TRACK || part > BALLAST) && part != LINING) {
		// Whatever lies flat collects dust and moss.
		tone *= 0.82;
	}

	if (relief.height != 0.0 || relief.lean != vec2(0.0)) {
		NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(leaning(relief, at, m, pixel), 0.0)).xyz);
	}
	float wet = wetness * smoothstep(-0.4, 0.4, up);
	ALBEDO = tone * mix(1.0, mix(0.82, 0.62, step(0.5, up)), wet);
	ROUGHNESS = mix(shine, min(shine, 0.4), wet);
	METALLIC = metal;
	EMISSION = glow * window_power;
	if (lamp_power > 0.0) {
		float above = part == CANOPY || part == AWNING ? 3.5 : (part == SIGN || part == CLOCK || part == LAMP || part >= BARBER_POLE && part < TRACK ? 12.0 : max(m.y, 0.0));
		EMISSION += ALBEDO * street_glow(at, out_dir, above, distance_m);
	}
}
