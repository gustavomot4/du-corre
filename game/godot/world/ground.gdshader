// Streets, sidewalks, lots, grass and water of the generated map. Grain, dirt and
// water are drawn from the world position, so blocks join without seams. What
// follows the street comes from tools/osm-import/src/paving.rs: UV is metres
// along the street and across it (from the axis on the road, from the kerb
// beside it) and COLOR has r = seed, g = lanes or pavement, b = distance to the
// next corner in 25.5 m, a = half of the road in 1/8 m or the sidewalk's width in
// 1/16 m. With a = 0 there is no street to follow. `lamp_map` holds
// the light of every street lamp of the city on the ground (r = white LED,
// g = sodium); near the camera real lights take over.
// Stones, cracks and cement come from grain.gdshaderinc, and what is drawn here in
// metres of height is lit as relief too. The lamp reflections come from
// art/lab/wet.gdshader.
shader_type spatial;

#include "res://world/grain.gdshaderinc"
#include "res://shared/graphics/floor_mirror.gdshaderinc"

const int ASPHALT = 0;
const int COBBLE = 1;
const int SIDEWALK = 2;
const int KERB = 3;
const int LOT = 4;
const int GRASS = 5;
const int WATER = 6;
const int MARKING = 7;
const int CONCRETE = 8;

uniform int kind = 0;
uniform vec3 tint : source_color = vec3(0.09, 0.092, 0.097);
uniform float rough = 0.88;
/// 0 dry, 1 soaked: darker, smoother and with puddles.
uniform float wetness = 0.0;
/// How hard it rains now, 0..1: every drop leaves a ring in the water.
uniform float drops = 0.0;
/// 1 when the screen itself is mirrored: standing water can be as smooth as it is.
uniform float mirrors = 0.0;
/// The street seen from below its plane (street_mirror.gd), and whether there is one.
uniform sampler2D mirror_map : filter_linear, repeat_disable, hint_default_black;
uniform float mirror_on = 0.0;
/// xyz = up from the road under the car, w = how high the plane is.
uniform vec4 mirror_plane = vec4(0.0, 1.0, 0.0, 0.0);
#include "res://world/lamp_map.gdshaderinc"
uniform vec3 led_color : source_color = vec3(0.86, 0.93, 1.0);
uniform vec3 sodium_color : source_color = vec3(1.0, 0.69, 0.35);
uniform float lamp_power = 0.0;
/// Where the real lights hand over to the lamp map, m from the camera.
uniform vec2 lamp_fade = vec2(40.0, 62.0);
/// Street lamps mirrored in the water film: position and share, colour.
uniform vec4 glint_at[24];
uniform vec3 glint_color[24];
uniform int glint_count = 0;
/// The player's low beam on the road, which real lights graze and barely show:
/// where the lamps are (w = power) and x, z ahead (y = how fast it dies, w = how
/// far it gets, m). `beam_free` is how far ahead it is clear, m, from the left to
/// the right: FAN and FAN_SIDE as in car_beams.gd.
const int FAN = 24;
const float FAN_SIDE = 0.62;
uniform vec4 beam_at = vec4(0.0);
uniform vec4 beam_way = vec4(0.0, 0.055, -1.0, 40.0);
uniform float beam_free[FAN];
uniform vec3 beam_color = vec3(1.0, 0.93, 0.82);

varying vec3 at;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	if (mirror_on > 0.0 && (CAMERA_VISIBLE_LAYERS & FLOOR_LAYER) == 0u) {
		// The mirror looks through the ground.
		VERTEX = vec3(0.0);
	}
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

// How much of a pixel a soft edge covers: 1 inside, 0 beyond `d`.
float within(float d, float edge, float pixel) {
	return 1.0 - smoothstep(edge - pixel, edge + pixel, d);
}

float layers(vec2 p) {
	return noise(p) * 0.55 + noise(p * 2.7 + 17.0) * 0.3 + noise(p * 7.3 + 5.0) * 0.15;
}

vec2 shift(vec2 cell) {
	return vec2(hash(cell), hash(cell + vec2(4.7, 19.3)));
}

// How the rings of the drops lean the surface of the water: three grids of cells, and in
// each cell one drop after another, never in the same place.
vec2 rings(vec2 p, float pixel) {
	vec2 lean = vec2(0.0);
	for (int layer = 0; layer < 3; layer++) {
		float size = 0.30 + 0.17 * float(layer);
		vec2 q = p / size + float(layer) * 13.7;
		vec2 cell = floor(q);
		float every_s = 0.75 + 0.5 * hash(cell + 3.0);
		float beat = TIME / every_s + hash(cell + 17.0 * float(layer));
		float drop = mod(floor(beat), 997.0);
		float age = fract(beat);
		vec2 middle = 0.32 + 0.36 * vec2(hash(cell + drop), hash(cell + drop + 41.0));
		vec2 d = (fract(q) - middle) * size;
		float r = length(d);
		float front = r - age * 0.13;
		float wave = exp(-front * front / 0.000121) * (1.0 - age) * (1.0 - age);
		lean += d / max(r, 0.002) * wave * cos(front * 320.0);
	}
	return lean * (1.0 - smoothstep(0.006, 0.03, pixel));
}

// A line of the given width on every multiple of `step_m`, without shimmer.
float grid_lines(vec2 p, vec2 step_m, float width) {
	vec2 d = abs(fract(p / step_m - 0.5) - 0.5) * step_m;
	vec2 aa = fwidth(p) + 0.0001;
	vec2 line = 1.0 - smoothstep(vec2(width) - aa, vec2(width) + aa, d);
	line *= clamp(vec2(width * 3.0) / aa, 0.0, 1.0);
	return max(line.x, line.y);
}

// Tar over a joint or a crack: a wavering line that comes and goes.
float seam(float d, float along, float width, float seed, float pixel) {
	float wave = (noise(vec2(along * 0.9, seed)) - 0.5) * 0.16 + (noise(vec2(along * 4.0, seed + 5.0)) - 0.5) * 0.05;
	float there = smoothstep(0.35, 0.5, noise(vec2(along * 0.11, seed + 9.0)));
	return within(abs(d + wave), width, pixel) * there * clamp(width * 2.5 / pixel, 0.0, 1.0);
}

// Cracked in small pieces: distance to the edge of the nearest cell of a jittered
// grid.
float cracks(vec2 p) {
	vec2 cell = floor(p);
	vec2 f = fract(p);
	float first = 9.0;
	float second = 9.0;
	for (int j = -1; j <= 1; j++) {
		for (int i = -1; i <= 1; i++) {
			vec2 g = vec2(float(i), float(j));
			vec2 q = g + shift(cell + g) - f;
			float d = dot(q, q);
			if (d < first) {
				second = first;
				first = d;
			} else {
				second = min(second, d);
			}
		}
	}
	return sqrt(second) - sqrt(first);
}

