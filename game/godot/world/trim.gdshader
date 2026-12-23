// What sticks out of the walls: balconies, ledges, canopies, awnings, air
// conditioners, water tanks, yard walls and gates. The data comes from
// tools/osm-import (dressing.rs) in COLOR: r = seed of the building, g = material,
// b = one number of its own, a = kind of building, or the colours of a sign. UV is
// metres along the piece and above its foot; 0 to 1 on signs and clocks.
shader_type spatial;

#include "res://world/building_style.gdshaderinc"
#include "res://world/brands.gdshaderinc"
#include "res://world/street_glow.gdshaderinc"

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
/// `detail` of an emblem that is the cross of a pharmacy.
const int CROSS = 255;

uniform float night = 1.0;
uniform float wetness = 0.0;
uniform float window_power = 1.0;
/// Hour of the day, for the clock of the avenue.
uniform float hour = 21.0;
/// Drawn by shop_signs.gd: r = letters, g = trim.
uniform sampler2D sign_map : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;

varying vec3 at;
varying vec3 out_dir;
varying flat vec4 data;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = NORMAL;
	data = COLOR;
}

// 1 within `half_size` of the middle, on both axes.
float box_edge(vec2 p, vec2 half_size, float pixel) {
	return within(abs(p.x), half_size.x, pixel) * within(abs(p.y), half_size.y, pixel);
}

// One figure in seven bars, `p` in 0..1 on both axes.
float figure(vec2 p, int number, vec2 aa) {
	const int BARS_ON[10] = {119, 36, 93, 109, 46, 107, 123, 37, 127, 111};
	int on = BARS_ON[clamp(number, 0, 9)];
	const vec2 MIDDLE[7] = {vec2(0.5, 0.94), vec2(0.1, 0.72), vec2(0.9, 0.72), vec2(0.5, 0.5), vec2(0.1, 0.28), vec2(0.9, 0.28), vec2(0.5, 0.06)};
	float lit = 0.0;
	for (int k = 0; k < 7; k++) {
		bool lying = k == 0 || k == 3 || k == 6;
		vec2 half_size = lying ? vec2(0.40, 0.055) : vec2(0.10, 0.20);
		vec2 d = abs(p - MIDDLE[k]) - half_size;
		vec2 inside = 1.0 - smoothstep(-aa, aa, d);
		lit = max(lit, inside.x * inside.y * float((on >> k) & 1));
	}
	return lit;
}

