// What stands in the autodrome and in the sambadrome: walls, rails, tyres, fences, seats, roofs of cloth
// and steel. The data comes from tools/osm-import/src/autodrome/kit.rs in COLOR:
// r = seed, g = material, b = one number of its own, a = a colour of the palette.
// UV is metres along the piece and above its foot. What one can see through is cut
// by a pattern of dots, as in bars.gdshader.
shader_type spatial;
render_mode cull_disabled;

#include "res://world/building_style.gdshaderinc"
#include "res://world/masonry.gdshaderinc"
#include "res://world/street_glow.gdshaderinc"

const int CONCRETE_WALL = 0;
const int RAIL = 1;
const int TYRES = 2;
const int FENCE = 3;
const int CLOTH = 4;
const int STEEL = 5;
const int SEATS = 6;
const int STEPS = 7;
const int SHUTTER = 8;
const int GLAZING = 9;
const int PAINT = 10;
const int SHEET = 11;
const int TRUSS = 12;
const int LED = 13;
const int FLOOR = 14;
const int BARS = 15;

const vec3 FLOOD = vec3(1.0, 0.96, 0.86);

uniform float night = 1.0;
uniform float wetness = 0.0;

varying vec3 at;
varying vec3 out_dir;
varying flat vec4 data;

// In the order of `Tone` in tools/osm-import/src/autodrome/build.rs.
vec3 venue_palette(int i) {
	vec3 found = vec3(0.62, 0.62, 0.60);
	found = i == 1 ? vec3(0.030, 0.030, 0.033) : found;
	found = i == 2 ? vec3(0.40, 0.37, 0.30) : found;
	found = i == 3 ? vec3(0.24, 0.24, 0.24) : found;
	found = i == 4 ? vec3(0.70, 0.48, 0.03) : found;
	found = i == 5 ? vec3(0.015, 0.075, 0.30) : found;
	found = i == 6 ? vec3(0.012, 0.115, 0.15) : found;
	found = i == 7 ? vec3(0.42, 0.018, 0.016) : found;
	found = i == 8 ? vec3(0.018, 0.16, 0.045) : found;
	found = i == 9 ? vec3(0.34, 0.35, 0.36) : found;
	found = i == 10 ? vec3(0.62, 0.20, 0.02) : found;
	found = i == 11 ? vec3(0.10, 0.105, 0.11) : found;
	found = i == 12 ? vec3(0.30, 0.24, 0.17) : found;
	found = i == 13 ? vec3(0.48, 0.52, 0.55) : found;
	found = i == 14 ? vec3(0.05, 0.05, 0.12) : found;
	found = i == 15 ? vec3(0.75, 0.75, 0.73) : found;
	found = i == 16 ? vec3(0.135, 0.052, 0.026) : found;
	return found;
}

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = NORMAL;
	data = COLOR;
}

float screen_dots(vec2 place) {
	return fract(52.9829189 * fract(dot(floor(place), vec2(0.06711056, 0.00583715))));
}