/// What the years did to a point of the road.
struct Road {
	/// Factors for the colour and the roughness.
	float tone;
	float rough;
	/// How much of it is iron, or asphalt younger than the rest.
	float iron;
	float fresh;
	/// How worn by tyres, and how broken by water.
	float worn;
	float broken;
	float height;
};

// The road as decades of traffic and repairs left it. `st` is along and across, and
// `stones` the slope of those on top.
Road worn_road(vec2 st, vec4 data, vec2 world, vec2 stones, float pixel, float range) {
	float seed = floor(data.r * 255.0 + 0.5);
	float code = floor(data.g * 255.0 + 0.5);
	// 16 is an expressway: no pipes below it, and repaved from edge to edge.
	float express = mod(floor(code / 16.0), 2.0);
	float lanes = max(mod(code, 16.0), 1.0);
	float half_width = data.a * 255.0 / 8.0;
	float open = smoothstep(0.0, 4.0, data.b * 25.5);
	float old = hash(vec2(seed, 3.1)) * (1.0 - 0.65 * express);
	float near = 1.0 - smoothstep(30.0, 90.0, range);
	float lane = 2.0 * half_width / lanes;
	float across = (st.y + half_width) / lane;
	float x = (fract(across) - 0.5) * lane;
	Road road;
	road.tone = mix(1.16, 0.92, old);
	road.rough = 1.0;
	road.iron = 0.0;
	road.fresh = 0.0;
	road.height = 0.0;
	// Two tracks polished by tyres and a band of oil between them.
	float track = exp(-pow((abs(x) - 0.76) / 0.26, 2.0));
	float oil = exp(-pow(x / 0.30, 2.0)) * (0.6 + 0.8 * noise(vec2(st.x * 0.3, seed)));
	road.tone *= 1.0 - open * (0.13 * track + 0.15 * oil);
	road.rough -= 0.10 * track * open;
	road.worn = mix(0.30, 0.75, old) + 0.35 * track * open;
	// The utilities dug a trench along the street, and one to each house.
	float line = floor(st.x / 46.0);
	float luck = hash(vec2(line, seed + 21.0));
	if (luck < 0.45 && express < 0.5) {
		float middle = (hash(vec2(line, seed + 22.0)) - 0.5) * 1.5 * half_width;
		float ends = abs(fract(st.x / 46.0) - 0.5) * 46.0;
		float length_m = 8.0 + 14.0 * hash(vec2(line, seed + 23.0));
		float width = 0.32 + 0.2 * hash(vec2(line, seed + 24.0));
		float d = max(abs(st.y - middle) - width, ends - length_m);
		float inside = within(d, 0.0, pixel) * open;
		float rim = within(abs(d), 0.035, pixel) * open * near;
		road.tone *= mix(1.0, luck < 0.25 ? 0.70 : 1.22, inside) * (1.0 - 0.45 * rim);
		road.fresh = max(road.fresh, inside * step(luck, 0.25));
		// It settled, and the tar of its rim did not.
		road.height -= 0.007 * inside;
	}
	float house = floor(st.x / 13.0);
	float cut = hash(vec2(house, seed + 31.0));
	if (cut < 0.38 && express < 0.5) {
		float place = (0.2 + 0.6 * hash(vec2(house, seed + 32.0))) * 13.0;
		float side = cut < 0.19 ? 1.0 : -1.0;
		float reach = half_width * (0.25 + 0.9 * hash(vec2(house, seed + 33.0)));
		float d = max(abs(fract(st.x / 13.0) * 13.0 - place) - 0.34, side * st.y < 0.0 ? reach : half_width - abs(st.y) - reach);
		float inside = within(d, 0.0, pixel) * open;
		float rim = within(abs(d), 0.03, pixel) * open * near;
		road.tone *= mix(1.0, 0.72, inside) * (1.0 - 0.4 * rim);
		road.fresh = max(road.fresh, inside);
		road.height -= 0.008 * inside;
	}
	// Holes filled one by one, square to the traffic.
	vec2 slot = vec2(floor(st.x / 7.0), floor(across));
	float patched = hash(slot + seed * 1.3);
	if (patched < mix(0.10, 0.34, old) - 0.12 * express) {
		vec2 size = vec2(0.5 + 1.3 * hash(slot + seed + 41.0), 0.3 + 0.75 * hash(slot + seed + 42.0));
		vec2 q = vec2((fract(st.x / 7.0) - 0.5) * 7.0 + (hash(slot + seed + 43.0) - 0.5) * 2.5, x + (hash(slot + seed + 44.0) - 0.5) * 0.9);
		q += (vec2(noise(world * 3.0), noise(world * 3.0 + 9.0)) - 0.5) * 0.14 + (vec2(noise(world * 17.0), noise(world * 17.0 + 9.0)) - 0.5) * 0.03;
		float d = max(abs(q.x) - size.x, abs(q.y) - size.y);
		bool dark = hash(slot + seed + 45.0) < 0.75;
		float inside = within(d, 0.0, pixel + 0.008);
		road.tone *= mix(1.0, dark ? 0.62 : 1.18, inside) * (1.0 - 0.3 * within(abs(d), 0.05, pixel) * near);
		road.fresh = max(road.fresh, dark ? inside : 0.0);
		// Tipped from a shovel and never quite level.
		road.height += inside * (0.010 + 0.012 * (noise(world * 2.6 + seed) - 0.5));
	}
	// Where water got in, the wheels broke the road into small pieces.
	float tired = smoothstep(0.66 + 0.10 * express, 0.80 + 0.10 * express, noise(st * vec2(0.16, 0.6) + seed) * 0.86 + 0.14 * noise(st * 2.3 + 40.0) + 0.06 * track);
	road.broken = tired * smoothstep(0.2, 0.7, old) * (1.0 - road.fresh);
	road.height -= 0.010 * road.broken;
	if (near > 0.0) {
		// Old roads split into slabs of a few metres, and only in places. Some of
		// the cracks were filled with tar, in snakes.
		float there = smoothstep(0.50 + 0.12 * express, 0.62 + 0.12 * express, noise(world * 0.13 + seed) + 0.10 * (old - 0.5)) * (1.0 - road.fresh);
		if (there > 0.0 && pixel < 0.09) {
			// The stones turn them aside.
			vec2 way = (world + stones * 0.02) / grain_size(GRAIN_SPLITS) + seed;
			vec3 split = textureLod(grain_map, vec3(way, float(GRAIN_SPLITS)), 0.0).rgb;
			// Between two texels the line itself is never read.
			float d = max(split.r * SPLIT_REACH - 0.003, 0.0);
			float sealed = step(0.64, noise(world * 0.07 + seed + 50.0));
			// Open to a finger here and closed to a hair there.
			float width = mix(0.002 + 0.020 * split.g * split.g, 0.013 + 0.022 * split.b, sealed);
			float line_at = within(d, width, pixel) * clamp(width * 2.5 / pixel, 0.0, 1.0) * there * near;
			float dirt = exp(-d / 0.05) * there * near * (1.0 - sealed);
			road.tone *= (1.0 - mix(0.62, 0.60, sealed) * line_at) * (1.0 - 0.16 * dirt);
			road.rough *= 1.0 - 0.45 * sealed * line_at;
			road.fresh = max(road.fresh, sealed * line_at);
		}
		// Joints between the passes of the paver, sealed with tar.
		// With its sign, or the wave draws the seam twice.
		float joint = x - 0.5 * lane * sign(x);
		float tar = seam(joint, st.x, 0.018, seed + floor(across + 0.5) * 7.0, pixel) * open;
		float tile = floor(st.x / 9.0);
		float bent = (hash(vec2(tile, seed + 51.0)) - 0.5) * 6.0;
		float d = (fract(st.x / 9.0) - 0.5) * 9.0 + bent + 0.12 * st.y;
		tar = max(tar, seam(d, st.y + tile * 40.0, 0.016, seed + 2.0, pixel)) * near;
		road.tone *= 1.0 - 0.45 * tar;
		road.rough *= 1.0 - 0.35 * tar;
		// Iron lids over the sewers and the telephone lines, on a pad of concrete.
		float stretch = floor(st.x / 27.0);
		float lid = hash(vec2(stretch, seed + 61.0));
		if (lid < 0.62 && express < 0.5) {
			float row = floor(hash(vec2(stretch, seed + 62.0)) * lanes);
			vec2 centre = vec2((0.2 + 0.6 * hash(vec2(stretch, seed + 63.0))) * 27.0, (row + 0.5) * lane - half_width + (lid - 0.3) * 1.2);
			vec2 q = vec2(fract(st.x / 27.0) * 27.0, st.y) - centre;
			float r = length(q);
			float pad = within(max(abs(q.x), abs(q.y)), 0.55, pixel);
			road.tone *= mix(1.0, lid < 0.2 ? 1.45 : 0.66, pad);
			road.fresh = max(road.fresh, pad);
			road.broken *= 1.0 - pad;
			float iron = within(r, 0.31, pixel);
			float bumps = step(0.5, fract((q.x + q.y) * 9.0)) * step(0.5, fract((q.x - q.y) * 9.0));
			float studs = mix(mix(0.75, 1.1, bumps), 0.85, smoothstep(0.004, 0.02, pixel));
			road.tone = mix(road.tone, 0.62 * studs, iron);
			road.rough = mix(road.rough, 0.62, iron);
			road.iron = iron;
			float gap = within(abs(r - 0.32), 0.018, pixel);
			road.tone *= 1.0 - 0.7 * gap;
			road.height = mix(road.height, 0.004 * bumps, iron) - 0.02 * gap - 0.012 * pad * (1.0 - iron);
		}
	}
	return road;
}

