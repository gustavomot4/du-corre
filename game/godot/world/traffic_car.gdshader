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
varying flat float part;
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

float ripple(vec3 p) {
	p = floor(p * 40.0 + 0.5);
	return fract(sin(dot(p, vec3(12.9898, 78.233, 37.719))) * 43758.5453) - 0.5;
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
	lamps = vec4(float(bits & 1), float((bits >> 1) & 1), float((bits >> 2) & 1), float((bits >> 3) & 1));
	mark = vec3(UV.x, UV2);
	at = VERTEX;
	way = NORMAL;
	vec3 to_eye = normalize(CAMERA_POSITION_WORLD - (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz);
	facing = max(-dot(to_eye, normalize(MODEL_MATRIX[2].xyz)), 0.0);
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

float cover(float d) {
	return clamp(0.5 - d / max(fwidth(d), 1e-4), 0.0, 1.0);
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

	if (part > 0.5 && part < 0.7) {
		float r = length(at.yz) / mark.x;
		float outer = step(0.5, abs(n.x));
		float rim = outer * cover(r - 0.67);
		float spokes = bus ? 8.0 : (chance > 0.5 ? 5.0 : 7.0);
		float angle = atan(at.y, at.z);
		float hole = smoothstep(0.05, 0.22, abs(fract(angle / 6.2832 * spokes) - 0.5) - 0.1);
		hole *= smoothstep(0.2, 0.3, r) * (1.0 - smoothstep(0.56, 0.62, r));
		color = mix(vec3(0.014), vec3(0.34, 0.35, 0.36) * (1.0 - 0.9 * hole), rim);
		rough = mix(0.88, 0.4, rim);
		metal = 0.5 * rim;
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
		// Older ones have bare bumpers, a sill and a strip along the doors.
		float bare = step(0.45, chance);
		float low = bus ? 0.62 : mix(0.30, 0.52, bare * max(ahead, behind));
		float trim = cover(at.y - low);
		if (!bus) {
			trim = max(trim, bare * is_side * cover(abs(at.y - 0.545) - 0.03) * cover(abs(at.z) - (-ends.x - 0.25)));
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
			float rubber = beside * cover(d - 0.022) * (1.0 - windows);
			// Windscreen and rear glass.
			float across = side - half_width * (style == 2 ? 0.78 : 0.655);
			if (mark.x > 1.0 || cap) {
				bool front = at.z < 0.5 * (cabin.y + cabin.z);
				vec2 high = front ? glass.xy : glass.zw;
				float slope = front ? max(cabin.x - at.z, at.z - cabin.y - 0.03) : max(cabin.z - 0.03 - at.z, at.z - cabin.w - 0.02);
				float pane = max(max(high.x - at.y, at.y - high.y), max(across, slope));
				windows = max(windows, cover(pane));
				rubber = max(rubber, cover(pane - 0.02) * (1.0 - windows));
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
			seams = body_side * cover(door - 0.004);
			float handle = min(slab(vec2(at.z - posts.x + 0.16, at.y - 0.80), vec2(0.075, 0.016), 0.01), slab(vec2(at.z - posts.y + 0.22, at.y - 0.80), vec2(0.075, 0.016), 0.01));
			trim = max(trim, body_side * cover(handle));
			float lid = abs(at.y - (at.z < 0.0 ? 0.63 : 0.60));
			seams = max(seams, max(ahead, behind) * cover(lid - 0.004) * step(side, half_width * 0.84));
			seams = max(seams, step(1.0, mark.x) * cover(abs(side - half_width * 0.78) - 0.004) * step(at.z, cabin.x) * step(ends.x + 0.1, at.z));
		}
		color = mix(color, plastic, trim);
		rough = mix(rough, 0.72, trim);
		color *= 1.0 - 0.8 * seams;
		color = mix(color, vec3(0.012), is_side * cover(to_wheel - arch.y - 0.018));

		// Grille, plate and lamps.
		vec2 face = vec2(side, at.y);
		if (!cap && at.z < ends.x + 0.45 || cap && at.z < 0.0) {
			float grille = slab(vec2(at.x, at.y - head.y), vec2(head.x - head.z - 0.03, head.w * 0.85), 0.012);
			if (!bus && style != 2) {
				float bars = 0.5 + 0.5 * smoothstep(0.2, 0.5, abs(fract(at.y * 34.0) - 0.5));
				color = mix(color, vec3(0.02) * bars, cover(grille));
			}
			float lens = slab(face - head.xy, head.zw, style == 2 ? head.w : 0.02);
			float on = cover(lens);
			float core = exp(-dot((face - head.xy) / head.zw, (face - head.xy) / head.zw) * 1.6);
			color = mix(color, vec3(0.42, 0.44, 0.46), on);
			rough = mix(rough, 0.12, on);
			metal = mix(metal, 0.7, on);
			// Bright from ahead, dim from beside: the beam points forward.
			broken = max(on, 0.0) * (1.0 - (at.x < 0.0 ? alive.x : alive.y));
			glow += vec3(1.0, 0.86, 0.66) * on * lamps.x * (at.x < 0.0 ? alive.x : alive.y) * (0.35 + core * mix(1.0, 13.0, facing * facing * facing)) * mix(0.5, 1.0, night);
			float amber = cover(slab(face - vec2(head.x + head.z + 0.05, head.y), vec2(0.036, head.w), 0.015));
			color = mix(color, vec3(0.5, 0.16, 0.01), amber);
			glow += vec3(1.0, 0.32, 0.02) * amber * 4.0 * (at.x > 0.0 ? lamps.z * alive.y : lamps.w * alive.x);
			float plate = cover(slab(vec2(at.x, at.y - (bus ? 0.55 : 0.42)), vec2(0.2, 0.062), 0.008));
			color = mix(color, vec3(0.36), plate);
		} else if (!cap && at.z > ends.y - 0.4 || cap) {
			float lens = cover(slab(face - tail.xy, tail.zw, 0.02));
			vec2 q = (face - tail.xy) / tail.zw;
			// Red, with the turn signal and the white of reverse in one end.
			float strip = tail.z > tail.w ? -q.x : -q.y;
			float third = step(0.38, strip);
			float outer = step(0.0, tail.z > tail.w ? q.y : q.x);
			vec3 red = vec3(0.5, 0.012, 0.008);
			vec3 tint = mix(red, mix(vec3(0.5), vec3(0.5, 0.16, 0.01), outer), third);
			color = mix(color, tint * (0.7 + 0.3 * step(0.5, fract(at.y * 60.0))), lens);
			rough = mix(rough, 0.2, lens);
			float works = at.x < 0.0 ? alive.z : alive.w;
			broken = lens * (1.0 - works);
			glow += vec3(1.0, 0.03, 0.012) * lens * (1.0 - third) * (0.55 * lamps.x * night + 4.6 * lamps.y) * works;
			glow += vec3(1.0, 0.32, 0.02) * lens * third * outer * 4.0 * (at.x > 0.0 ? lamps.z : lamps.w) * works;
			float high = cover(slab(vec2(at.x, at.y - glass.z - 0.03), vec2(0.13, 0.012), 0.004));
			glow += vec3(1.0, 0.03, 0.012) * high * 4.0 * lamps.y * step(chance, 0.6) * (bus ? 0.0 : 1.0);
			float plate = cover(slab(vec2(at.x, at.y - (bus ? 0.8 : (style == 3 ? 0.46 : 0.70))), vec2(0.2, 0.062), 0.008));
			color = mix(color, vec3(0.36), plate);
			glow += vec3(1.0, 0.9, 0.75) * plate * 0.06 * lamps.x * night;
		}
		vec3 pane_color = vec3(0.008, 0.010, 0.012);
		color = mix(color, pane_color, windows);
		rough = mix(rough, 0.06, windows);
		metal *= 1.0 - windows;
		glow = mix(glow, behind_glass * (bus ? 0.62 : 0.0) * night, windows);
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
			color = mix(color, vec3(0.2, 0.195, 0.19), gone * 0.8);
			rough = mix(rough, 0.45, gone);
			metal = mix(metal, 0.75, gone);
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
				float away = length(one + vec2(hash(one), hash(one + 7.3)) - pane);
				second = away < nearest ? nearest : min(second, away);
				nearest = min(nearest, away);
			}
			// Denser around one spot; from far away it is only a haze.
			float spread = smoothstep(0.75, 0.2, cloud(pane * 0.13 + chance * 40.0) - hit * 0.35);
			float line = smoothstep(0.09, 0.0, second - nearest) * windows * spread * smoothstep(0.35, 0.6, hit);
			color = mix(color, vec3(0.34, 0.37, 0.39), line * 0.5 + 0.06 * spread * windows);
			rough = mix(rough, 0.5, line);
		}
	}
	ALBEDO = color;
	ROUGHNESS = rough;
	METALLIC = metal;
	EMISSION = glow;
}