void fragment() {
	int part = int(data.g * 255.0 + 0.5);
	int detail = int(data.b * 255.0 + 0.5);
	float s = floor(data.r * 255.0 + 0.5);
	vec3 paint = venue_palette(int(data.a * 255.0 + 0.5) % 17);
	vec2 m = UV;
	vec2 dx = dFdx(m);
	vec2 dy = dFdy(m);
	vec2 aa = fwidth(m) * 0.7 + 0.0005;
	float pixel = max(aa.x, aa.y);
	float near = 1.0 - smoothstep(0.02, 0.10, pixel);
	float dirt = noise(vec2(m.x * 0.7 + s, m.y * 2.0)) * 0.6 + noise(at.xz * 0.9 + m.y * 3.0) * 0.4;
	vec3 tone = paint;
	vec3 glow = vec3(0.0);
	float shine = 0.6;
	float metal = 0.0;
	float cover = 1.0;
	float through = 0.0;
	Relief relief = Relief(vec2(0.0), 0.0);
	Coat coat = coat_of(GRAIN_NONE, paint);
	if (part == CONCRETE_WALL || part == STEPS || part == FLOOR) {
		coat = coat_of(part == FLOOR ? GRAIN_CEMENT : GRAIN_BOARDS, part == CONCRETE_WALL ? paint : vec3(0.265, 0.255, 0.235));
	}
	vec4 skin = laid(coat, m, s, dx, dy, relief);

	if (part == CONCRETE_WALL) {
		tone = skin.rgb * (0.72 + 0.4 * dirt);
		// Cast in lengths of four metres; the rain runs from the joints.
		float joint = abs(fract(m.x / 4.0) - 0.5) * 4.0;
		joint = 2.0 - joint;
		tone *= 1.0 - 0.5 * within(joint, 0.012, pixel) * near;
		tone *= 1.0 - 0.20 * smoothstep(0.55, 0.85, noise(vec2(m.x * 2.3, m.y * 0.35 + s)));
		if (detail == 1) {
			// The steps of a stand seen from below, in their own shade.
			float under = fract(m.y / 0.9);
			tone *= mix(mix(0.34, 0.74, smoothstep(0.0, 0.55, under)), 0.52, smoothstep(0.15, 0.5, aa.y));
		} else {
			tone *= mix(0.62, 1.0, smoothstep(0.0, 0.22, m.y + 0.06 * noise(vec2(m.x * 3.0, s))));
		}
		shine = 0.88;
	} else if (part == RAIL) {
		// Beams with two ridges, one over the other, bolted to a post every two metres.
		float v = fract(m.y / 0.31);
		float wave = cos((v - 0.5) * 4.0 * 3.14159);
		relief.lean.y += sin((v - 0.5) * 4.0 * 3.14159) * 0.85 * (1.0 - smoothstep(0.03, 0.12, aa.y));
		float gap = within(min(v, 1.0 - v) * 0.31, 0.012, aa.y);
		tone = vec3(0.36, 0.37, 0.38) * (0.80 + 0.16 * wave) * (0.78 + 0.35 * dirt);
		tone = mix(tone, vec3(0.05), gap);
		float bolt = within(length(vec2((abs(fract(m.x / 2.0) - 0.5) - 0.42) * 2.0, (v - 0.5) * 0.31)), 0.022, pixel) * near;
		tone *= 1.0 - 0.6 * bolt;
		shine = 0.42;
		metal = 0.55;
	} else if (part == TYRES) {
		// Stacks side by side, tied, some of them painted.
		float across = (fract(m.x / 0.64) - 0.5) * 0.64;
		float stack = floor(m.x / 0.64);
		float v = fract(m.y / 0.21);
		float round_x = across / 0.32;
		relief.lean.x += round_x * 1.1 * (1.0 - smoothstep(0.05, 0.25, aa.x));
		relief.lean.y += (v - 0.5) * 1.3 * (1.0 - smoothstep(0.02, 0.10, aa.y));
		float gap = max(smoothstep(0.80, 1.0, abs(round_x)), smoothstep(0.36, 0.5, abs(v - 0.5)));
		vec3 rubber = vec3(0.022, 0.022, 0.024) * (0.8 + 0.6 * hash(vec2(stack, floor(m.y / 0.21) + s)));
		vec3 belt = mod(floor(m.x / 5.12), 2.0) < 0.5 ? paint : venue_palette(0);
		tone = detail == 0 ? rubber : mix(rubber, belt * (0.65 + 0.4 * dirt), 0.93);
		tone *= 1.0 - 0.75 * gap;
		shine = 0.85;
	} else if (part == FENCE) {
		// Welded mesh of 5 by 20 cm on posts of steel, with cables along it.
		vec2 cell = detail == 1 ? vec2(0.07, 0.07) : vec2(0.05, 0.20);
		vec2 q = detail == 1 ? vec2(m.x + m.y, m.x - m.y) : m;
		vec2 edge = (0.5 - abs(fract(q / cell) - 0.5)) * cell;
		float wide = max(0.0035, 0.32 * pixel);
		cover = 1.0 - smoothstep(wide, wide + pixel, min(edge.x, edge.y));
		float thin = detail == 1 ? 0.18 : 0.24;
		cover = mix(cover, thin, smoothstep(0.004, 0.016, pixel));
		float cable = within(abs(fract(m.y / 0.75) - 0.5) * 0.75, 0.009, 0.0005) * step(aa.y, 0.02);
		cover = max(cover, detail == 0 ? cable * step(0.4, m.y) : 0.0);
		tone = vec3(0.30, 0.305, 0.31);
		shine = 0.5;
	} else if (part == CLOTH) {
		// White membrane: the sun comes through, and the seams stay darker.
		float seam = within(abs(fract(m.x / 2.4) - 0.5) * 2.4, 0.03, pixel);
		tone = (detail == 2 ? paint * 0.8 : vec3(0.50, 0.49, 0.46)) * (0.82 + 0.22 * noise(at.xz * 0.35)) * (1.0 - 0.14 * seam);
		tone *= 1.0 - 0.18 * smoothstep(0.55, 0.9, noise(m * vec2(1.4, 0.25) + s));
		through = 0.22;
		glow = vec3(1.0, 0.93, 0.80) * night * (detail == 1 ? 0.10 : 0.0);
		shine = 0.72;
	} else if (part == STEEL) {
		tone = paint * (0.80 + 0.28 * dirt);
		shine = 0.45;
		metal = 0.15;
	} else if (part == SEATS) {
		// Rows of 80 cm and seats of half a metre, blue with letters in yellow blocks.
		vec2 id = vec2(floor(m.x / 0.5), floor(m.y / 0.8));
		vec2 q = vec2(fract(m.x / 0.5), fract(m.y / 0.8));
		bool aisle = fract(m.x / 11.0) < 0.10;
		float shape = step(0.10, q.x) * step(q.x, 0.90) * step(0.25, q.y) * step(q.y, 0.92);
		float far_share = smoothstep(0.08, 0.35, pixel);
		vec3 seat = paint * (0.80 + 0.35 * hash(id + s));
		vec3 step_tone = vec3(0.20, 0.195, 0.185);
		tone = mix(step_tone, seat, mix(shape, 0.62, far_share));
		tone *= mix(mix(0.45, 1.0, smoothstep(0.0, 0.35, q.y)), 0.8, far_share);
		if (aisle) {
			tone = mix(step_tone, venue_palette(4), step(0.86, fract(m.y / 0.4)) * (1.0 - far_share));
		}
		shine = 0.55;
	} else if (part == STEPS) {
		// Bare concrete to sit on, with yellow stairs up through it.
		tone = skin.rgb * (0.78 + 0.35 * dirt);
		if (fract(m.x / 24.0) < 0.075) {
			tone = mix(tone, venue_palette(4) * 0.8, step(0.55, fract(m.y / 0.4)) * 0.85);
		}
		shine = 0.92;
	} else if (part == SHUTTER) {
		float slat = fract(m.y / 0.11);
		tone = paint * mix(0.72 + 0.35 * slat, 0.9, smoothstep(0.02, 0.08, aa.y)) * (0.85 + 0.2 * dirt);
		relief.lean.y += (slat - 0.5) * 0.6 * near;
		shine = 0.5;
		metal = 0.2;
	} else if (part == GLAZING) {
		float bar = max(within((0.5 - abs(fract(m.x / 1.6) - 0.5)) * 1.6, 0.03, aa.x), within((0.5 - abs(fract(m.y / 1.5) - 0.5)) * 1.5, 0.03, aa.y));
		tone = mix(vec3(0.020, 0.032, 0.036), vec3(0.30), bar);
		vec2 room = floor(m / vec2(4.8, 3.0));
		glow = vec3(1.0, 0.90, 0.72) * night * step(0.45, hash(room + s)) * 0.55 * (1.0 - bar);
		shine = mix(0.06, 0.5, bar);
	} else if (part == PAINT) {
		tone = paint * (0.90 + 0.12 * dirt);
		glow = detail == 1 ? paint * night * 0.8 : vec3(0.0);
		shine = 0.55;
	} else if (part == SHEET) {
		// Corrugated, 20 cm a wave.
		float wave = sin(m.x / 0.2 * 6.2832);
		tone = paint * (0.86 + 0.12 * wave * near) * (0.80 + 0.28 * dirt);
		relief.lean.x += cos(m.x / 0.2 * 6.2832) * 0.5 * near;
		// 1: new, so nothing has run down it yet.
		float runs = detail == 1 ? 0.05 : 0.3;
		tone *= 1.0 - runs * smoothstep(0.62, 0.9, noise(vec2(m.x * 1.1 + s, m.y * 0.2)));
		shine = 0.5;
		metal = 0.2;
	} else if (part == TRUSS) {
		// The two chords and the zigzag between them: UV.y from 0 to 1 across it, UV.x in
		// times its height.
		float cell = fract(m.x);
		float zig = abs(m.y - (1.0 - abs(cell * 2.0 - 1.0))) * 0.45;
		float chord = min(m.y, 1.0 - m.y);
		float wide = max(0.045, pixel * 0.7);
		cover = max(within(chord, wide * 1.4, 0.0005), within(zig, wide * 0.8, 0.0005));
		cover = mix(cover, 0.42, smoothstep(0.12, 0.4, pixel));
		tone = paint * (0.85 + 0.2 * dirt);
		shine = 0.45;
	} else if (part == LED) {
		// Rows of diodes: dark by day unless they are on.
		vec2 dot_at = fract(m / 0.02) - 0.5;
		float lit = mix(within(length(dot_at), 0.36, 0.05), 0.45, smoothstep(0.004, 0.012, pixel));
		tone = vec3(0.012);
		glow = paint * lit * (detail == 1 ? 2.6 : 0.12);
		shine = 0.35;
	} else if (part == FLOOR) {
		tone = skin.rgb * (0.85 + 0.25 * dirt);
		shine = 0.8;
		if (detail == 1) {
			// The runway of the samba schools: slabs of four metres, washed and pale, with
			// the marks of the wheels of the floats.
			tone = mix(tone, vec3(0.27, 0.265, 0.25), 0.62) * (0.88 + 0.16 * noise(at.xz * 0.23));
			vec2 slab = (0.5 - abs(fract(m / vec2(4.0, 3.5)) - 0.5)) * vec2(4.0, 3.5);
			float joint = max(within(slab.x, 0.012, aa.x), within(slab.y, 0.012, aa.y));
			tone *= 1.0 - 0.45 * joint * near;
			tone *= 1.0 - 0.16 * smoothstep(0.62, 0.9, noise(vec2(m.x * 0.10, m.y * 2.6)));
			shine = 0.62;
		} else if (detail == 2) {
			// Yards of old concrete, patched, with grass in the joints.
			vec2 slab = (0.5 - abs(fract(m / 5.0) - 0.5)) * 5.0;
			float joint = max(within(slab.x, 0.02, aa.x), within(slab.y, 0.02, aa.y));
			float patch_tone = hash(floor(m / 5.0) + 3.0);
			tone *= 0.72 * mix(0.86, 1.10, patch_tone) * (1.0 - 0.22 * smoothstep(0.55, 0.85, noise(at.xz * 0.35)));
			tone = mix(tone, vec3(0.05, 0.075, 0.025), joint * near * step(0.45, noise(m * 1.7)) * 0.8);
			shine = 0.88;
		}
	} else if (part == BARS) {
		// Upright bars of steel every 13 cm between two rails.
		float bar = abs(fract(m.x / 0.13) - 0.5) * 0.13;
		float wide = max(0.012, 0.4 * aa.x);
		cover = 1.0 - smoothstep(wide, wide + aa.x, bar);
		cover = mix(cover, 0.22, smoothstep(0.02, 0.07, aa.x));
		float rail = min(abs(m.y - 0.25), abs(m.y - 1.95));
		cover = max(cover, within(rail, 0.022, max(aa.y, 0.0005)));
		tone = paint * (0.85 + 0.2 * dirt);
		shine = 0.5;
		metal = 0.1;
	}
	if (cover < 0.999 && cover < mix(0.5, screen_dots(FRAGCOORD.xy), 0.92)) {
		discard;
	}
	float exposed = smoothstep(0.2, 0.8, out_dir.y);
	tone *= 1.0 - 0.28 * wetness * exposed * (1.0 - metal);
	ALBEDO = tone;
	ROUGHNESS = mix(shine, min(shine, 0.30), wetness * exposed);
	METALLIC = metal;
	SPECULAR = 0.5;
	BACKLIGHT = tone * through;
	vec3 lean = leaning(relief, at, m, pixel);
	NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(lean, 0.0)).xyz);
	// The arches of the sambadrome light its runway and who sits beside it.
	if (detail == 1 && (part == STEPS || part == SEATS)) {
		glow += tone * FLOOD * night * 0.34;
	} else if (part == FLOOR && detail > 0) {
		float away = max(abs(m.y) - 8.0, 0.0);
		float along = max(abs(m.x - 260.0) - 270.0, 0.0);
		glow += tone * FLOOD * night * 0.62 * exp(-(away * away) / 90.0 - (along * along) / 700.0);
	}
	EMISSION = glow;
	if (lamp_power > 0.0) {
		EMISSION += tone * street_glow(at, out_dir, max(m.y, 0.0), length(VERTEX));
	}
}