#include "res://world/track_looks.gdshaderinc"

// Which stretch of the sidewalk a point is on. Every owner paves in front of the
// own house: x = number of the stretch, y = metres from its start, z = its length.
vec3 frontage(float s, float seed) {
	const float EVERY = 11.0;
	float n = floor(s / EVERY);
	float start = (n + 0.7 * (hash(vec2(n, seed)) - 0.5)) * EVERY;
	float next = (n + 1.0 + 0.7 * (hash(vec2(n + 1.0, seed)) - 0.5)) * EVERY;
	if (s < start) {
		next = start;
		n -= 1.0;
		start = (n + 0.7 * (hash(vec2(n, seed)) - 0.5)) * EVERY;
	} else if (s >= next) {
		n += 1.0;
		start = next;
		next = (n + 1.0 + 0.7 * (hash(vec2(n + 1.0, seed)) - 0.5)) * EVERY;
	}
	return vec3(n, s - start, next - start);
}

// The black and white tile of the city's sidewalks, drawn for it in the sixties:
// interlocked shapes in steps and diagonals, two tiles tall.
float city_tile(vec2 p, float pixel) {
	vec2 q = p / 0.2;
	float band = floor(q.y / 2.0);
	float y = q.y - 2.0 * band;
	float x = mod(q.x + band * 3.0, 6.0);
	float left = max(0.0, 1.0 - y);
	float right_side = 3.0 + max(0.0, y - 1.0);
	float d = max(left - x, x - right_side);
	d = min(d, max(left + 6.0 - x, x - 6.0 - right_side));
	return mix(within(d, 0.0, pixel * 2.5), 0.5, smoothstep(0.10, 0.30, pixel));
}

// The colour of the fallen leaf nearest to a point.
vec3 fallen(vec2 p) {
	float tone = hash(floor(p / 0.11) + 5.0);
	return mix(vec3(0.115, 0.062, 0.024), vec3(0.21, 0.135, 0.045), tone) * (0.65 + 0.5 * hash(floor(p / 0.11)));
}

// Whether a fallen leaf covers it; `rare` goes from 0, everywhere, to 1.
float leaves_on(vec2 p, float rare, float pixel) {
	vec2 cell = floor(p / 0.11);
	vec2 q = fract(p / 0.11) - 0.28 - 0.44 * shift(cell);
	float turn = 6.283 * hash(cell + 9.0);
	q = mat2(vec2(cos(turn), sin(turn)), vec2(-sin(turn), cos(turn))) * q;
	float leaf = within(length(q * vec2(1.0, 1.9)), 0.16 + 0.17 * hash(cell + 3.0), pixel / 0.11);
	// They gather in some places.
	float here = 0.7 * hash(cell + 13.0) + 0.6 * noise(p * 0.55 + 27.0);
	return leaf * step(rare, here) * mix(1.0, 0.4, smoothstep(0.012, 0.05, pixel));
}

// Cubes of 10 cm in arcs of 1.4 m, one row of arcs inside the next: which one a
// point is on, and where on it.
vec2 p_fan(vec2 p) {
	const float WIDE = 1.4;
	float column = floor(p.x / WIDE);
	vec2 q = vec2(p.x - (column + 0.5) * WIDE, p.y + mod(column, 2.0) * WIDE * 0.35);
	// Every arc is the same circle, moved up by one stone.
	float rise = q.y - sqrt(max(1.0 - q.x * q.x, 0.0));
	return vec2(asin(clamp(q.x, -1.0, 1.0)) / 0.10 + column * 17.0 + 0.5 * mod(floor(rise / 0.10), 2.0), rise / 0.10);
}

#include "res://world/se_floor.gdshaderinc"
#include "res://world/college_floor.gdshaderinc"
#include "res://world/prado_floor.gdshaderinc"
#include "res://world/luz_floor.gdshaderinc"
#include "res://world/julio_floor.gdshaderinc"
#include "res://world/bento_floor.gdshaderinc"
#include "res://world/arena_floor.gdshaderinc"

