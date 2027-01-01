// What every car of the traffic shares, whatever its mesh: the numbers each instance
// brings, its dents, its plates and who sits inside. For traffic_car.gdshader, which draws
// a whole car over a plain skin, and for street_car.gdshader, over a car of the game.

#include "res://police/livery.gdshaderinc"

uniform vec4 ends;
uniform vec4 cabin;
uniform vec4 posts;
uniform vec4 glass;
uniform vec4 head;
uniform vec4 tail;
uniform vec2 arch;
uniform float half_width = 0.84;
// Hatch, sedan, van, pickup and bus, as in SHAPES; -1 is a taxi and 5 a police
// patrol.
uniform int style = 0;
uniform float night = 1.0;
uniform float wet = 0.5;
uniform sampler2D signs : filter_linear_mipmap_anisotropic, hint_default_black;
uniform sampler2D stencil : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;

varying vec3 at;
varying vec3 way;
varying vec3 paint;
// Whoever looks, in the frame of the car.
varying flat vec3 eye;
// Somebody is at the wheel.
varying flat float driven;
varying flat vec4 lamps;
varying flat float chance;
// Dents at the corners: front left and right, rear left and right.
varying flat vec4 corners;
// Damage of the metal right here, and of the whole nose for its glass.
varying float hurt;
varying flat float nose;
// How much whoever looks is ahead of the car: 1 right in its beam.
varying float facing;

const int BUS = 4;
const int PATROL = 5;
// How far the deepest dent goes into an end and into a side, and how much of
// the car behind it folds, in metres.
const float END_DEEP = 0.42;
const float SIDE_DEEP = 0.24;
const float FOLD = 1.25;

float patch_at(int code, int index) {
	return float((code >> (index * 3)) & 7) / 7.0;
}

float speck(vec3 cell) {
	return fract(sin(dot(cell, vec3(12.9898, 78.233, 37.719))) * 43758.5453);
}

// Folds a hand wide, -0.5..0.5.
float ripple(vec3 p) {
	p *= 9.0;
	vec3 cell = floor(p);
	vec3 f = p - cell;
	vec4 row;
	for (int i = 0; i < 4; i++) {
		vec3 one = cell + vec3(0.0, float(i & 1), float(i >> 1));
		row[i] = mix(speck(one), speck(one + vec3(1.0, 0.0, 0.0)), f.x);
	}
	return clamp((mix(mix(row.x, row.y, f.y), mix(row.z, row.w, f.y), f.z) - 0.5) * 1.7, -0.5, 0.5);
}

// Moves a point of the body to where the dents put it. Three patches share each
// end and each side.
vec3 crush(vec3 p, int code, out float damage) {
	float u = clamp(p.x / half_width, -1.0, 1.0);
	float along = clamp((p.z - ends.x) / (ends.y - ends.x) * 2.0 - 1.0, -1.0, 1.0);
	float front = mix(patch_at(code, 1), patch_at(code, u < 0.0 ? 0 : 2), abs(u));
	float rear = mix(patch_at(code, 5), patch_at(code, u < 0.0 ? 6 : 4), abs(u));
	float middle = patch_at(code, u < 0.0 ? 7 : 3);
	int corner = along < 0.0 ? (u < 0.0 ? 0 : 2) : (u < 0.0 ? 6 : 4);
	float side = mix(middle, patch_at(code, corner) * 0.5, smoothstep(0.3, 1.0, abs(along)));

	float from_front = p.z - ends.x;
	float from_rear = ends.y - p.z;
	float fold_front = front * (1.0 - smoothstep(0.0, FOLD, from_front));
	float fold_rear = rear * (1.0 - smoothstep(0.0, FOLD, from_rear));
	float skin = side * smoothstep(0.35, 1.0, abs(u)) * (1.0 - 0.6 * smoothstep(0.9, 1.4, p.y));
	damage = max(max(fold_front, fold_rear), skin);

	float rough = ripple(p);
	// A bus is as strong as it is long: only the skin gives.
	float give = style == BUS ? 0.45 : 1.0;
	vec3 moved = p;
	moved.z += (fold_front - fold_rear) * END_DEEP * give * (1.0 + 0.5 * rough);
	moved.x -= sign(u) * skin * SIDE_DEEP * give * (1.0 + 0.7 * rough);
	// The bonnet and the boot lid rise where the metal has nowhere to go.
	float buckle = front * smoothstep(0.1, 0.5, from_front) * (1.0 - smoothstep(0.6, FOLD, from_front));
	buckle += rear * 0.7 * smoothstep(0.1, 0.35, from_rear) * (1.0 - smoothstep(0.4, 0.9, from_rear));
	moved.y += buckle * give * smoothstep(0.55, 0.75, p.y) * (1.0 - smoothstep(0.95, 1.1, p.y)) * 0.17;
	moved.y += damage * rough * 0.05;
	return moved;
}

