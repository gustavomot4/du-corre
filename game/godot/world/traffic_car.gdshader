// Every car of the traffic, moving or parked. The mesh of traffic_cars.gd only
// has the outer shape; everything else is drawn here from the place on the car
// in metres: glass, seams, lamps, grille, plates, wheel arches and wheels.
//
// Instance colour: paint. INSTANCE_CUSTOM: metres driven, steering angle,
// lamps as bits (1 lit, 2 braking, 4 blinking right, 8 left) with a random share
// of 12 bits above them, and the dents: eight patches of three bits, clockwise
// from the front left corner (dc_traffic::Wreck).
shader_type spatial;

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
varying vec3 mark;
varying vec3 paint;
// Whoever looks and two ways of the car, as the eye sees them.
varying flat vec3 eye;
varying flat vec3 up;
varying flat vec3 rearward;
varying flat float part;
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

void vertex() {
	part = COLOR.a;
	paint = COLOR.rgb;
	int bits = int(INSTANCE_CUSTOM.z + 0.5);
	chance = float(bits >> 4) / 4096.0;
	int code = int(INSTANCE_CUSTOM.w + 0.5);
	corners = vec4(patch_at(code, 0), patch_at(code, 2), patch_at(code, 6), patch_at(code, 4));
	nose = patch_at(code, 1);
	hurt = 0.0;
	driven = step(0.01, INSTANCE_CUSTOM.x);
	lamps = vec4(float(bits & 1), float((bits >> 1) & 1), float((bits >> 2) & 1), float((bits >> 3) & 1));
	mark = vec3(UV.x, UV2);
	at = VERTEX;
	way = NORMAL;
	vec3 to_eye = normalize(CAMERA_POSITION_WORLD - (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz);
	facing = max(-dot(to_eye, normalize(MODEL_MATRIX[2].xyz)), 0.0);
	eye = (CAMERA_POSITION_WORLD - MODEL_MATRIX[3].xyz) * mat3(MODEL_MATRIX);
	up = MODELVIEW_NORMAL_MATRIX * vec3(0.0, 1.0, 0.0);
	rearward = MODELVIEW_NORMAL_MATRIX * vec3(0.0, 0.0, 1.0);
	if (part > 0.5 && part < 0.7) {
		// A wheel: mark is its radius, where its axle is and whether it steers.
		float rolled = INSTANCE_CUSTOM.x / max(mark.x, 0.1);
		vec2 spoke = vec2(VERTEX.y - mark.x, VERTEX.z - mark.y);
		at = vec3(VERTEX.x, spoke);
		at.yz = mat2(vec2(cos(rolled), sin(rolled)), vec2(-sin(rolled), cos(rolled))) * at.yz;
		float turn = INSTANCE_CUSTOM.y * mark.z;
		float middle = sign(VERTEX.x) * (half_width - 0.12);
		vec2 flat_place = vec2(VERTEX.x - middle, VERTEX.z - mark.y);
		mat2 steer = mat2(vec2(cos(turn), -sin(turn)), vec2(sin(turn), cos(turn)));
		VERTEX.xz = steer * flat_place + vec2(middle, mark.y);
		NORMAL.xz = steer * NORMAL.xz;
	} else if (code > 0) {
		VERTEX = crush(VERTEX, code, hurt);
	}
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
const int GLYPHS[16] = {
	31599, 11415, 29671, 29647, 23497, 31183, 31215, 29257, 31727, 31695,
	11245, 31015, 23533, 23469, 31716, 23407
};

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
	int glyph = GLYPHS[slot < 3.0 ? 10 + int(luck * 5.99) : int(luck * 9.99)];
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
			vec3 shirt = 0.06 + 0.4 * vec3(fract(who * 5.0), fract(who * 9.0), fract(who * 17.0));
			nearer(t, color, egg(o, d, vec3(x, high, seat - 0.03), vec3(0.078, 0.115, 0.095)), skin);
			nearer(t, color, egg(o, d, vec3(x, high + 0.035, seat - 0.005), vec3(0.088, 0.10, 0.10)), vec3(0.018));
			nearer(t, color, egg(o, d, vec3(x, high - 0.34, seat), vec3(0.225, 0.235, 0.13)), shirt);
		}
		// Arms up to the wheel.
		nearer(t, color, egg(o, d, vec3(-0.36, high - 0.30, seat - 0.38), vec3(0.19, 0.19, 0.02)), vec3(0.02));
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

void fragment() {
	bool bus = style == BUS;
	vec3 n = normalize(way);
	float side = abs(at.x);
	vec3 color = paint;
	float rough = 0.3;
	float metal = 0.12;
	vec3 glow = vec3(0.0);
	// A lamp goes with its corner.
	vec4 alive = 1.0 - step(0.4, corners);
	float broken = 0.0;
	float luck = fract(chance * 31.0);
	float away = distance(eye, at);
	// The way the sheet leans here: up and to the back.
	vec2 bend = vec2(0.0);
	float open_air = 1.0;

	if (part > 0.5 && part < 0.7) {
		float r = length(at.yz) / mark.x;
		float rim = cover(r - 0.67);
		float turn = atan(at.y, at.z) / 6.2832;
		float hole;
		vec3 alloy = vec3(0.36, 0.37, 0.38);
		if (bus || luck < 0.3) {
			// Steel with a cap over it, slots near the edge.
			float slots = bus ? 10.0 : 12.0;
			float gap = (abs(fract(turn * slots) - 0.5) - 0.2) * 6.2832 * r / slots;
			hole = cover(max(gap, abs(r - 0.54) - 0.05) * mark.x);
			alloy *= 0.8;
		} else if (luck < 0.45) {
			// Bare steel, painted black, with small round holes.
			vec2 q = vec2((fract(turn * 9.0) - 0.5) * 6.2832 * r / 9.0, r - 0.48);
			hole = cover((length(q) - 0.055) * mark.x);
			alloy = mix(vec3(0.045), vec3(0.3), cover((r - 0.17) * mark.x));
		} else {
			float spokes = luck < 0.7 ? 5.0 : (luck < 0.85 ? 7.0 : 10.0);
			// Spokes that grow thinner towards the rim, on a hub.
			float across = (0.5 - abs(fract(turn * spokes) - 0.5)) * 6.2832 * r / spokes;
			float wide = mix(0.085, 0.045, r / 0.6) * (spokes > 6.0 ? 0.85 : 1.2);
			hole = cover(max(max(wide - across, 0.23 - r), r - 0.585) * mark.x);
			alloy *= 1.0 - 0.35 * smoothstep(wide * 0.5, wide, across);
		}
		// Nuts around the hub, and the disc of the brake behind the holes.
		vec2 nut = vec2((fract(turn * 4.0) - 0.5) * 6.2832 * r / 4.0, r - 0.14);
		alloy *= 1.0 - 0.6 * cover((length(nut) - 0.022) * mark.x);
		vec3 deep = vec3(0.012) + vec3(0.07) * step(0.2, r) * step(r, 0.46);
		float groove = step(0.985, r) * step(0.5, fract(abs(at.x) * 38.0)) + 0.6 * cover(abs(r - 0.86) - 0.006);
		vec3 rubber = vec3(0.020) * (1.0 - 0.6 * min(groove, 1.0));
		color = mix(rubber, mix(alloy, deep, hole), rim);
		// Brake dust and the street.
		color = mix(color, vec3(0.05, 0.045, 0.04), 0.35 * chance + 0.15);
		rough = mix(0.86, mix(0.32, 0.8, hole), rim);
		metal = 0.7 * rim * (1.0 - hole);
		open_air = 0.75;
	} else if (part < 0.15) {
		// The bar on the roof of a patrol: on its rounds one side and then the
		// other lights up slowly. In a hurry it is another car (police/).
		float turn = sin(TIME * 3.4 + chance * 6.2832);
		float level = smoothstep(-0.2, 0.8, at.x < 0.0 ? turn : -turn);
		vec3 lens = at.x < 0.0 ? vec3(1.0, 0.006, 0.03) : vec3(0.008, 0.14, 1.0);
		float rib = cover(min(abs(side - 0.11), abs(side - 0.40)) - 0.008) + cover(side - 0.10);
		color = mix(lens * 0.35, vec3(0.02), min(rib, 1.0));
		glow = lens * (1.0 - min(rib, 1.0)) * (0.15 + 3.4 * level) * mix(0.6, 1.0, night);
		rough = 0.18;
	} else if (part < 0.3) {
		// The box on the roof of a taxi.
		vec2 uv = vec2(mark.z * (n.z > 0.0 ? 1.0 : -1.0), mark.y);
		float letters = 0.0;
		if (abs(n.z) > 0.5) {
			vec2 place = vec2(-uv.x, uv.y) * vec2(0.17, 0.42) + 0.5;
			letters = texture(signs, vec2(place.x, (7.0 + 1.0 - place.y) / 8.0)).r;
		}
		color = mix(vec3(0.75, 0.74, 0.68), vec3(0.03), letters);
		glow = color * vec3(1.0, 0.9, 0.68) * 1.5 * night * lamps.x;
		rough = 0.5;
	} else if (part < 0.5) {
		color = vec3(0.012);
		rough = 0.8;
	} else if (part < 0.8) {
		// A mirror: the shell and the glass facing back.
		float pane = smoothstep(0.85, 0.95, n.z);
		bool black = bus || style == PATROL || chance > 0.45;
		color = mix(black ? vec3(0.02) : paint, vec3(0.5), pane);
		rough = mix(black ? 0.6 : 0.2, 0.05, pane);
		metal = pane;
	} else {
		bool cap = part < 0.95;
		// Wheel arches: cut out of the sides, with a dark lip around them.
		float to_wheel = min(length(at.yz - vec2(arch.x, ends.z).xy * vec2(1.0, 1.0)), length(at.yz - vec2(arch.x, ends.w)));
		if (!cap && side > half_width * 0.7 && to_wheel < arch.y) {
			discard;
		}
		float is_side = smoothstep(0.35, 0.5, abs(n.x));
		float ahead = smoothstep(0.25, 0.5, -n.z) * step(at.z, ends.x + 0.6);
		float behind = smoothstep(0.25, 0.5, n.z) * step(ends.y - 0.6, at.z);
		if (cap) {
			is_side = 0.0;
			ahead = at.z < 0.0 ? 1.0 : 0.0;
			behind = 1.0 - ahead;
		}
		vec3 plastic = vec3(0.022);
		if (style == PATROL) {
			color = patrol_paint(at, n, stencil);
		}
		// Metallic or plain, waxed or left out in the sun.
		float metallic = step(0.35, luck) * step(max(paint.r, max(paint.g, paint.b)), 0.5) * (bus || style == PATROL || style == -1 ? 0.0 : 1.0);
		metal = 0.45 * metallic;
		rough = mix(0.16, 0.42, chance * chance) + 0.08 * metallic;
		// The shoulder pressed into the sheet, under the glass.
		if (!bus) {
			bend.x += is_side * lean(mark.y + 0.115, 0.016) * 0.35 * step(mark.x, 0.0);
			bend.x -= is_side * lean(at.y - 0.36, 0.03) * 0.12;
		}
		// Older ones have bare bumpers, a sill and a strip along the doors.
		// The patrol is the newest thing on the street, and a minivan.
		bool minivan = style == PATROL;
		float bare = minivan ? 0.0 : step(0.45, chance);
		float low = bus ? 0.62 : mix(0.30, 0.508, bare * max(ahead, behind));
		float trim = cover(at.y - low);
		if (!bus) {
			float strip = bare * is_side * cover(abs(at.z) - (-ends.x - 0.25));
			trim = max(trim, strip * cover(abs(at.y - 0.565) - 0.028));
			bend.x += strip * lean(at.y - 0.565, 0.03) * 0.5;
			// The gap over the bumper.
			color *= 1.0 - 0.75 * max(ahead, behind) * hair(abs(at.y - 0.511), 0.004);
		}
		float seams = 0.0;
		float windows = 0.0;
		vec3 behind_glass = vec3(0.0);

		if (bus) {
			// White above, the colour of the area below and sweeping up behind.
			float sweep = at.y - 1.18 - 1.9 * smoothstep(2.0, 5.6, at.z);
			color = mix(vec3(0.6, 0.6, 0.58), paint, cover(sweep));
			color = mix(color, vec3(0.6), is_side * cover(abs(sweep + 0.12) - 0.02));
			float pane = abs(mod(at.z + 5.3, 1.38) - 0.69) - 0.65;
			float row = max(pane, abs(at.y - 1.93) - 0.5);
			row = max(row, abs(at.z - 0.15) - 5.45);
			windows = is_side * cover(row);
			// Two doors on the side of the kerb.
			if (at.x > 0.0) {
				float where = min(abs(at.z + 4.55), abs(at.z - 0.55));
				float door = max(where - 0.56, abs(at.y - 1.42) - 1.02);
				float leaf = max(abs(abs(where) - 0.28) - 0.25, abs(at.y - 1.42) - 0.95);
				windows = mix(windows, is_side * cover(leaf), cover(door));
				color = mix(color, plastic, is_side * cover(door));
			}
			behind_glass = aboard(at.zy);
			float screen = cap ? cover(slab(vec2(at.x, at.y - 1.8), vec2(1.03, 0.68), 0.1)) : 0.0;
			if (at.z < 0.0 && screen > 0.0) {
				windows = max(windows, screen);
				// The driver sits on the left, in the dark.
				float driver = min(length((at.xy - vec2(-0.62, 1.72)) / vec2(0.8, 1.0)) - 0.13, slab(at.xy - vec2(-0.62, 1.36), vec2(0.26, 0.24), 0.1));
				behind_glass = vec3(1.0, 0.94, 0.82) * 0.34 * (1.0 - 0.9 * cover(driver));
			} else if (cap) {
				float back = cover(slab(vec2(at.x, at.y - 1.95), vec2(0.86, 0.38), 0.08));
				windows = max(windows, back);
				behind_glass = vec3(1.0, 0.94, 0.82) * 0.5;
			}
			// Where it goes, in amber.
			float board = (cap && at.z < 0.0) ? cover(slab(vec2(at.x, at.y - 2.72), vec2(0.86, 0.13), 0.02)) : 0.0;
			if (board > 0.0) {
				vec2 uv = vec2(-at.x / 1.66 + 0.5, 0.5 - (at.y - 2.72) / 0.25);
				float row_at = floor(chance * 7.0);
				float letters = texture(signs, vec2(uv.x, (row_at + clamp(uv.y, 0.02, 0.98)) / 8.0)).r;
				color = mix(color, vec3(0.008), board);
				glow += vec3(1.0, 0.46, 0.05) * letters * board * mix(1.2, 3.2, night);
				windows *= 1.0 - board;
			}
		} else {
			float g = mark.y;
			float tall = mark.z;
			// Side glass, inside a frame of the same width all around.
			float d = max(0.035 - g, g - (tall - 0.075));
			d = max(d, max(posts.z - at.z, at.z - posts.w));
			d = max(d, 0.035 - abs(at.z - posts.x));
			d = max(d, 0.04 - abs(at.z - posts.y));
			float beside = (!cap && mark.x > 0.02 && mark.x < 1.04) ? 1.0 : 0.0;
			windows = beside * cover(d);
			float rubber = beside * cover(d - 0.022);
			// Windscreen and rear glass.
			float across = side - half_width * (style == 2 ? 0.78 : 0.655);
			if (mark.x > 1.0 || cap) {
				bool front = at.z < 0.5 * (cabin.y + cabin.z);
				vec2 high = front ? glass.xy : glass.zw;
				float slope = front ? max(cabin.x - at.z, at.z - cabin.y - 0.03) : max(cabin.z - 0.03 - at.z, at.z - cabin.w - 0.02);
				float pane = max(max(high.x - at.y, at.y - high.y), max(across, slope));
				windows = max(windows, cover(pane));
				rubber = max(rubber, cover(pane - 0.02));
				if (front && style != 2) {
					// Wipers at rest.
					float reach = at.x + (at.x < 0.02 ? 0.52 : -0.06);
					float arm = abs(at.y - high.x - 0.012 - 0.085 * reach) - 0.005;
					float wiper = cover(max(arm, abs(reach - 0.25) - 0.25));
					windows *= 1.0 - wiper;
					rubber = max(rubber, min(wiper * 8.0, 1.0));
				}
			}
			color = mix(color, plastic, rubber);
			// Bed of the pickup, seen from above.
			if (style == 3 && !cap && mark.x > 0.0 && at.z > 0.84) {
				float bed = slab(vec2(at.x, at.z - 1.52), vec2(half_width - 0.09, 0.64), 0.03);
				color = mix(color, vec3(0.018) + 0.02 * step(0.5, fract(at.x * 7.0)), cover(bed));
			}
			// Doors, bonnet and boot.
			float body_side = is_side * step(0.24, at.y) * step(mark.x, 0.0);
			float door = min(abs(at.z - posts.z + 0.02), abs(at.z - posts.x));
			if (style != 3 && style != 2) {
				door = min(door, abs(at.z - posts.y + 0.05 + 0.25 * smoothstep(0.75, 0.3, at.y)));
			}
			seams = body_side * hair(door, 0.004);
			float first = at.z - posts.z + 0.02;
			float second = at.z - posts.x;
			bend.y -= body_side * lean(abs(first) < abs(second) ? first : second, 0.009) * 0.5;
			float grip = at.y - (minivan ? 0.94 : 0.80);
			float handle = min(slab(vec2(at.z - posts.x + 0.16, grip), vec2(0.075, 0.016), 0.01), slab(vec2(at.z - posts.y + 0.22, grip), vec2(0.075, 0.016), 0.01));
			// A dark cup with the handle over it.
			color *= 1.0 - 0.6 * body_side * cover(handle - 0.012);
			trim = max(trim, body_side * cover(handle) * bare);
			// Where the petrol goes in.
			if (style != PATROL && style != 2) {
				float flap = abs(slab(vec2(at.z - ends.w + 0.02, mark.y + 0.17), vec2(0.075, 0.07), 0.02));
				seams = max(seams, body_side * hair(flap, 0.003) * step(0.0, at.x) * step(arch.y + 0.02, to_wheel));
			}
			float lid = abs(at.y - (at.z < 0.0 ? (minivan ? 0.935 : 0.63) : 0.60));
			seams = max(seams, max(ahead, behind) * hair(lid, 0.004) * step(side, half_width * 0.84));
			seams = max(seams, step(1.0, mark.x) * hair(abs(side - half_width * 0.78), 0.004) * step(at.z, cabin.x) * step(ends.x + 0.1, at.z));
		}
		color = mix(color, plastic, trim);
		rough = mix(rough, 0.72, trim);
		color *= 1.0 - 0.8 * seams;
		color = mix(color, vec3(0.014), is_side * cover(to_wheel - arch.y - 0.02 * bare - 0.002));
		open_air = mix(0.35, 1.0, smoothstep(0.16, 0.5, at.y)) * (1.0 - 0.5 * is_side * smoothstep(0.07, 0.0, to_wheel - arch.y));

		// Grille, plate and lamps.
		vec2 face = vec2(side, at.y);
		if (!cap && at.z < ends.x + 0.45 || cap && at.z < 0.0) {
			float grille = slab(vec2(at.x, at.y - head.y), vec2(head.x - head.z - 0.03, head.w * 0.85), 0.012);
			if (!bus && style != 2) {
				// Bars, a mesh or one thin slot, with a badge in the middle.
				float bars = smoothstep(0.2, 0.5, abs(fract(at.y * 42.0) - 0.5));
				if (luck < 0.35) {
					bars = max(bars, smoothstep(0.3, 0.5, abs(fract(at.x * 26.0) - 0.5)));
				} else if (luck > 0.75) {
					grille = max(grille, abs(at.y - head.y) - head.w * 0.45);
				}
				float name_at = head.y;
				float air_at = 0.325;
				float fog_at = 0.33;
				if (minivan) {
					// Two mouths rimmed in chrome, with the badge between them.
					float narrow = mix(0.22, 0.44, smoothstep(0.55, 0.74, at.y));
					grille = min(slab(vec2(at.x, at.y - 0.862), vec2(0.45, 0.036), 0.034), max(side - narrow, abs(at.y - 0.66) - 0.095));
					bars = smoothstep(0.2, 0.5, abs(fract(at.y * 34.0) - 0.5));
					float chrome = cover(abs(grille - 0.010) - 0.008);
					color = mix(color, vec3(0.6), chrome);
					metal = mix(metal, 0.9, chrome);
					rough = mix(rough, 0.2, chrome);
					name_at = 0.79;
					air_at = 0.35;
					fog_at = 0.52;
				}
				float hole = cover(grille);
				color = mix(color, vec3(0.01) + vec3(0.05) * bars, hole);
				rough = mix(rough, 0.5, hole);
				metal *= 1.0 - hole;
				float ring = abs(length(vec2(at.x, at.y - name_at) / vec2(1.35, 1.0)) - 0.03) - 0.006;
				float badge = cover(ring);
				color = mix(color, vec3(0.55), badge);
				metal = mix(metal, 0.9, badge);
				rough = mix(rough, 0.2, badge);
				// Air for the radiator, low in the bumper.
				float mouth = cover(slab(vec2(at.x, at.y - air_at), vec2(half_width * 0.52, 0.032), 0.02));
				color = mix(color, vec3(0.006), mouth);
				float fog = cover(slab(vec2(side - half_width * 0.68, at.y - fog_at), vec2(0.06, 0.032), 0.015)) * step(0.6, luck);
				color = mix(color, vec3(0.3), fog);
				rough = mix(rough, 0.12, fog);
			}
			// Swept up along the fender.
			face.y -= minivan ? 0.30 * (face.x - head.x) : 0.0;
			float lens = slab(face - head.xy, head.zw, style == 2 || minivan ? head.w * 0.9 : 0.02);
			float on = cover(lens);
			float core = exp(-dot((face - head.xy) / head.zw, (face - head.xy) / head.zw) * 1.6);
			// A bowl of mirror behind the glass, ribbed on the older ones.
			vec2 in_lamp = (face - head.xy) / head.w;
			float bowl = length(vec2(abs(in_lamp.x) - (head.z > head.w * 1.8 ? head.z / head.w * 0.5 : 0.0), in_lamp.y));
			float shine = mix(0.12, 0.62, smoothstep(1.05, 0.75, bowl)) * (0.45 + 0.55 * smoothstep(0.15, 0.6, bowl));
			shine += 0.7 * smoothstep(0.24, 0.14, bowl);
			shine *= 1.0 - 0.35 * bare * step(0.5, fract(face.x * 95.0));
			color = mix(color, vec3(0.008), cover(lens - 0.007));
			color = mix(color, vec3(0.92, 0.96, 1.0) * shine, on);
			rough = mix(rough, 0.08, on);
			metal = mix(metal, 0.55, on);
			broken = max(on, 0.0) * (1.0 - (at.x < 0.0 ? alive.x : alive.y));
			// Bright from ahead, dim from beside: the beam points forward.
			broken = max(on, 0.0) * (1.0 - (at.x < 0.0 ? alive.x : alive.y));
			glow += vec3(1.0, 0.86, 0.66) * on * lamps.x * (at.x < 0.0 ? alive.x : alive.y) * (0.35 + core * mix(1.0, 13.0, facing * facing * facing)) * mix(0.5, 1.0, night);
			float amber = cover(slab(face - vec2(head.x + head.z + 0.05, head.y), vec2(0.036, head.w), 0.015));
			color = mix(color, vec3(0.5, 0.16, 0.01), amber);
			glow += vec3(1.0, 0.32, 0.02) * amber * 4.0 * (at.x > 0.0 ? lamps.z * alive.y : lamps.w * alive.x);
			vec2 on_plate = vec2(-at.x, at.y - (bus ? 0.55 : (minivan ? 0.46 : 0.43)));
			float plate = cover(slab(on_plate, vec2(0.2, 0.062), 0.008));
			color = mix(color, plate_color(on_plate), plate);
			rough = mix(rough, 0.5, plate);
			metal *= 1.0 - plate;
		} else if (!cap && at.z > ends.y - 0.4 || cap) {
			float lens = cover(slab(face - tail.xy, tail.zw, 0.02));
			vec2 q = (face - tail.xy) / tail.zw;
			// Red, with the turn signal and the white of reverse in one end.
			float strip = tail.z > tail.w ? -q.x : -q.y;
			float third = minivan ? step(abs(q.y + 0.1), 0.24) : step(0.38, strip);
			float outer = step(0.0, tail.z > tail.w ? q.y : q.x);
			vec3 red = vec3(0.5, 0.012, 0.008);
			vec3 tint = mix(red, mix(vec3(0.5), vec3(0.5, 0.16, 0.01), outer), third);
			// Ribs in the plastic and the round of a bulb behind each part.
			float ribs = 0.75 + 0.25 * smoothstep(0.1, 0.4, abs(fract(at.y * 60.0) - 0.5));
			float bulb = 0.55 + 0.6 * exp(-dot(q - vec2(0.0, -0.1), q - vec2(0.0, -0.1)) * 2.2);
			color = mix(color, vec3(0.008), cover(slab(face - tail.xy, tail.zw + 0.007, 0.024)));
			color = mix(color, tint * ribs * bulb * 0.62, lens);
			rough = mix(rough, 0.1, lens);
			metal *= 1.0 - lens;
			float works = at.x < 0.0 ? alive.z : alive.w;
			broken = lens * (1.0 - works);
			glow += vec3(1.0, 0.03, 0.012) * lens * (1.0 - third) * (0.55 * lamps.x * night + 4.6 * lamps.y) * works;
			glow += vec3(1.0, 0.32, 0.02) * lens * third * outer * 4.0 * (at.x > 0.0 ? lamps.z : lamps.w) * works;
			float high = cover(slab(vec2(at.x, at.y - glass.z - 0.03), vec2(0.13, 0.012), 0.004));
			glow += vec3(1.0, 0.03, 0.012) * high * 4.0 * lamps.y * step(chance, 0.6) * (bus ? 0.0 : 1.0);
			vec2 on_plate = vec2(at.x, at.y - (bus ? 0.8 : (style == 3 || minivan ? 0.43 : 0.70)));
			float plate = cover(slab(on_plate, vec2(0.2, 0.062), 0.008));
			// Set into the lid.
			if (!bus && style != 3 && !minivan) {
				color *= 1.0 - 0.45 * cover(slab(on_plate, vec2(0.27, 0.085), 0.02));
			}
			color = mix(color, plate_color(on_plate), plate);
			rough = mix(rough, 0.5, plate);
			metal *= 1.0 - plate;
			// The exhaust, under the bumper on one side.
			if (!bus) {
				float pipe = length(vec2(at.x - half_width * 0.55, at.y - 0.27)) - 0.026;
				color = mix(color, vec3(0.25), cover(pipe));
				color = mix(color, vec3(0.004), cover(pipe + 0.008));
			}
			glow += vec3(1.0, 0.9, 0.75) * plate * 0.06 * lamps.x * night;
		}
		vec3 pane_color = vec3(0.008, 0.010, 0.012);
		color = mix(color, pane_color, windows);
		rough = mix(rough, 0.04, windows);
		metal *= 1.0 - windows;
		bend *= 1.0 - windows;
		glow = mix(glow, behind_glass * (bus ? 0.62 : 0.0) * mix(0.12, 1.0, night), windows);
		// By day one sees through; dark film is the fashion.
		float clear = smoothstep(30.0, 20.0, away);
		if (!bus && windows > 0.0 && clear > 0.0) {
			float film = mark.x > 1.0 && at.z < 0.5 * (cabin.y + cabin.z) ? 0.8 : (luck < 0.4 ? 0.7 : (luck < 0.75 ? 0.4 : 0.14));
			vec3 inside = cabin_view(at, normalize(at - eye));
			glow += inside * film * windows * clear * mix(0.62, 0.02, night);
		}
		// Road dirt climbs up the sides.
		float dirt = (1.0 - smoothstep(0.2, 0.75, at.y)) * (0.25 + 0.45 * chance) * (1.0 - windows);
		color = mix(color, vec3(0.045, 0.04, 0.034), dirt * 0.7);
		rough = mix(rough, 0.75, dirt * (1.0 - 0.6 * wet));
		color = mix(color, vec3(0.02), broken * 0.85);
		rough = mix(rough, 0.7, broken);
		if (hurt > 0.02) {
			// Paint scraped off in streaks along the car, more on the edges.
			vec2 grain = (side > half_width * 0.6 && !cap ? at.zy : at.xy) + chance * 9.0;
			float where = cloud(grain * vec2(3.1, 4.3));
			float streak = cloud(grain * vec2(6.0, 62.0)) * 0.6 + cloud(grain * vec2(31.0, 47.0)) * 0.4;
			float gone = smoothstep(0.05, 0.16, hurt * 0.66 - 0.42 * where - 0.45 * streak + 0.1);
			gone *= (1.0 - windows) * (1.0 - trim);
			color = mix(color, vec3(0.2, 0.195, 0.19), gone * 0.65);
			rough = mix(rough, 0.45, gone);
			metal = mix(metal, 0.5, gone);
			color *= 1.0 - 0.35 * hurt * (1.0 - windows);
			// Folded sheet has flat faces.
			vec3 facet = normalize(cross(dFdx(VERTEX), dFdy(VERTEX)));
			facet *= dot(facet, VIEW) < 0.0 ? -1.0 : 1.0;
			NORMAL = normalize(mix(NORMAL, facet, min(hurt * 1.6, 0.9) * (1.0 - windows)));
		}
		// The windscreen crazes when the nose is gone, side glass with its door.
		float hit = max(hurt, at.z < 0.5 * (cabin.y + cabin.z) && mark.x > 1.0 ? nose * 0.9 : 0.0);
		if (!bus && windows > 0.0 && hit > 0.35) {
			vec2 pane = (mark.x > 1.0 || cap ? at.xy : at.zy) * vec2(21.0, 27.0);
			vec2 cell = floor(pane);
			float nearest = 9.0;
			float second = 9.0;
			for (int i = 0; i < 9; i++) {
				vec2 one = cell + vec2(float(i % 3) - 1.0, float(i / 3) - 1.0);
				float apart = length(one + vec2(hash(one), hash(one + 7.3)) - pane);
				second = apart < nearest ? nearest : min(second, apart);
				nearest = min(nearest, apart);
			}
			// Denser around one spot; from far apart it is only a haze.
			float spread = smoothstep(0.75, 0.2, cloud(pane * 0.13 + chance * 40.0) - hit * 0.35);
			float line = smoothstep(0.09, 0.0, second - nearest) * windows * spread * smoothstep(0.35, 0.6, hit);
			color = mix(color, vec3(0.34, 0.37, 0.39), line * 0.5 + 0.06 * spread * windows);
			rough = mix(rough, 0.5, line);
		}
	}
	if (bend != vec2(0.0)) {
		// Too thin to show from far apart.
		float crisp = smoothstep(45.0, 15.0, away);
		NORMAL = normalize(NORMAL + (up * bend.x + rearward * bend.y) * crisp);
	}
	AO = open_air;
	AO_LIGHT_AFFECT = 0.25;
	ALBEDO = color;
	ROUGHNESS = rough;
	METALLIC = metal;
	EMISSION = glow;
}