// The pavement somebody chose for a stretch. rgb = colour, a = shine; its joints and
// the edges of its pieces go into `height`, m.
vec4 paving_of(int style, vec2 st, vec2 world, float luck, float pixel, inout float height) {
	float seen = 1.0 - smoothstep(0.02, 0.10, pixel);
	if (style == 0) {
		// Concrete cast in slabs.
		vec2 size = vec2(1.6, 1.25);
		float slab = hash(floor(st / size) + luck * 31.0);
		vec3 color = mix(vec3(0.255, 0.25, 0.235), vec3(0.335, 0.325, 0.30), luck);
		color *= 0.86 + 0.24 * slab;
		if (slab > 0.8 && seen > 0.0) {
			vec2 q = fract(st / size);
			float path = 0.2 + 0.5 * q.y + 0.2 * noise(world * 6.0);
			float crack = seen * within(abs(q.x - path) * size.x, 0.006, pixel);
			color *= 1.0 - 0.5 * crack;
			height -= 0.006 * crack;
		}
		// Roots and trucks lifted one corner of some of them.
		vec2 from = fract(st / size) - 0.5;
		height += 0.012 * (slab - 0.5) * (from.x + from.y) * seen;
		float joint = grid_lines(st, size, 0.011);
		height -= 0.008 * joint;
		return vec4(color * (1.0 - 0.5 * joint), 0.9);
	}
	if (style == 1) {
		// Plain cement, floated by hand and scored in squares.
		vec3 color = mix(vec3(0.215, 0.215, 0.21), vec3(0.285, 0.27, 0.245), luck);
		color *= 0.86 + 0.28 * noise(world * 1.7 + luck * 40.0);
		float score = grid_lines(st, vec2(0.5), 0.006);
		height -= 0.004 * score;
		return vec4(color * (1.0 - 0.3 * score), 0.92);
	}
	if (style == 2) {
		float black = city_tile(st, pixel);
		vec3 color = mix(vec3(0.40, 0.39, 0.355), vec3(0.07, 0.07, 0.075), black);
		color *= 0.88 + 0.24 * hash(floor(st / 0.2) + luck);
		float joint = seen * grid_lines(st, vec2(0.2), 0.003);
		height -= 0.003 * joint + 0.002 * black * seen;
		return vec4(color * (1.0 - 0.3 * joint), 0.78);
	}
	if (style == 3) {
		// Broken red and yellow tile, laid as it came.
		vec2 q = st / 0.13;
		float gap = pixel < 0.06 ? within(cracks(q), 0.09, pixel / 0.13) : 0.25;
		vec2 shard = floor(q + 0.3 * vec2(noise(q), noise(q + 7.0)));
		float tone = mix(hash(shard), 0.45, smoothstep(0.03, 0.08, pixel));
		vec3 color = mix(vec3(0.36, 0.105, 0.065), vec3(0.46, 0.20, 0.09), step(0.7, tone));
		color = mix(color, vec3(0.06), step(0.93, tone));
		height -= 0.004 * gap * seen;
		return vec4(mix(color * (0.8 + 0.4 * tone), vec3(0.34, 0.33, 0.31), gap), 0.72);
	}
	if (style == 4) {
		// Interlocking blocks of concrete, grey or red.
		vec2 q = st / vec2(0.2, 0.1);
		q.x += 0.5 * mod(floor(q.y), 2.0);
		vec3 color = luck < 0.5 ? vec3(0.32, 0.32, 0.31) : vec3(0.34, 0.165, 0.12);
		color *= 0.82 + 0.36 * mix(hash(floor(q)), 0.5, 1.0 - seen);
		vec2 edge = (0.5 - abs(fract(q) - 0.5)) * vec2(0.2, 0.1);
		float joint = within(min(edge.x, edge.y), 0.004, pixel);
		height -= 0.005 * joint * seen;
		return vec4(color * (1.0 - 0.45 * mix(0.1, joint, seen)), 0.86);
	}
	if (style == 5) {
		// Portuguese mosaic: small stones, white with dark waves.
		vec2 q = st / 0.055;
		q.x += 0.5 * mod(floor(q.y), 2.0) + 0.3 * hash(vec2(floor(q.y), luck));
		vec2 stone = (floor(q) + 0.5) * 0.055;
		float wave = abs(fract((stone.y + 0.22 * sin(stone.x * 2.4)) / 1.15) - 0.5) * 1.15;
		float dark = mix(within(wave, 0.17, max(pixel, 0.02)), 0.3, smoothstep(0.15, 0.5, pixel));
		vec3 color = mix(vec3(0.44, 0.42, 0.365), vec3(0.07, 0.075, 0.075), dark);
		color *= 0.82 + 0.36 * mix(hash(floor(q)), 0.5, 1.0 - seen);
		vec2 edge = 0.5 - abs(fract(q) - 0.5);
		float joint = seen * within(min(edge.x, edge.y), 0.09, pixel / 0.055);
		height -= 0.004 * joint - 0.004 * seen * hash(floor(q) + 3.0);
		return vec4(color * (1.0 - 0.5 * joint), 0.66);
	}
	if (style == 7) {
		// Small dark cubes laid in fans, moss and soil between them.
		vec2 q = p_fan(st);
		vec3 color = mix(vec3(0.088, 0.082, 0.076), vec3(0.160, 0.140, 0.124), mix(hash(floor(q) + 11.0), 0.5, 1.0 - seen));
		vec2 edge = 0.5 - abs(fract(q) - 0.5);
		float joint = seen * within(min(edge.x, edge.y), 0.10, pixel / 0.10);
		height -= 0.006 * joint - 0.005 * seen * hash(floor(q) + 3.0);
		return vec4(color * (1.0 - 0.55 * joint), 0.86);
	}
	// Sawn granite in front of banks and offices.
	vec2 size = vec2(0.9, 0.45);
	vec2 q = st / size;
	q.x += 0.5 * mod(floor(q.y), 2.0);
	vec3 color = luck < 0.5 ? vec3(0.33, 0.325, 0.32) : vec3(0.40, 0.33, 0.28);
	color *= 0.90 + 0.2 * hash(floor(q));
	vec2 edge = (0.5 - abs(fract(q) - 0.5)) * size;
	float joint = seen * within(min(edge.x, edge.y), 0.003, pixel);
	height -= 0.003 * joint;
	return vec4(color * (1.0 - 0.4 * joint), 0.5);
}