// How much a pixel changes, in metres. Next to the edge of a branch the card has
// nothing to compare with and answers nonsense, hence the ceiling.
float blur_of(float d) {
	return clamp(fwidth(d), 1e-4, 0.05);
}

float cover(float d) {
	return clamp(0.5 - d / blur_of(d), 0.0, 1.0);
}

// A line this wide on both sides that grows faint, not broken, from far away.
float hair(float d, float wide) {
	float blur = blur_of(d);
	return smoothstep(wide + blur, wide, d) * min(wide * 2.0 / blur + 0.15, 1.0);
}

float slab(vec2 p, vec2 size, float r) {
	vec2 q = abs(p) - size + r;
	return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

// Noise without edges, 0..1.
float cloud(vec2 p) {
	vec2 cell = floor(p);
	vec2 f = p - cell;
	f = f * f * (3.0 - 2.0 * f);
	float low = mix(hash(cell), hash(cell + vec2(1.0, 0.0)), f.x);
	float high = mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), f.x);
	return mix(low, high, f.y);
}

// A groove or a ridge across a sheet, by how far it is and how wide: which way
// the sheet leans there.
float lean(float d, float wide) {
	d /= wide;
	return d * exp(-d * d) * 2.3;
}

// Three by five dots each, the first at the top left.
int traffic_car_glyphs(int i) {
	int found = 31599;
	found = i == 1 ? 11415 : found;
	found = i == 2 ? 29671 : found;
	found = i == 3 ? 29647 : found;
	found = i == 4 ? 23497 : found;
	found = i == 5 ? 31183 : found;
	found = i == 6 ? 31215 : found;
	found = i == 7 ? 29257 : found;
	found = i == 8 ? 31727 : found;
	found = i == 9 ? 31695 : found;
	found = i == 10 ? 11245 : found;
	found = i == 11 ? 31015 : found;
	found = i == 12 ? 23533 : found;
	found = i == 13 ? 23469 : found;
	found = i == 14 ? 31716 : found;
	found = i == 15 ? 23407 : found;
	return found;
}

// The three letters and four numbers of a plate, `p` from its middle in metres.
float plate_text(vec2 p) {
	float slot = floor(p.x / 0.045 + 4.0);
	vec2 q = vec2(fract(p.x / 0.045 + 4.0) / 0.74, 0.5 - p.y / 0.066);
	if (slot < 0.0 || slot > 7.0 || q.x >= 1.0 || q.y < 0.0 || q.y >= 1.0) {
		return 0.0;
	}
	if (slot == 3.0) {
		return step(abs(q.y - 0.5), 0.06) * step(abs(q.x - 0.5), 0.3);
	}
	float luck = hash(vec2(slot, floor(chance * 4095.0 + 0.5)));
	int glyph = traffic_car_glyphs(slot < 3.0 ? 10 + int(luck * 5.99) : int(luck * 9.99));
	int dot_at = int(q.y * 5.0) * 3 + int(q.x * 3.0);
	return float((glyph >> (14 - dot_at)) & 1);
}

