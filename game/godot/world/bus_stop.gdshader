// The bus stops, all in one surface: UV2.x says which part it is and UV goes from 0
// to 1 over it, from its top left. The instance colour r is random, from dc-bridge.
shader_type spatial;

#include "res://world/building_style.gdshaderinc"
#include "res://world/street_glow.gdshaderinc"
#include "res://world/street_paper.gdshaderinc"
#include "res://world/brands.gdshaderinc"

const int FRAME = 0;
const int BENCH = 1;
const int STRIP = 2;
const int BOARD = 3;
const int ADVERT = 4;
const int HEADER = 5;
const int LAMP = 6;

uniform float night = 1.0;
uniform float wetness = 0.0;
uniform float window_power = 1.0;
/// Brands in game/data/shops.toml.
uniform int brands = 20;

varying vec3 at;
varying vec3 out_dir;
varying vec3 local;
varying flat float luck;
varying flat float piece;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = normalize(mat3(MODEL_MATRIX) * NORMAL);
	local = VERTEX;
	luck = COLOR.r;
	piece = UV2.x;
}

float slab(vec2 p, vec2 middle, vec2 half_size, float pixel) {
	vec2 d = abs(p - middle) - half_size;
	return within(max(d.x, d.y), 0.0, pixel);
}

// The front of a bus, `p` from the top left of a square.
float bus_mark(vec2 p, float pixel) {
	float body = slab(p, vec2(0.5, 0.48), vec2(0.27, 0.32), pixel);
	body = max(body, slab(p, vec2(0.5, 0.40), vec2(0.35, 0.09), pixel));
	body = max(body, slab(vec2(abs(p.x - 0.5), p.y), vec2(0.17, 0.83), vec2(0.06, 0.06), pixel));
	body *= 1.0 - slab(p, vec2(0.5, 0.43), vec2(0.21, 0.14), pixel);
	body *= 1.0 - slab(p, vec2(0.5, 0.225), vec2(0.14, 0.025), pixel);
	return body * (1.0 - within(length(vec2(abs(p.x - 0.5) - 0.16, p.y - 0.69)), 0.04, pixel));
}

void fragment() {
	float distance_m = length(VERTEX);
	int part = int(piece + 0.5);
	vec2 q = UV;
	vec2 dx = dFdx(q);
	vec2 dy = dFdy(q);
	float pixel = max(max(abs(dx.x) + abs(dy.x), abs(dx.y) + abs(dy.y)) * 0.7, 0.0005);
	int dice = int(luck * 255.0 + 0.5);
	float stain = grime(at.xz * 0.7 + at.y, luck * 40.0);
	vec3 tone = vec3(0.030, 0.034, 0.038) * (0.8 + 0.3 * stain);
	vec3 glow = vec3(0.0);
	float shine = 0.55;
	float lit = mix(0.10, 1.0, night);

	if (part == BENCH) {
		tone = vec3(0.17, 0.175, 0.18) * (0.75 + 0.3 * stain);
		shine = 0.4;
	} else if (part == STRIP) {
		// Eight to one, as in the sheet: the ends stay plain.
		const float WIDE = 1.32;
		vec2 fit = vec2((q.x - 0.5) * WIDE + 0.5, q.y);
		vec2 sx = vec2(dx.x * WIDE, dx.y);
		vec2 sy = vec2(dy.x * WIDE, dy.y);
		vec4 print = paper_strip(1, fit, sx, sy);
		tone = mix(vec3(0.010, 0.050, 0.190), print.rgb, print.a);
		glow = tone * 1.3 * lit;
	} else if (part == BOARD) {
		vec4 print = paper_board(dice % PAPER_BOARDS, q, dx, dy);
		tone = mix(vec3(0.48, 0.48, 0.45), print.rgb, print.a);
		tone *= 0.85 + 0.15 * stain;
	} else if (part == ADVERT) {
		// The brands are drawn lying down: here the symbol goes over the name.
		int brand = dice / PAPER_BOARDS % max(brands, 1);
		vec2 size = vec2(1.0, 1.75);
		vec2 p = q * size;
		vec2 px = dx * size;
		vec2 py = dy * size;
		// The colour of the board is what the corner of its cell has.
		tone = brand_ad(brand, vec2(0.012, 0.05), vec2(0.0), vec2(0.0));
		const vec2 MARK = vec2(0.8, 0.8);
		const vec2 WORDS = vec2(0.94, 0.313);
		vec2 mark = (p - vec2(0.1, 0.22)) / MARK;
		vec2 words = (p - vec2(0.03, 1.18)) / WORDS;
		if (mark.x > 0.0 && mark.x < 1.0 && mark.y > 0.0 && mark.y < 1.0) {
			vec2 part_of = vec2(0.25, 1.0);
			tone = brand_ad(brand, mark * part_of, px / MARK * part_of, py / MARK * part_of);
		} else if (words.x > 0.0 && words.x < 1.0 && words.y > 0.0 && words.y < 1.0) {
			vec2 part_of = vec2(0.75, 1.0);
			tone = brand_ad(brand, vec2(0.25, 0.0) + words * part_of, px / WORDS * part_of, py / WORDS * part_of);
		}
		float rim = 1.0 - slab(p, size * 0.5, size * 0.5 - 0.035, pixel * 1.75);
		tone = mix(tone + 0.01, vec3(0.03), rim);
		glow = tone * (1.0 - rim) * 1.5 * lit;
		tone *= 0.7;
		shine = 0.15;
	} else if (part == HEADER) {
		// Wider than high: the bus stands in the middle.
		vec2 p = vec2((q.x - 0.5) * 2.25 + 0.5, q.y);
		tone = mix(vec3(0.010, 0.050, 0.190), vec3(0.62), bus_mark(p, pixel * 2.25));
		glow = tone * 0.25 * night;
	} else if (part == LAMP) {
		tone = vec3(0.5);
		glow = vec3(0.86, 0.93, 1.0) * 1.6 * night;
	} else {
		// What the tube and the advert leave on the iron.
		glow = vec3(0.012, 0.013, 0.014) * night * step(local.y, 2.45) * step(1.0, abs(local.x));
	}

	float wet = wetness * smoothstep(-0.4, 0.4, out_dir.y);
	ALBEDO = tone * mix(1.0, 0.7, wet);
	ROUGHNESS = mix(shine, min(shine, 0.35), wet);
	METALLIC = part == BENCH ? 0.4 : 0.0;
	EMISSION = glow * window_power;
	if (lamp_power > 0.0) {
		EMISSION += ALBEDO * street_glow(at, out_dir, max(local.y, 0.0), distance_m);
	}
}