// Small stones between the trees, green in the joints, with leaves blown over.
vec4 park_path(vec2 p, float pixel, inout float height) {
	float seen = 1.0 - smoothstep(0.02, 0.10, pixel);
	vec2 q = p / 0.075;
	q.x += 0.5 * mod(floor(q.y), 2.0) + 0.3 * hash(vec2(floor(q.y), 3.0));
	vec3 color = mix(vec3(0.20, 0.19, 0.17), vec3(0.31, 0.295, 0.26), mix(hash(floor(q)), 0.5, 1.0 - seen));
	vec2 edge = 0.5 - abs(fract(q) - 0.5);
	float joint = seen * within(min(edge.x, edge.y), 0.09, pixel / 0.075);
	height -= 0.006 * joint;
	color = mix(color, vec3(0.045, 0.06, 0.025), joint * (0.4 + 0.6 * noise(p * 0.7)));
	float moss = smoothstep(0.55, 0.8, noise(p * 0.45 + 40.0));
	color = mix(color, vec3(0.07, 0.10, 0.035), 0.45 * moss);
	color = mix(color, fallen(p), 0.85 * leaves_on(p, 0.80, pixel));
	return vec4(color, mix(0.7, 0.9, moss));
}

// Bare soil, dead leaves, and moss where some light comes down.
vec3 forest_floor(vec2 p, float blades, float large, float distant) {
	float pixel = max(fwidth(p.x) + fwidth(p.y), 0.0008) * 0.5;
	vec3 soil = vec3(0.062, 0.041, 0.024) * (0.55 + 0.9 * blades);
	float light = smoothstep(0.5, 0.75, noise(p * 0.21 + 17.0) * 0.65 + noise(p * 1.3) * 0.35);
	vec3 low = vec3(0.045, 0.075, 0.018) * (0.4 + 1.1 * blades);
	vec3 color = mix(soil, low, light);
	float dead = mix(leaves_on(p, 0.42, pixel), 0.4, distant);
	return mix(color, fallen(p) * (0.6 + 0.5 * large), dead * (1.0 - 0.6 * light));
}

int pavement_style(int street, float luck) {
	if (street == 0) {
		return luck < 0.28 ? 0 : (luck < 0.52 ? 1 : (luck < 0.72 ? 2 : (luck < 0.84 ? 3 : (luck < 0.95 ? 4 : 5))));
	}
	return luck < 0.36 ? 0 : (luck < 0.46 ? 1 : (luck < 0.68 ? 2 : (luck < 0.76 ? 4 : (luck < 0.87 ? 5 : 6))));
}