// Grey, or red on what drives for hire.
vec3 plate_color(vec2 p) {
	bool hired = style == -1 || style == BUS;
	vec3 sheet = hired ? vec3(0.30, 0.012, 0.012) : vec3(0.36);
	vec3 ink = hired ? vec3(0.6) : vec3(0.012);
	float sharp = smoothstep(0.012, 0.004, fwidth(p.x));
	float letters = mix(0.35 * step(abs(p.x), 0.17) * step(abs(p.y), 0.035), plate_text(p + vec2(0.0, 0.008)), sharp);
	return mix(sheet, ink, letters);
}

// How far along `d` an egg is, or very far.
float egg(vec3 o, vec3 d, vec3 center, vec3 size) {
	vec3 p = (o - center) / size;
	vec3 q = d / size;
	float a = dot(q, q);
	float b = dot(p, q);
	float h = b * b - a * (dot(p, p) - 1.0);
	float t = (-b - sqrt(max(h, 0.0))) / a;
	return h < 0.0 || t < 0.0 ? 1e3 : t;
}

// The same egg, brighter on top: light comes in through the glass all around.
void rounded(inout float t, inout vec3 color, vec3 o, vec3 d, vec3 center, vec3 size, vec3 its) {
	float hit = egg(o, d, center, size);
	if (hit < t) {
		vec3 n = normalize((o + d * hit - center) / (size * size));
		color = its * (0.62 + 0.5 * n.y - 0.18 * n.z);
		t = hit;
	}
}

void nearer(inout float t, inout vec3 color, float other, vec3 its) {
	color = other < t ? its : color;
	t = min(t, other);
}

// What is behind the glass from `o` along `d`: seats, whoever drives and, if
// nothing is in the way, the street on the other side.
vec3 cabin_view(vec3 o, vec3 d) {
	float seat = posts.x - 0.04;
	float high = glass.x + 0.20;
	// Out of the box of the cabin.
	vec3 low_corner = vec3(-half_width * 0.86, high - 0.62, cabin.x);
	vec3 high_corner = vec3(half_width * 0.86, max(glass.y, high + 0.2), cabin.w);
	vec3 walls = (mix(low_corner, high_corner, step(vec3(0.0), d)) - o) / (d + sign(d) * 1e-5 + 1e-6);
	float t = min(walls.x, min(walls.y, walls.z));
	vec3 out_at = o + d * t;
	bool open_there = out_at.y > high - 0.17 && out_at.y < high_corner.y - 0.05;
	vec3 street = mix(vec3(0.085, 0.083, 0.08), vec3(0.24, 0.27, 0.30), smoothstep(-0.12, 0.10, d.y));
	vec3 lining = vec3(0.035, 0.034, 0.033) * (out_at.y > high ? 2.2 : 1.0);
	vec3 color = open_there ? street : lining;

	vec3 cloth = mix(vec3(0.05), vec3(0.13, 0.12, 0.105), step(0.6, fract(chance * 7.0)));
	for (float x = -0.36; x < 0.5; x += 0.72) {
		nearer(t, color, egg(o, d, vec3(x, high - 0.34, seat + 0.17), vec3(0.24, 0.36, 0.09)), cloth);
		nearer(t, color, egg(o, d, vec3(x, high + 0.02, seat + 0.19), vec3(0.13, 0.085, 0.05)), cloth);
	}
	if (style != 3) {
		nearer(t, color, egg(o, d, vec3(0.0, high - 0.33, seat + 1.05), vec3(0.72, 0.29, 0.12)), cloth);
	}
	if (driven > 0.5) {
		for (float x = -0.36; x < 0.5; x += 0.72) {
			float who = fract(chance * 53.0 + x);
			if (x > 0.0 && who < 0.62) {
				break;
			}
			vec3 skin = mix(vec3(0.10, 0.05, 0.03), vec3(0.52, 0.33, 0.24), fract(who * 13.0));
			// Mostly grey, white or dark, with a washed colour here and there.
			vec3 dye = vec3(fract(who * 5.0), fract(who * 9.0), fract(who * 17.0));
			vec3 shirt = mix(vec3(0.04 + 0.5 * dye.x * dye.x), 0.05 + 0.3 * dye, 0.45);
			rounded(t, color, o, d, vec3(x, high, seat - 0.03), vec3(0.078, 0.115, 0.095), skin);
			rounded(t, color, o, d, vec3(x, high - 0.12, seat), vec3(0.055, 0.08, 0.055), skin);
			rounded(t, color, o, d, vec3(x, high + 0.035, seat - 0.005), vec3(0.088, 0.10, 0.10), vec3(0.018));
			rounded(t, color, o, d, vec3(x, high - 0.36, seat + 0.01), vec3(0.215, 0.20, 0.12), shirt);
			rounded(t, color, o, d, vec3(x, high - 0.55, seat - 0.05), vec3(0.19, 0.24, 0.14), shirt);
		}
		// The steering wheel, a ring leaning back.
		vec3 axis = vec3(0.0, 0.42, 0.9);
		vec3 middle = vec3(-0.36, high - 0.33, seat - 0.40);
		float on = dot(middle - o, axis) / dot(d, axis);
		if (on > 0.0 && abs(distance(o + d * on, middle) - 0.175) < 0.017) {
			nearer(t, color, on, vec3(0.012));
		}
	}
	return color;
}

