// Walls of the generated buildings. UV is metres along the wall and above the
// street; COLOR carries data written by tools/osm-import: r = seed of the
// building, g = kind, b = floors, a = width of a shop front in sixteenths of a
// metre (each front starts at a multiple of 200 m along UV.x), 0 elsewhere.
// Painted concrete keeps its colour in r; a gallery has the height of its foot
// and its own in b and a, in eighths of a metre. Windows, frames, shops and lights inside come from that, so no two buildings
// look the same.
shader_type spatial;

#include "res://world/paint.gdshaderinc"

const int HOUSE = 0;
const int SHOP = 1;
const int APARTMENTS = 2;
const int OFFICE = 3;
const int PUBLIC = 4;
const int INDUSTRIAL = 5;
const int PAINTED = 6;
const int GALLERY = 7;
const float GROUND_FLOOR = 4.0;

/// 0 by day, 1 at night: how many lights are on inside.
uniform float night = 1.0;
uniform float wetness = 0.0;
uniform float window_power = 1.0;
uniform sampler2D lamp_map : filter_linear, repeat_disable, hint_default_black;
uniform vec4 lamp_area = vec4(0.0, 0.0, 1.0, 1.0);
uniform vec3 led_color : source_color = vec3(0.86, 0.93, 1.0);
uniform vec3 sodium_color : source_color = vec3(1.0, 0.69, 0.35);
uniform float lamp_power = 0.0;
uniform vec2 lamp_fade = vec2(40.0, 62.0);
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

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(
		mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
		mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x),
		f.y
	);
}

// 1 inside the box, smooth over a pixel.
float box(vec2 p, vec2 low, vec2 high, vec2 aa) {
	vec2 a = smoothstep(low - aa, low + aa, p) * (1.0 - smoothstep(high - aa, high + aa, p));
	return a.x * a.y;
}