void fragment() {
	int seed = int(data.r * 255.0 + 0.5);
	int part = int(data.g * 255.0 + 0.5);
	int detail = int(data.b * 255.0 + 0.5);
	int kind = int(data.a * 255.0 + 0.5);
	float s = float(seed);
	float distance_m = length(VERTEX);
	vec2 m = UV;
	vec2 aa = fwidth(m) * 0.7 + 0.0005;
	float pixel = max(aa.x, aa.y);
	float up = out_dir.y;
	float stain = grime(m + at.xz * 0.13, s);
	vec3 tone = vec3(0.3);
	vec3 glow = vec3(0.0);
	float shine = 0.88;
	float metal = 0.0;

	if (part == WALL) {
		tone = wall_tone(kind, seed) * stain;
	} else if (part == MOULDING) {
		tone = trim_tone(kind, seed) * mix(stain, 1.0, 0.3);
	} else if (part == CONCRETE) {
		tone = vec3(0.250, 0.242, 0.226) * stain * cast_concrete(m, pixel);
	} else if (part == GLASS) {
		// Laminated guards, green at the edge, between thin posts.
		float post = max(lines(m.x, 1.3, 0.02, pixel), within(abs(m.y - 1.06), 0.03, pixel));
		tone = mix(vec3(0.075, 0.105, 0.100), vec3(0.24, 0.245, 0.25), post);
		tone = mix(tone, vec3(0.30, 0.29, 0.27), 1.0 - smoothstep(0.0, 0.02, m.y));
		shine = mix(0.12, 0.45, post);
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
		const vec3 CLOTHS[6] = {vec3(0.22, 0.030, 0.026), vec3(0.030, 0.105, 0.060), vec3(0.026, 0.060, 0.170), vec3(0.340, 0.180, 0.030), vec3(0.055, 0.052, 0.050), vec3(0.220, 0.150, 0.090)};
		vec3 cloth = CLOTHS[(seed + detail * 7) % 6];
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
	} else if (part == BLOCKS) {
		tone = vec3(0.235, 0.230, 0.220) * block_work(m, pixel) * stain;
	} else if (part == BRICK) {
		tone = vec3(0.255, 0.115, 0.065) * brick_work(m, pixel) * stain;
	} else if (part == STONE) {
		tone = vec3(0.19, 0.175, 0.155) * (0.7 + 0.6 * hash(floor(m / vec2(0.34, 0.19)) + s)) * stain;
	} else if (part == PLASTER) {
		tone = plaster_tone(detail) * stain;
		tone *= mix(0.6, 1.0, smoothstep(0.0, 0.5, m.y + 0.2 * noise(m * 3.0)));
	} else if (part == SLATS || part == SHEET) {
		// Sliding gates: vertical bars close together, or folded sheet.
		const vec3 PAINTS[4] = {vec3(0.030, 0.030, 0.032), vec3(0.34, 0.34, 0.33), vec3(0.070, 0.045, 0.030), vec3(0.040, 0.085, 0.060)};
		tone = PAINTS[detail % 4];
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
	} else if (part == HOARDING) {
		// Sheets round an empty lot, white or green, patched and pasted over.
		tone = mix(vec3(0.33, 0.33, 0.31), vec3(0.055, 0.130, 0.085), step(0.5, hash(vec2(s, 4.0))));
		float sheet = floor(m.x / 1.1);
		tone *= (0.8 + 0.25 * hash(vec2(sheet, s))) * (1.0 - 0.4 * lines(m.x, 1.1, 0.012, pixel));
		tone *= mix(0.85 + 0.2 * step(0.5, fract(m.x / 0.18)), 0.95, smoothstep(0.03, 0.1, pixel));
		vec2 poster = (fract(m / vec2(0.72, 1.1)) - 0.5) * vec2(0.72, 1.1);
		float pasted = step(0.66, hash(floor(m / vec2(0.72, 1.1)) + s)) * step(0.35, m.y) * step(m.y, 1.9);
		vec3 paper = 0.22 + 0.16 * cos(6.283 * (hash(floor(m / vec2(2.16, 1.1)) + s) + vec3(0.0, 0.33, 0.67)));
		tone = mix(tone, paper, pasted * box_edge(poster, vec2(0.33, 0.5), pixel));
	} else if (part == HEDGE) {
		// Clipped leaves: light tips over dark gaps, ragged at the top.
		vec3 q = at * 13.0;
		float leaf = noise(q.xz + q.y * 0.7) * 0.5 + noise(q.xy * 1.9 + q.z * 1.3) * 0.5;
		float near = 1.0 - smoothstep(0.02, 0.12, pixel);
		tone = mix(vec3(0.030, 0.055, 0.018), vec3(0.085, 0.140, 0.040), mix(0.5, smoothstep(0.25, 0.75, leaf), near));
		tone *= mix(0.55, 1.05, smoothstep(0.0, 0.8, m.y)) * (0.8 + 0.4 * noise(at.xz * 0.7));
		if (up < 0.5 && detail == 0) {
			NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(vec3(leaf - 0.5, noise(q.zy) - 0.3, noise(q.yx) - 0.5) * near, 0.0)).xyz);
		}
	} else if (part == WINDOW) {
		float post = max(lines(m.x, 0.95, 0.025, pixel), within(abs(m.y - 1.08), 0.03, pixel));
		tone = mix(vec3(0.020, 0.024, 0.027), vec3(0.22, 0.225, 0.23), post);
		glow = vec3(1.0, 0.86, 0.62) * night * 0.35 * (1.0 - post);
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
	} else if (part == COPPER) {
		// Green with age, or the pale metal of a modern dome.
		vec3 skin = detail == 0 ? mix(vec3(0.115, 0.215, 0.175), vec3(0.085, 0.080, 0.060), 0.6 * noise(at.xz * 2.0 + m.y)) : vec3(0.330, 0.325, 0.305);
		float seam = lines(m.x, detail == 0 ? 0.5 : 1.4, 0.02, pixel);
		tone = skin * (0.82 + 0.25 * stain) * (1.0 - 0.3 * seam);
		shine = 0.45;
	} else if (part == SIGN) {
		// UV goes from 0 to 1 over a board whose name is in `detail`.
		const vec3 BOARDS[9] = {vec3(0.050, 0.022, 0.012), vec3(0.400, 0.012, 0.010), vec3(0.012, 0.030, 0.110), vec3(0.010, 0.050, 0.190), vec3(0.020, 0.008, 0.016), vec3(0.008, 0.014, 0.022), vec3(0.022, 0.012, 0.006), vec3(0.008, 0.018, 0.010), vec3(0.520, 0.125, 0.008)};
		const vec3 LETTERS[9] = {vec3(1.0, 0.62, 0.20), vec3(1.0, 0.62, 0.04), vec3(0.85, 0.92, 1.0), vec3(0.92, 0.95, 1.0), vec3(1.0, 0.10, 0.48), vec3(0.10, 0.78, 1.0), vec3(1.0, 0.45, 0.06), vec3(0.15, 1.0, 0.38), vec3(1.0, 0.95, 0.86)};
		int colors = kind % 9;
		vec2 ink = texture(sign_map, sign_place(detail, vec2(clamp(m.x, 0.004, 0.996), 1.0 - clamp(m.y, 0.02, 0.98)))).rg;
		float marks = max(ink.r, ink.g * 0.5);
		vec3 board = BOARDS[colors];
		tone = mix(board, LETTERS[colors] * 0.6, marks);
		glow = (board * 0.9 + LETTERS[colors] * marks * (colors > 3 && colors < 8 ? 2.6 : 1.7)) * mix(0.12, 1.0, night);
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
		const vec3 LAMPS[4] = {vec3(1.0, 0.03, 0.02), vec3(1.0, 0.72, 0.38), vec3(0.75, 0.90, 1.0), vec3(1.0, 0.20, 0.55)};
		tone = LAMPS[detail % 4] * 0.4;
		glow = LAMPS[detail % 4] * (detail == 0 ? 3.0 * night * step(0.35, fract(TIME * 0.4)) : 1.8 * night);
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
			tone = vec3(0.36, 0.37, 0.36) * small_tile(hit.yz, 0.2, pixel * 1.5);
		}
		glow = tone * vec3(0.92, 0.97, 1.0) * (0.10 + 0.42 * smoothstep(0.2, 3.2, hit.z)) * mix(0.45, 1.0, night);
		tone *= light;
		shine = 0.9;
	} else if (part == KIOSK) {
		// Magazines from side to side under a lamp, or posters on grey sheet.
		if (detail == 0) {
			vec2 item = vec2(m.x / 0.24, (m.y - 0.35) / 0.34);
			vec2 id = floor(item);
			vec2 q = abs(fract(item) - 0.5);
			float shown = step(0.0, item.y) * step(m.y, 2.05) * step(q.x, 0.45) * step(q.y, 0.45);
			vec3 cover = 0.26 + 0.24 * cos(6.283 * (hash(id + s) + vec3(0.0, 0.33, 0.67)));
			cover = mix(cover, vec3(0.5, 0.48, 0.42), step(0.72, hash(id + 7.0)));
			cover *= 1.0 - 0.6 * step(0.24, fract(item.y)) * step(fract(item.y), 0.55) * step(q.x, 0.25);
			tone = mix(vec3(0.035), mix(vec3(0.25, 0.23, 0.2), cover, 1.0 - smoothstep(0.05, 0.2, pixel) * 0.5), shown);
			// The door in the middle, with whoever sells inside.
			float door = step(abs(m.x - 2.5), 0.5) * step(m.y, 2.05);
			tone = mix(tone, vec3(0.10, 0.085, 0.07), door);
			glow = (tone + 0.03) * vec3(1.0, 0.90, 0.72) * mix(0.1, 1.5, night);
		} else {
			tone = wall_tone(LANDMARK, seed) * (0.8 + 0.3 * stain) * (1.0 - 0.3 * lines(m.x, 1.25, 0.012, pixel));
			vec2 id = floor(m / vec2(1.25, 3.0));
			vec2 q = vec2(fract(m.x / 1.25) - 0.5, (m.y - 1.35) / 1.5);
			float sheet = step(abs(q.x), 0.42) * step(abs(q.y), 0.5);
			vec3 ground = 0.24 + 0.20 * cos(6.283 * (hash(id + 3.0) + vec3(0.0, 0.28, 0.6)));
			vec3 shape = 0.30 + 0.24 * cos(6.283 * (hash(id + 5.0) + 0.4 + vec3(0.0, 0.33, 0.67)));
			vec3 poster = mix(ground, shape, step(length(q - vec2(0.0, 0.1)), 0.24));
			poster = mix(poster, vec3(0.5), step(abs(q.y + 0.33), 0.05) * step(abs(q.x), 0.3));
			tone = mix(tone, poster, sheet);
			glow = poster * sheet * night * 0.5;
			shine = 0.5;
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
	}
	if (up > 0.5 && part != HEDGE) {
		// Whatever lies flat collects dust and moss.
		tone *= 0.82;
	}

	float wet = wetness * smoothstep(-0.4, 0.4, up);
	ALBEDO = tone * mix(1.0, mix(0.82, 0.62, step(0.5, up)), wet);
	ROUGHNESS = mix(shine, min(shine, 0.4), wet);
	METALLIC = metal;
	EMISSION = glow * window_power;
	if (lamp_power > 0.0) {
		float above = part == CANOPY || part == AWNING ? 3.5 : (part == SIGN || part == CLOCK || part == LAMP || part >= BARBER_POLE ? 12.0 : max(m.y, 0.0));
		EMISSION += ALBEDO * street_glow(at, out_dir, above, distance_m);
	}
}