// The lit inside of a bus through its side: seats, bars and heads.
vec3 aboard(vec2 p) {
	float seat = floor(p.x / 0.78);
	vec2 q = vec2(fract(p.x / 0.78) * 0.78 - 0.39, p.y);
	float who = hash(vec2(seat, floor(chance * 997.0)));
	float body = slab(q - vec2(0.0, 1.32), vec2(0.21, 0.22), 0.1);
	float face = length((q - vec2(0.0, 1.66)) / vec2(0.85, 1.0)) - 0.115;
	float someone = step(0.45, who) * cover(min(body, face));
	float bar = cover(abs(q.x + 0.3) - 0.014);
	vec3 light = vec3(1.0, 0.95, 0.84) * mix(0.35, 1.0, smoothstep(1.3, 2.5, p.y));
	return light * (1.0 - 0.88 * someone) * (1.0 - 0.6 * bar);
}

// Paint scraped off in streaks along the car, more on the edges, 0..1.
float scraped(vec2 grain) {
	float where = cloud(grain * vec2(3.1, 4.3));
	float streak = cloud(grain * vec2(6.0, 62.0)) * 0.6 + cloud(grain * vec2(31.0, 47.0)) * 0.4;
	return smoothstep(0.05, 0.16, hurt * 0.66 - 0.42 * where - 0.45 * streak + 0.1);
}

// Glass crazed by a blow of `hit`: the lines, and the haze they make from far apart.
vec2 craze(vec2 pane, float hit) {
	pane *= vec2(21.0, 27.0);
	vec2 cell = floor(pane);
	float nearest = 9.0;
	float second = 9.0;
	for (int i = 0; i < 9; i++) {
		vec2 one = cell + vec2(float(i % 3) - 1.0, float(i / 3) - 1.0);
		float apart = length(one + vec2(hash(one), hash(one + 7.3)) - pane);
		second = apart < nearest ? nearest : min(second, apart);
		nearest = min(nearest, apart);
	}
	float spread = smoothstep(0.75, 0.2, cloud(pane * 0.13 + chance * 40.0) - hit * 0.35);
	return vec2(smoothstep(0.09, 0.0, second - nearest) * spread * smoothstep(0.35, 0.6, hit), spread);
}