void fragment() {
	vec4 street = COLOR;
	vec2 st = UV;
	bool known = street.a > 0.0;
	vec2 spread_m = fwidth(at.xz);
	float pixel = max(max(spread_m.x, spread_m.y) * 0.7, 0.0008);
	vec3 facing = abs((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
	// Kerbs and walls are read along their face, or the texture would smear.
	vec2 p = facing.y > 0.5 ? at.xz : vec2(facing.x > facing.z ? at.z : at.x, at.y);
	vec2 dx = dFdx(p);
	vec2 dy = dFdy(p);
	float range = length(VERTEX);
	float distant = smoothstep(25.0, 90.0, range);
	float large = layers(p * 0.11);
	float flat_ground = smoothstep(0.7, 0.95, facing.y);
	vec3 color = tint;
	float shine = rough;
	float soak = wetness;
	Relief relief = Relief(vec2(0.0), 0.0);
	// Everything but the plants and the water has a grain: r is how light it is and
	// a how much it stands out of what the rain fills first.
	vec4 g = vec4(1.0, 0.0, 0.0, 0.5);

	if (kind == ASPHALT) {
		Road road = Road(1.0, 1.0, 0.0, 0.0, 0.45, 0.0, 0.0);
		vec4 bare = grain(GRAIN_WORN, p, dx, dy);
		if (known) {
			road = is_race(street.g) ? race_road(st, street, p, pixel, range) : worn_road(st, street, p, bare.yz, pixel, range);
		}
		// Tar on top where it is young, bare stones where it is old.
		float age = clamp(road.worn + 0.9 * (large - 0.5), 0.0, 1.0) * (1.0 - road.fresh);
		g = mix(grain(GRAIN_ASPHALT, p, dx, dy), bare, age);
		color = tint * mix(1.0, g.r, 1.0 - 0.7 * road.iron) * (0.80 + 0.32 * large) * road.tone * 1.16;
		// Dust from the hills is red, and so are some of the stones.
		float dust = large * 0.6 + noise(p * 2.1 + 31.0) * 0.4;
		color *= mix(vec3(0.985, 0.998, 1.01), vec3(1.055, 1.0, 0.925), smoothstep(0.25, 0.75, dust + 0.25 * (g.r - 1.0))) * (0.93 + 0.14 * dust);
		relief.lean = g.yz * (1.0 - 0.9 * road.iron);
		relief.height = road.height;
		if (road.broken > 0.0) {
			vec4 open = grain(GRAIN_CRACKS, p, dx, dy);
			float there = smoothstep(0.0, 0.35, road.broken);
			color *= mix(1.0, open.r * 0.94, there);
			relief.lean += open.yz * there;
			g.a = min(g.a, mix(1.0, open.a, there));
		}
		// Oil and rubber in blotches.
		color *= 1.0 - 0.2 * smoothstep(0.55, 0.8, noise(p * vec2(0.45, 0.37) + 71.0));
		shine = (0.92 - 0.12 * g.a) * road.rough;
		METALLIC = 0.35 * road.iron;
	} else if (kind == COBBLE) {
		// Rows of stones across the street, round from a century of wheels.
		vec2 q = (known ? st.yx : p) / vec2(0.2, 0.12);
		q.x += step(1.0, mod(floor(q.y), 2.0)) * 0.5;
		vec2 c = abs(fract(q) - 0.5) * 2.0;
		float seen = 1.0 - smoothstep(0.02, 0.08, pixel);
		float top = (1.0 - pow(c.x, 6.0)) * (1.0 - pow(c.y, 5.0));
		float joint = smoothstep(0.18, 0.42, top);
		g = grain(GRAIN_GRANITE, p, dx, dy);
		float block = (0.7 + 0.45 * hash(floor(q))) * g.r;
		color *= mix(0.82, mix(0.3, block, joint), seen);
		relief.height = 0.016 * top * seen + 0.006 * hash(floor(q) + 5.0) * joint * seen;
		g.a = mix(0.5, joint, seen);
		shine = mix(0.95, 0.66, joint);
	} else if (kind == SIDEWALK) {
		int paved = int(street.g * 255.0 + 0.5);
		float seed = floor(street.r * 255.0 + 0.5);
		float width = street.a * 255.0 / 16.0;
		float clear_m = street.b * 25.5;
		vec4 look;
		float leafy = 0.0;
		int stone = GRAIN_CEMENT;
		if (paved == 4) {
			// The cycle track: concrete coloured through, grey where tyres wore it.
			look = vec4(vec3(0.200, 0.050, 0.032) * (0.85 + 0.3 * large), 0.84);
			look.rgb = mix(look.rgb, vec3(0.150, 0.075, 0.056), 0.55 * smoothstep(0.45, 0.8, noise(p * 0.9 + 4.0)));
			look.rgb *= mix(1.0, 0.8, smoothstep(0.5, 0.75, noise(p * 2.3)));
		} else if (paved == 5) {
			look = park_path(p, pixel, relief.height);
		} else if (paved >= 8) {
			// Chosen for this square: old_town.rs.
			if (paved == 16) {
				look = se_square(p, pixel, relief.height);
			} else if (paved == 17) {
				look = college_square(p, pixel, relief.height);
			} else if (paved == 18) {
				look = prado_square(p, pixel, relief.height);
			} else if (paved == 19) {
				look = luz_square(p, pixel, relief.height);
			} else if (paved == 20) {
				look = julio_square(p, pixel, relief.height);
			} else if (paved == 21) {
				look = bento_square(p, pixel, relief.height);
			} else if (paved == 22) {
				look = arena_square(p, pixel, relief.height);
			} else {
				look = paving_of(paved - 8, p, p, 0.3, pixel, relief.height);
			}
			stone = GRAIN_GRANITE;
		} else if (!known || paved == 3 || clear_m < 0.05) {
			// Corners, refuges and squares belong to the city hall: slabs laid along
			// the axes of the map.
			look = paving_of(0, p, p, 0.4, pixel, relief.height);
		} else if (st.y > width + 0.8) {
			look = paving_of(5, p, p, 0.3, pixel, relief.height);
		} else if (paved == 2) {
			// The avenue since 2008: concrete cast in place, dark and almost without
			// joints, a cut across every few metres.
			look = paving_of(0, st * 0.4, p, 0.75, pixel, relief.height);
			look.rgb = mix(look.rgb, vec3(0.27, 0.275, 0.285), 0.75) * 0.56;
		} else {
			vec3 front = frontage(st.x, seed);
			float luck = hash(vec2(front.x, seed + 71.0));
			int style = pavement_style(paved, luck);
			stone = style == 6 ? GRAIN_GRANITE : GRAIN_CEMENT;
			look = paving_of(style, st + vec2(luck * 9.0, 0.0), p, hash(vec2(front.x, seed + 72.0)), pixel, relief.height);
			// A joint where one owner's work ends and the next begins.
			float border = min(front.y, front.z - front.y);
			float end = within(border, 0.015, pixel) * clamp(0.03 / pixel, 0.0, 1.0);
			look.rgb *= 1.0 - 0.45 * end;
			relief.height -= 0.008 * end;
			// The way into the garage: scored concrete, black with rubber.
			float gate = hash(vec2(front.x, seed + 73.0));
			float entry = abs(front.y - front.z * (0.3 + 0.4 * gate));
			bool drive = gate < (paved == 0 ? 0.5 : 0.22);
			if (drive && entry < 1.5) {
				vec3 ramp = vec3(0.26, 0.255, 0.24) * (0.85 + 0.25 * large);
				float score = mix(within(abs(fract(st.y / 0.12) - 0.5) * 0.12, 0.012, pixel), 0.2, smoothstep(0.02, 0.08, pixel));
				ramp *= 1.0 - 0.35 * score;
				relief.height = -0.006 * score;
				ramp *= 1.0 - 0.3 * exp(-pow((entry - 0.72) / 0.2, 2.0));
				look = vec4(ramp, 0.88);
			}
			// Streets with a strip of grass along the kerb.
			if (paved == 0 && hash(vec2(seed, 81.0)) < 0.4 && width > 2.3 && !(drive && entry < 1.5)) {
				float edge = max(abs(st.y - 0.56) - 0.38, 0.5 - border) + (noise(p * 7.0) - 0.5) * 0.10;
				leafy = within(edge, 0.0, pixel + 0.02) * smoothstep(0.0, 1.5, clear_m);
			}
		}
		if (known && (paved == 1 || paved == 2) && clear_m > 0.05) {
			// The line a cane follows.
			float path = abs(st.y - (paved == 2 ? width * 0.52 : width * 0.62));
			float ribs = mix(0.8 + 0.3 * step(0.5, fract(st.y / 0.05)), 0.95, smoothstep(0.01, 0.04, pixel));
			float strip = within(path, 0.13, pixel);
			// On the avenue it is only a lighter grey.
			vec3 line = paved == 2 ? vec3(0.36, 0.355, 0.34) : vec3(0.42, 0.29, 0.07);
			look = mix(look, vec4(line * ribs, 0.8), strip);
			relief.height = mix(relief.height, 0.005 * smoothstep(0.35, 0.65, abs(fract(st.y / 0.05) - 0.5) * 2.0) * (1.0 - smoothstep(0.01, 0.04, pixel)), strip);
		}
		g = grain(stone, p, dx, dy);
		relief.lean = g.yz;
		color = look.rgb * g.r * (0.84 + 0.3 * large);
		shine = look.a;
		// Dirt gathers by the kerb and by the walls, and gum everywhere.
		float dirty = smoothstep(0.35, 0.8, noise(p * 0.8 + 13.0));
		color *= 1.0 - 0.22 * dirty;
		if (known) {
			float corner_dirt = exp(-max(st.y - 0.14, 0.0) * 5.0) + exp(-max(width - st.y, 0.0) * 4.0);
			color *= 1.0 - 0.30 * min(corner_dirt, 1.0) * (0.5 + noise(p * 2.1));
		}
		vec2 spot = floor(p / 0.45);
		float gum = length(fract(p / 0.45) - 0.2 - 0.6 * shift(spot)) * 0.45;
		color *= 1.0 - 0.35 * step(0.6, hash(spot + 3.0)) * within(gum, 0.022, pixel) * clamp(0.02 / pixel, 0.0, 1.0);
		if (leafy > 0.0) {
			float blades = mix(layers(p * vec2(11.0, 9.0)), 0.5, distant);
			float bald = smoothstep(0.55, 0.75, noise(p * 1.1 + 31.0));
			vec3 turf = mix(vec3(0.085, 0.13, 0.04), vec3(0.17, 0.115, 0.07), bald * 0.8) * (0.45 + 1.0 * blades);
			color = mix(color, turf, leafy);
			relief.lean *= 1.0 - leafy;
			relief.height = mix(relief.height, 0.03 * blades * (1.0 - distant), leafy);
			shine = mix(shine, 0.97, leafy);
			soak *= 1.0 - 0.8 * leafy;
		}
	} else if (kind == KERB) {
		int part = int(street.g * 255.0 + 0.5);
		float seed = floor(street.r * 255.0 + 0.5);
		// Every so often an opening swallows the water.
		float place = floor(st.x / 38.0);
		float drain = abs(fract(st.x / 38.0) * 38.0 - 8.0 - 22.0 * hash(vec2(place, seed + 5.0)));
		bool drained = known && street.b * 25.5 > 0.3 && hash(vec2(place, seed + 6.0)) < 0.7;
		// Stones of a metre: granite in the old streets, concrete in the others.
		bool granite = hash(vec2(seed, 91.0)) < 0.45;
		color = granite ? vec3(0.27, 0.265, 0.26) : vec3(0.32, 0.31, 0.29);
		g = grain(granite ? GRAIN_GRANITE : GRAIN_CEMENT, p, dx, dy);
		relief.lean = g.yz * (granite ? 3.0 : 1.4);
		color *= (0.80 + 0.28 * large) * g.r;
		color *= 0.86 + 0.26 * hash(vec2(floor(st.x), seed));
		float joint = abs(fract(st.x + 0.5) - 0.5);
		float gap = within(joint, 0.008, pixel) * clamp(0.02 / pixel, 0.0, 1.0);
		color *= 1.0 - 0.45 * gap;
		relief.height -= 0.010 * gap;
		if (part == 201) {
			// The gutter: poured concrete, black with what runs in it.
			color = vec3(0.225, 0.22, 0.205) * (0.75 + 0.4 * large) * g.r;
			float mud = smoothstep(0.25, 0.75, noise(vec2(st.x * 0.35, seed)) * 0.7 + noise(p * 3.0) * 0.4);
			color *= 1.0 - 0.45 * mud;
			color = mix(color, vec3(0.13, 0.10, 0.06), 0.55 * smoothstep(0.62, 0.8, noise(p * vec2(5.0, 6.0))) * mud * (1.0 - distant));
			if (drained && drain < 0.55) {
				float bars = step(0.45, fract(st.x / 0.09));
				color = mix(color, vec3(mix(0.012, 0.10, mix(bars, 0.55, smoothstep(0.02, 0.05, pixel)))), within(abs(st.y + 0.19), 0.16, pixel));
			}
		} else if (part != 200) {
			// The face: tyres rubbed it, and the bottom stays damp.
			color *= mix(0.62, 1.0, smoothstep(0.0, 0.09, st.y + 0.02 * noise(p * 20.0)));
			color *= 1.0 - 0.35 * smoothstep(0.55, 0.8, noise(vec2(st.x * 0.8, seed + 3.0)));
			if (drained && drain < 0.5) {
				color = mix(color, vec3(0.006), within(abs(st.y - 0.06), 0.045, pixel));
			}
		} else {
			color *= 1.08;
		}
		shine = granite ? 0.7 : 0.86;
	} else if (kind == LOT) {
		// Cement, packed earth and weeds, each yard with its own share.
		float yard = noise(p * 0.045 + 3.0);
		float bare = smoothstep(0.52, 0.66, yard * 0.75 + 0.25 * noise(p * 0.5));
		g = grain(GRAIN_CEMENT, p, dx, dy);
		relief.lean = g.yz;
		vec3 cement = color * (0.62 + 0.55 * large) * g.r;
		cement *= 0.9 + 0.2 * hash(floor(p / 3.1));
		float joint = grid_lines(p, vec2(3.1), 0.012);
		cement *= 1.0 - 0.3 * joint;
		relief.height -= 0.008 * joint;
		vec3 earth = vec3(0.235, 0.155, 0.10) * (0.6 + 0.6 * large) * mix(1.0, g.r, 1.6);
		float weeds = smoothstep(0.5, 0.72, noise(p * 0.6 + 21.0) * 0.6 + noise(p * 3.3) * 0.4);
		vec3 turf = vec3(0.105, 0.15, 0.05) * (0.45 + 0.95 * mix(layers(p * vec2(9.0, 7.0)), 0.5, distant));
		earth = mix(earth, turf, weeds);
		color = mix(cement, earth, bare);
		shine = mix(shine, 0.97, bare);
		soak *= mix(0.7, 0.35, bare);
		if (abs(street.g * 255.0 - 253.0) < 0.5) {
			// The apron of an airport: slabs of concrete five metres wide along the
			// runway (UV), their joints filled with tar, stained where the planes stand.
			color = vec3(0.235, 0.232, 0.220) * (0.80 + 0.30 * large) * g.r * (0.92 + 0.14 * hash(floor(st / 5.0 + 0.5)));
			float seam = grid_lines(st, vec2(5.0), 0.018);
			color *= 1.0 - 0.62 * seam;
			color *= 1.0 - 0.30 * smoothstep(0.58, 0.82, noise(p * 0.21 + 5.0) * 0.6 + noise(p * 1.3) * 0.4);
			shine = rough;
			soak = wetness * 0.8;
			relief.height = 0.0;
		}
	} else if (kind == GRASS) {
		float blades = mix(layers(p * vec2(9.0, 7.0)), 0.5, distant);
		color *= 0.35 + 0.9 * blades + 0.4 * large;
		if (abs(street.g * 255.0 - 254.0) < 0.5) {
			// The gravel trap of a race track: crushed brick, raked in furrows.
			float stones = mix(layers(p * 14.0), 0.5, distant);
			color = vec3(0.23, 0.125, 0.085) * (0.62 + 0.55 * stones + 0.25 * large);
			relief.height += 0.02 * stones * (1.0 - distant);
			shine = 0.95;
		} else if (abs(street.g * 255.0 - 253.0) < 0.5) {
			// Mown short and burnt by the sun, with the red earth of the city between.
			float dry = smoothstep(0.35, 0.70, layers(p * 0.045 + 7.0));
			color = mix(color, vec3(0.205, 0.185, 0.080) * (0.45 + 0.85 * blades), 0.65 * dry);
			float earth = smoothstep(0.60, 0.74, layers(p * 0.07 + 31.0) * 0.75 + 0.25 * noise(p * 0.9));
			color = mix(color, vec3(0.260, 0.115, 0.060) * (0.7 + 0.5 * blades), 0.8 * earth);
			shine = 0.95;
		} else if (street.g > 0.0) {
			color = forest_floor(p, blades, large, distant);
			shine = 0.95;
		}
		soak *= 0.2;
	} else if (kind == WATER) {
		shine = 0.05;
		soak = 0.0;
		vec2 wave = vec2(noise(p * 1.7 + TIME * 0.4), noise(p * 1.9 - TIME * 0.3)) - 0.5;
		relief.lean = wave * 0.24;
		// Shallow, over the mud of a bed of concrete.
		if (COLOR.r > 0.5) {
			float bank = smoothstep(0.35, 0.75, layers(p * 0.09) * 0.7 + 0.3 * noise(p * 0.6));
			color = mix(vec3(0.050, 0.046, 0.030), vec3(0.105, 0.092, 0.062), bank);
			shine = mix(0.10, 0.45, bank);
		} else if (COLOR.g > 0.5) {
			// The Tietê and the Pinheiros: brown, with patches of scum that drift.
			float scum = layers(p * 0.035 + TIME * 0.004);
			color = mix(vec3(0.034, 0.033, 0.021), vec3(0.062, 0.057, 0.036), scum);
			relief.lean *= 0.55;
			shine = mix(0.10, 0.22, smoothstep(0.5, 0.8, scum));
		}
	} else if (kind == MARKING) {
		// Paint that traffic has been wearing off for years, first from the stones that
		// stand out, over the same road that is beside it.
		g = grain(GRAIN_WORN, p, dx, dy);
		relief.lean = g.yz * 0.8;
		float near = 1.0 - smoothstep(0.004, 0.02, pixel);
		float worn = layers(p * 1.4) * 0.62 + 0.30 * noise(p * 31.0) + 0.16 * (1.0 - g.a) * near + 0.08 * (1.0 - near);
		// On a race track they paint it again every year.
		bool fresh = abs(COLOR.a * 255.0 - 254.0) < 0.5;
		float left = fresh ? smoothstep(0.10, 0.26, worn) : smoothstep(0.27, 0.40, worn);
		color = mix(vec3(0.085, 0.086, 0.09) * g.r, COLOR.rgb * tint * (0.93 + 0.07 * g.r), mix(0.25, 1.0, left));
		shine = mix(0.88, shine, left);
	} else {
		// Cast between boards, and streaked by the leaks of its joints.
		g = grain(GRAIN_BOARDS, p, dx, dy);
		relief.lean = g.yz * 1.6;
		float leak = noise(p * vec2(0.35, 1.7) + 11.0) * 0.6 + noise(p * vec2(2.3, 0.5)) * 0.4;
		color *= (0.6 + 0.5 * large) * g.r * (0.84 + 0.32 * leak);
	}

	// Water darkens what it soaks and gathers in the low spots.
	float low = noise(p * 0.23 + 9.0) * 0.62 + noise(p * 0.9) * 0.28 + noise(p * 3.7) * 0.10;
	// The stones at its rim stay out of a puddle.
	low += 0.10 * (soak - 0.6) - 0.05 * (g.a - 0.5) - clamp(relief.height, -0.012, 0.012) * 5.0;
	float puddle = smoothstep(0.58, 0.70, low) * smoothstep(0.2, 0.8, soak) * flat_ground;
	float film = soak * flat_ground * (0.75 + 0.25 * large);
	color *= 1.0 - 0.38 * film - 0.12 * puddle;
	shine = mix(shine, mix(0.20, 0.03, mirrors) + mix(0.22, 0.13, mirrors) * (1.0 - 0.6 * g.a), film);
	shine = mix(shine, mix(0.15, 0.04, mirrors), puddle);

	ALBEDO = color;
	SPECULAR = 0.5;
	// A film of water rounds the stones, and a puddle hides them.
	float calm = mix(1.0, mix(0.25, 0.10, mirrors), film) * (1.0 - 0.92 * puddle);
	relief.lean *= calm;
	if (drops > 0.0 && film > 0.0) {
		relief.lean += rings(at.xz, pixel) * drops * film * mix(0.35, 1.0, puddle);
	}
	// Stones too small for a mirror spread the lamps instead of breaking them up.
	ROUGHNESS = min(sqrt(sqrt(pow(shine, 4.0) + dot(relief.lean, relief.lean))), 1.0);
	relief.height *= (1.0 - 0.92 * puddle) * (1.0 - 0.5 * film);
	NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(leaning(relief, at, p, pixel), 0.0)).xyz);

	vec3 glow = vec3(0.0);
	if (film > 0.05 && lamp_power > 0.0) {
		// The image of each lamp on the wet road, stretched towards the viewer
		// and broken up by the stones.
		vec3 eye = normalize(CAMERA_POSITION_WORLD - at);
		vec2 ripple = g.yz * mix(0.10, 0.03, puddle) * (1.0 - distant);
		vec3 ray = reflect(-eye, normalize(vec3(ripple.x, 1.0, ripple.y)));
		float spread = mix(0.0019, 0.0008, puddle);
		vec3 mirrored = vec3(0.0);
		for (int i = 0; i < glint_count; i++) {
			vec3 diff = normalize(glint_at[i].xyz - at) - ray;
			float error = dot(diff.xz, diff.xz) + diff.y * diff.y * 0.17;
			float lobe = spread / (spread + error);
			mirrored += glint_color[i] * glint_at[i].w * lobe * lobe;
		}
		// Bright, but never a white hole.
		mirrored /= 1.0 + 0.55 * max(mirrored.r, max(mirrored.g, mirrored.b));
		glow = mirrored * film * film * mix(0.30, 0.72, puddle);
	}
	if (lamp_power > 0.0) {
		vec2 light = lamp_light(at.xz);
		glow += color * (led_color * light.r + sodium_color * light.g) * lamp_power * smoothstep(lamp_fade.x, lamp_fade.y, range);
	}
	if (beam_at.w > 0.0) {
		vec2 from = at.xz - beam_at.xz;
		float ahead_m = dot(from, beam_way.xz);
		if (ahead_m > 0.3 && ahead_m < beam_way.w && abs(at.y - beam_at.y) < 0.6 + ahead_m * 0.25) {
			float beside = dot(from, vec2(-beam_way.z, beam_way.x));
			float ray = clamp(beside / (ahead_m * FAN_SIDE) * 0.5 + 0.5, 0.0, 1.0) * float(FAN - 1);
			int left = min(int(ray), FAN - 2);
			float free = mix(beam_free[left], beam_free[left + 1], ray - float(left));
			// To the right, and further on that side, to show the kerb.
			beside -= 0.045 * ahead_m;
			float wide = 0.95 + 0.21 * ahead_m;
			vec2 lamps = (vec2(beside) + vec2(0.58, -0.58)) / wide;
			float beam = exp(-lamps.x * lamps.x) + exp(-lamps.y * lamps.y);
			beam *= smoothstep(0.3, 4.5, ahead_m) * exp(-ahead_m * beam_way.y);
			beam *= 1.0 - smoothstep(beam_way.w * 0.55, beam_way.w, ahead_m);
			beam *= 1.0 - smoothstep(free, free + 1.5, ahead_m);
			glow += color * beam_color * beam * beam_at.w * mix(1.0, 0.6, film);
		}
	}
	if (mirror_on > 0.0 && film > 0.05 && (CAMERA_VISIBLE_LAYERS & PLAYER_CAR_LAYER) != 0u) {
		// Where the ground leaves the plane of the road, the picture would not fit it.
		float off = abs(dot(mirror_plane.xyz, at) - mirror_plane.w);
		float fits = (1.0 - smoothstep(0.35, 1.1, off)) * (1.0 - smoothstep(60.0, 85.0, range));
		if (fits > 0.0) {
			vec2 lean = NORMAL.xy - (VIEW_MATRIX * vec4(mirror_plane.xyz, 0.0)).xy;
			vec3 picture = floor_picture(mirror_map, SCREEN_UV, lean, ROUGHNESS, FRAGCOORD.xy);
			glow += picture * floor_shine(SPECULAR, ROUGHNESS, dot(NORMAL, VIEW)) * film * fits;
		}
	}
	EMISSION = glow;
}
