// What sticks out of the walls: balconies, ledges, canopies, awnings, air
// conditioners, water tanks, yard walls and gates. The data comes from
// tools/osm-import (dressing.rs) in COLOR: r = seed of the building, g = material,
// b = one number of its own, a = kind of building. UV is metres along the piece
// and above its foot.
shader_type spatial;

#include "res://world/building_style.gdshaderinc"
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

uniform float night = 1.0;
uniform float wetness = 0.0;
uniform float window_power = 1.0;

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
		float above = part == CANOPY || part == AWNING ? 3.5 : max(m.y, 0.0);
		EMISSION += ALBEDO * street_glow(at, out_dir, above, distance_m);
	}
}