vec3 plaster(float seed, int kind) {
	// Paulistano plaster and tile: greys, creams, a few washed-out colours.
	vec3 tones[8] = {
		vec3(0.42, 0.40, 0.37), vec3(0.50, 0.46, 0.38), vec3(0.30, 0.31, 0.33), vec3(0.55, 0.53, 0.49),
		vec3(0.40, 0.31, 0.24), vec3(0.34, 0.37, 0.36), vec3(0.47, 0.38, 0.30), vec3(0.24, 0.24, 0.25)
	};
	vec3 tone = tones[int(seed * 7.99)];
	if (kind == HOUSE) {
		tone = mix(tone, vec3(0.58, 0.50, 0.40), 0.35);
	}
	return tone * tone * 1.5;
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

// Shelves, tubes and a tiled floor behind a shop window 5 m deep.
vec3 shop_light(vec3 ray, vec3 out_world, vec3 p, vec3 size, float luck) {
	vec3 r = vec3(dot(ray, cross(vec3(0.0, 1.0, 0.0), out_world)), ray.y, max(dot(ray, -out_world), 0.05));
	vec3 room = mix(p, size - p, step(vec3(0.0), r)) / max(abs(r), vec3(0.001));
	float reach = min(min(room.x, room.y), room.z);
	vec3 hit = p + r * reach;
	float depth = 1.0 - 0.3 * hit.z / size.z;
	if (reach == room.y) {
		if (r.y > 0.0) {
			return vec3(0.7 * depth + 2.4 * step(abs(fract(hit.x / 1.8) - 0.5), 0.05) * step(fract(hit.z / 1.7), 0.75));
		}
		return vec3(mix(0.34, 0.5, step(0.5, fract((floor(hit.x / 0.5) + floor(hit.z / 0.5)) * 0.5)))) * depth;
	}
	// Goods on the walls, in rows, with a clear band above.
	vec2 q = reach == room.z ? hit.xy : hit.zy;
	vec2 item = vec2(q.x / 0.22, q.y / 0.42);
	float tone = hash(floor(item) + luck * 13.0);
	vec3 goods = 0.34 + 0.24 * cos(6.283 * (tone * 1.7 + luck + vec3(0.0, 0.25, 0.55)));
	goods *= 0.5 + 0.8 * hash(floor(item) + luck * 29.0);
	goods *= step(0.12, fract(item.x)) * step(fract(item.y), 0.35 + 0.5 * hash(floor(item) + 3.0));
	goods = mix(vec3(0.22, 0.19, 0.16), goods, step(0.08, fract(item.y)));
	vec3 bare = vec3(0.62);
	return mix(goods, bare, max(step(2.0, q.y), step(0.72, luck))) * depth;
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

// One of the 28 names, centred in a front `width` metres wide. Cells are 6 m
// by 0.75 m and shrink to fit.
vec2 sign_ink(vec2 p, float width, float luck, vec2 dx, vec2 dy) {
	float scale = min(1.0, (width - 0.5) / 6.0);
	vec2 q = vec2((p.x - width * 0.5) / (6.0 * scale) + 0.5, 0.5 - p.y / (0.75 * scale));
	if (q.x < 0.0 || q.x > 1.0 || q.y < 0.0 || q.y > 1.0) {
		return vec2(0.0);
	}
	float index = floor(luck * 27.99);
	vec2 cell = vec2(mod(index, 2.0), floor(index / 2.0));
	vec2 per_metre = vec2(0.5, -0.0625) / (vec2(6.0, 0.75) * scale);
	return textureGrad(sign_map, (cell + q) * vec2(0.5, 0.0625), dx * per_metre, dy * per_metre).rg;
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
	vec2 per_metre = vec2(0.125, -0.125) / 1.7;
	return textureGrad(sign_map, vec2((index + q.x) * 0.125, 0.875 + (1.0 - q.y) * 0.125), dx * per_metre, dy * per_metre).r;
}

void fragment() {
	float seed = floor(data.r * 255.0 + 0.5);
	int kind = int(data.g * 255.0 + 0.5);
	float floors = max(data.b * 255.0, 1.0);
	float s1 = hash(vec2(seed, 1.7));
	float s2 = hash(vec2(seed, 9.1));
	float s3 = hash(vec2(seed, 23.9));
	vec2 aa = fwidth(UV) * 0.7 + 0.0005;
	float distance_m = length(VERTEX);

	vec3 wall = plaster(s1, kind);
	// Years of rain running down from every ledge.
	float stain = noise(vec2(UV.x * 1.3 + seed, UV.y * 0.18)) * 0.6 + noise(UV * 0.35 + seed) * 0.4;
	wall *= 0.68 + 0.5 * stain;
	vec2 dx = dFdx(UV);
	vec2 dy = dFdy(UV);
	vec3 spray = s2 > 0.3 ? vec3(0.012) : vec3(0.30, 0.30, 0.32);
	float shine = 0.85;
	float metal = 0.0;
	vec3 glow = vec3(0.0);

	bool shop = data.a > 0.0 && UV.y < GROUND_FLOOR;
	if (shop) {
		// A row of fronts: glass, a sign above it, or a shutter already down.
		// Each front is its own quad, starting at a multiple of 200 m along u.
		float width = data.a * 255.0 / 16.0;
		float index = -floor(UV.x / 200.0);
		vec2 p = vec2(clamp(width + UV.x + (index - 1.0) * 200.0, 0.0, width), UV.y);
		float luck = hash(vec2(index, seed));
		float open = step(luck, mix(0.95, 0.5, night));
		float glass = box(p, vec2(0.25, 0.35), vec2(width - 0.25, 2.75), aa);
		float sign_area = box(p, vec2(0.2, 2.95), vec2(width - 0.2, 3.7), aa);
		vec3 brand = 0.5 + 0.5 * cos(6.283 * (hash(vec2(index, seed + 5.0)) + vec3(0.0, 0.33, 0.67)));
		brand = mix(vec3(dot(brand, vec3(0.33))), brand, 0.75);
		vec3 inside = mix(vec3(1.0, 0.82, 0.58), vec3(0.86, 0.94, 1.0), step(0.5, hash(vec2(index, seed + 2.0))));
		vec3 view = vec3(0.45);
		if (open > 0.5 && glass > 0.0) {
			view = shop_light(normalize(at - CAMERA_POSITION_WORLD), normalize(out_dir), vec3(p, 0.0), vec3(width, 3.1, 5.0), luck);
		}
		// Glass panes with posts, one of them the door.
		float panes = max(3.0, floor(width / 1.3));
		float posts = 1.0 - smoothstep(0.02, 0.035 + aa.x, abs(fract(p.x / width * panes + 0.5) - 0.5) * width / panes);
		posts = max(posts, 1.0 - smoothstep(0.02, 0.035 + aa.y, abs(p.y - 2.25)));
		float shutter = 0.75 + 0.25 * step(0.5, fract(p.y / 0.11));
		vec3 closed = vec3(0.14, 0.145, 0.15) * mix(shutter, 0.88, smoothstep(12.0, 40.0, distance_m));
		closed = mix(closed, spray, 0.9 * tag_ink(UV, seed, 0.45, dx, dy));
		wall = mix(wall, mix(closed, mix(vec3(0.02), vec3(0.09), posts), open), glass);
		shine = mix(shine, mix(0.55, 0.12, open), glass);
		glow += inside * view * glass * open * (1.0 - posts) * mix(0.15, 1.5, night);
		// Either a light box with dark letters or lit letters on a dark board.
		vec2 ink = sign_ink(p - vec2(0.0, 3.325), width, hash(vec2(index, seed + 31.0)), dx, dy);
		float boxed = step(0.45, hash(vec2(index, seed + 41.0)));
		float pale = step(0.6, hash(vec2(index, seed + 43.0)));
		vec3 board = mix(brand * 0.10, mix(brand * 0.65, vec3(0.75, 0.72, 0.64), pale), boxed);
		vec3 letter = mix(mix(brand, vec3(1.0), 0.45), mix(vec3(0.92), brand * 0.12, pale), boxed);
		float marks = max(ink.r, ink.g * 0.8);
		wall = mix(wall, mix(board, letter, marks) * 0.6, sign_area);
		float bright = open * night * sign_area;
		glow += mix(board * boxed * 0.85, letter * mix(2.2, 0.95, boxed), marks) * bright;
	} else if (kind == PAINTED) {
		wall = paint(data.r) * (0.80 + 0.28 * stain);
		// The joints of the formwork show through the paint.
		float close = 1.0 - smoothstep(14.0, 45.0, distance_m);
		wall *= 1.0 - 0.22 * close * step(fract(UV.y / 1.22), 0.012) - 0.10 * close * step(fract(UV.x / 0.31), 0.05);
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
		vec3 concrete = vec3(0.30, 0.29, 0.27) * (0.72 + 0.42 * stain);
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
	} else if (kind == INDUSTRIAL || floors < 1.5 && kind != HOUSE) {
		// A blind wall: a painted band at the bottom, patches where the plaster
		// was redone, and whoever passed by with a spray can.
		wall *= 0.9 + 0.2 * step(0.5, noise(floor(UV / vec2(2.6, 1.9)) * 7.3 + seed));
		wall *= mix(vec3(1.0), mix(vec3(0.42, 0.45, 0.5), vec3(0.55, 0.36, 0.28), step(0.5, s2)), (1.0 - smoothstep(1.1, 1.1 + aa.y, UV.y)) * step(0.35, s3));
		wall = mix(wall, spray, 0.85 * tag_ink(UV, seed, 0.28, dx, dy));
	} else {
		float storey = kind == HOUSE ? 2.9 : 3.1;
		float base = kind == HOUSE ? 0.0 : (floors > 3.5 ? GROUND_FLOOR : 0.0);
		float level = floor((UV.y - base) / storey);
		float bay = kind == OFFICE ? mix(1.3, 2.6, s2) : mix(2.4, 4.2, s2);
		float column = floor(UV.x / bay);
		vec2 p = vec2(fract(UV.x / bay) * bay, UV.y - base - level * storey);
		bool curtain = kind == OFFICE && s3 > 0.45;
		vec2 low = vec2(bay * mix(0.14, 0.26, s3), 0.95);
		vec2 high = vec2(bay - low.x, 2.35);
		if (curtain) {
			low = vec2(0.04, 0.55);
			high = vec2(bay - 0.04, storey - 0.05);
		} else if (kind == APARTMENTS && s3 > 0.5 && mod(column, 2.0) < 0.5) {
			// Balcony doors on every other bay.
			low = vec2(bay * 0.08, 0.08);
			high = vec2(bay * 0.92, 2.4);
		}
		float usable = step(0.0, UV.y - base) * step(level + 0.5, floors);
		float window = box(p, low, high, aa) * usable;
		// Far away single windows are smaller than a pixel: use their average.
		float blur = smoothstep(0.25, 0.9, max(aa.x / bay, aa.y / storey) * 2.0);
		float cover = (high.x - low.x) * (high.y - low.y) / (bay * storey) * usable;
		float frame = window * (1.0 - box(p, low + 0.05, high - 0.05, aa));
		frame = max(frame, window * (1.0 - smoothstep(0.02, 0.035, abs(p.x - bay * 0.5))));

		vec2 room = vec2(column, level);
		float room_width = bay;
		float room_x = p.x;
		float lit_share = 0.36;
		if (kind == OFFICE) {
			// Offices light up by the floor: cleaning crews and late shifts.
			room.x = floor(column / 5.0);
			room_width = bay * 5.0;
			room_x = UV.x - room.x * room_width;
			lit_share = hash(vec2(level, seed + 3.0)) < 0.35 ? 0.75 : 0.10;
		}
		float luck = hash(room + seed * 1.37);
		float lit = step(luck, lit_share) * night;
		float warm = hash(room + seed * 2.11 + 4.0);
		vec3 lamp = kind == OFFICE ? vec3(0.80, 0.92, 1.0) : mix(vec3(1.0, 0.62, 0.30), vec3(1.0, 0.86, 0.66), warm);
		if (kind == APARTMENTS && warm > 0.9) {
			lamp = vec3(0.40, 0.58, 1.0); // Someone watching TV.
		}
		float strength = mix(0.35, 1.0, hash(room + 11.0 + seed));
		float inside = 0.45;
		if (lit > 0.0 && blur < 1.0) {
			vec3 ray = normalize(at - CAMERA_POSITION_WORLD);
			inside = room_light(ray, normalize(out_dir), vec3(room_x, p.y, 0.0), vec3(room_width, storey, 3.8 + 2.0 * warm), kind == OFFICE, luck * 60.0);
			// Blinds and curtains, each household its own.
			float drawn = hash(vec2(column, level) + seed * 0.7);
			float side = abs(p.x / bay - 0.5);
			float edge = 0.13 + 0.3 * fract(drawn * 7.0);
			float cloth = kind == OFFICE ? 0.0 : smoothstep(edge, edge + 0.02, side);
			cloth = max(cloth, step(drawn, 0.22));
			inside = mix(inside, 0.34 + 0.1 * sin(p.x * 46.0 + drawn * 20.0), cloth);
			float blind = step(high.y - (high.y - low.y) * fract(drawn * 3.7) * 0.8, p.y) * step(0.55, fract(drawn * 5.3));
			inside = mix(inside, 0.30 + 0.07 * sin(p.y * 125.0), blind * (1.0 - cloth));
		}
		strength *= inside;

		vec3 pane = curtain ? vec3(0.03, 0.045, 0.055) : vec3(0.035, 0.04, 0.045);
		vec3 framed = mix(wall, mix(pane, vec3(0.16), frame), window);
		wall = mix(framed, mix(wall, pane, cover), blur);
		shine = mix(mix(shine, 0.1, window * (1.0 - frame)), mix(shine, 0.3, cover), blur);
		glow += lamp * mix(window * (1.0 - frame) * lit * strength, vec3(cover * lit_share * 0.3 * night).x, blur * 0.8) * 1.5;
		// Slab edges and the shadow under them.
		float ledge = 1.0 - smoothstep(0.10, 0.12 + aa.y, p.y);
		wall *= mix(1.0, curtain ? 0.6 : 1.18, ledge * usable * (1.0 - blur));
	}

	ALBEDO = wall * mix(1.0, 0.8, wetness);
	ROUGHNESS = shine;
	METALLIC = metal;
	EMISSION = glow * window_power;

	if (lamp_power > 0.0) {
		// Street light climbs the wall and dies out above the lamps.
		vec2 probe = at.xz + normalize(out_dir.xz + vec2(0.0001)) * 2.5;
		vec2 light = texture(lamp_map, (probe - lamp_area.xy) / lamp_area.zw).rg;
		float reach = exp(-max(UV.y - 5.0, 0.0) * 0.16) * 0.8 * smoothstep(lamp_fade.x, lamp_fade.y, distance_m);
		// What the street itself throws back up, which no real light does here.
		reach += 0.16 * exp(-UV.y * 0.035);
		vec3 lamps = led_color * light.r + sodium_color * light.g;
		EMISSION += ALBEDO * lamps * lamp_power * reach;
	}
}
