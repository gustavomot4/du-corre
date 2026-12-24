// Streets, sidewalks, lots, grass and water of the generated map. Grain, dirt and
// water are drawn from the world position, so blocks join without seams. What
// follows the street comes from tools/osm-import/src/paving.rs: UV is metres
// along the street and across it (from the axis on the road, from the kerb
// beside it) and COLOR has r = seed, g = lanes or pavement, b = distance to the
// next corner in 25.5 m, a = half of the road in 1/8 m or the sidewalk's width in
// 1/16 m. With a = 0 there is no street to follow. `lamp_map` holds
// the light of every street lamp of the city on the ground (r = white LED,
// g = sodium); near the camera real lights take over.
// The stochastic tiling and the lamp reflections come from art/lab/wet.gdshader.
shader_type spatial;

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
/// 1 when the screen itself is mirrored: standing water can be as smooth as it is.
uniform float mirrors = 0.0;
/// Asphalt photographs; without them the grain is drawn.
uniform bool photos = false;
uniform sampler2D stone_map : source_color, filter_linear_mipmap_anisotropic, repeat_enable, hint_default_white;
uniform sampler2D rough_map : filter_linear_mipmap_anisotropic, repeat_enable, hint_default_white;
uniform sampler2D bump_map : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D lamp_map : filter_linear, repeat_disable, hint_default_black;
/// World x and z of the lamp map's corner, and its size in metres.
uniform vec4 lamp_area = vec4(0.0, 0.0, 1.0, 1.0);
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

varying vec3 at;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	// The normal map below is laid out on the ground plane.
	TANGENT = vec3(1.0, 0.0, 0.0);
	BINORMAL = vec3(0.0, 0.0, -1.0);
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

// The same stone in colour, roughness and relief, never repeating: three
// shifted copies blended over a grid of triangles.
void stones(vec2 p, vec2 dx, vec2 dy, out vec3 color, out float grain, out vec3 relief) {
	vec2 grid = vec2(p.x - 0.57735 * p.y, 1.1547 * p.y) / 1.85;
	vec2 cell = floor(grid);
	vec2 f = fract(grid);
	float diagonal = 1.0 - f.x - f.y;
	vec3 w = vec3(abs(diagonal), f);
	if (diagonal < 0.0) {
		cell += 1.0;
		w.yz = 1.0 - f;
	}
	w *= w;
	w /= dot(w, vec3(1.0));
	float side = diagonal < 0.0 ? -1.0 : 1.0;
	vec2 uv = p / 3.0;
	vec2 a = uv + shift(cell);
	vec2 b = uv + shift(cell + vec2(side, 0.0));
	vec2 c = uv + shift(cell + vec2(0.0, side));
	color = textureGrad(stone_map, a, dx, dy).rgb * w.x + textureGrad(stone_map, b, dx, dy).rgb * w.y + textureGrad(stone_map, c, dx, dy).rgb * w.z;
	grain = textureGrad(rough_map, a, dx, dy).r * w.x + textureGrad(rough_map, b, dx, dy).r * w.y + textureGrad(rough_map, c, dx, dy).r * w.z;
	relief = textureGrad(bump_map, a, dx, dy).rgb * w.x + textureGrad(bump_map, b, dx, dy).rgb * w.y + textureGrad(bump_map, c, dx, dy).rgb * w.z;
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

// Cracked like the skin of an alligator: distance to the edge of the nearest
// cell of a jittered grid.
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

// The road as decades of traffic and repairs left it. `st` is along and across.
// Returns a factor for the colour in x, for the roughness in y and how much is
// iron in z.
vec3 worn_road(vec2 st, vec4 data, vec2 world, float pixel, float range) {
	float seed = floor(data.r * 255.0 + 0.5);
	float code = floor(data.g * 255.0 + 0.5);
	float lanes = max(mod(code, 128.0), 1.0);
	float half_width = data.a * 255.0 / 8.0;
	float open = smoothstep(0.0, 4.0, data.b * 25.5);
	float old = hash(vec2(seed, 3.1));
	float near = 1.0 - smoothstep(30.0, 90.0, range);
	float lane = 2.0 * half_width / lanes;
	float across = (st.y + half_width) / lane;
	float x = (fract(across) - 0.5) * lane;
	vec3 out_look = vec3(mix(1.16, 0.92, old), 1.0, 0.0);
	// Two tracks polished by tyres and a band of oil between them.
	float track = exp(-pow((abs(x) - 0.76) / 0.26, 2.0));
	float oil = exp(-pow(x / 0.30, 2.0)) * (0.6 + 0.8 * noise(vec2(st.x * 0.3, seed)));
	out_look.x *= 1.0 - open * (0.13 * track + 0.15 * oil);
	out_look.y -= 0.10 * track * open;
	// The utilities dug a trench along the street, and one to each house.
	float line = floor(st.x / 46.0);
	float luck = hash(vec2(line, seed + 21.0));
	if (luck < 0.45) {
		float middle = (hash(vec2(line, seed + 22.0)) - 0.5) * 1.5 * half_width;
		float ends = abs(fract(st.x / 46.0) - 0.5) * 46.0;
		float length_m = 8.0 + 14.0 * hash(vec2(line, seed + 23.0));
		float width = 0.32 + 0.2 * hash(vec2(line, seed + 24.0));
		float d = max(abs(st.y - middle) - width, ends - length_m);
		out_look.x *= mix(1.0, luck < 0.25 ? 0.70 : 1.22, within(d, 0.0, pixel) * open);
		out_look.x *= 1.0 - 0.45 * within(abs(d), 0.035, pixel) * open * near;
	}
	float house = floor(st.x / 13.0);
	float cut = hash(vec2(house, seed + 31.0));
	if (cut < 0.38) {
		float place = (0.2 + 0.6 * hash(vec2(house, seed + 32.0))) * 13.0;
		float side = cut < 0.19 ? 1.0 : -1.0;
		float reach = half_width * (0.25 + 0.9 * hash(vec2(house, seed + 33.0)));
		float d = max(abs(fract(st.x / 13.0) * 13.0 - place) - 0.34, side * st.y < 0.0 ? reach : half_width - abs(st.y) - reach);
		out_look.x *= mix(1.0, 0.72, within(d, 0.0, pixel) * open);
		out_look.x *= 1.0 - 0.4 * within(abs(d), 0.03, pixel) * open * near;
	}
	// Holes filled one by one, square to the traffic.
	vec2 slot = vec2(floor(st.x / 7.0), floor(across));
	float patched = hash(slot + seed * 1.3);
	if (patched < mix(0.10, 0.34, old)) {
		vec2 size = vec2(0.5 + 1.3 * hash(slot + seed + 41.0), 0.3 + 0.75 * hash(slot + seed + 42.0));
		vec2 q = vec2((fract(st.x / 7.0) - 0.5) * 7.0 + (hash(slot + seed + 43.0) - 0.5) * 2.5, x + (hash(slot + seed + 44.0) - 0.5) * 0.9);
		q += (vec2(noise(world * 3.0), noise(world * 3.0 + 9.0)) - 0.5) * 0.14;
		float d = max(abs(q.x) - size.x, abs(q.y) - size.y);
		out_look.x *= mix(1.0, hash(slot + seed + 45.0) < 0.75 ? 0.62 : 1.18, within(d, 0.0, pixel + 0.02));
		out_look.x *= 1.0 - 0.3 * within(abs(d), 0.05, pixel) * near;
	}
	if (near > 0.0) {
		// Joints between the passes of the paver, sealed with tar.
		// With its sign, or the wave draws the seam twice.
		float joint = x - 0.5 * lane * sign(x);
		out_look.x *= 1.0 - 0.38 * seam(joint, st.x, 0.016, seed + floor(across + 0.5) * 7.0, pixel) * open * near;
		float tile = floor(st.x / 9.0);
		float bent = (hash(vec2(tile, seed + 51.0)) - 0.5) * 6.0;
		float d = (fract(st.x / 9.0) - 0.5) * 9.0 + bent + 0.12 * st.y;
		out_look.x *= 1.0 - 0.42 * seam(d, st.y + tile * 40.0, 0.014, seed + 2.0, pixel) * near;
		// Where water got in, the wheels broke the road into small pieces.
		float tired = smoothstep(0.68, 0.84, noise(st * vec2(0.13, 0.55) + seed)) * smoothstep(0.35, 0.8, old) * (0.4 + 0.6 * track);
		if (tired > 0.0 && range < 32.0) {
			vec2 q = st / 0.115 + seed + 0.7 * vec2(noise(st * 5.0), noise(st * 5.0 + 9.0));
			float fine = within(cracks(q), 0.05, pixel / 0.115) * (1.0 - smoothstep(10.0, 32.0, range));
			out_look.x *= 1.0 - 0.42 * tired * fine * smoothstep(0.25, 0.6, noise(st * 2.3 + 40.0));
		}
		// Iron lids over the sewers and the telephone lines, on a pad of concrete.
		float stretch = floor(st.x / 27.0);
		float lid = hash(vec2(stretch, seed + 61.0));
		if (lid < 0.62) {
			float row = floor(hash(vec2(stretch, seed + 62.0)) * lanes);
			vec2 centre = vec2((0.2 + 0.6 * hash(vec2(stretch, seed + 63.0))) * 27.0, (row + 0.5) * lane - half_width + (lid - 0.3) * 1.2);
			vec2 q = vec2(fract(st.x / 27.0) * 27.0, st.y) - centre;
			float r = length(q);
			float pad = max(abs(q.x), abs(q.y));
			out_look.x *= mix(1.0, lid < 0.2 ? 1.45 : 0.66, within(pad, 0.55, pixel));
			float iron = within(r, 0.31, pixel);
			float studs = mix(0.75, 1.1, step(0.5, fract((q.x + q.y) * 9.0)) * step(0.5, fract((q.x - q.y) * 9.0)));
			studs = mix(studs, 0.85, smoothstep(0.004, 0.02, pixel));
			out_look = mix(out_look, vec3(0.62 * studs, 0.62, 1.0), iron);
			out_look.x *= 1.0 - 0.7 * within(abs(r - 0.32), 0.018, pixel);
		}
	}
	return out_look;
}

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

// The pavement somebody chose for a stretch. rgb = colour, a = shine.
vec4 paving_of(int style, vec2 st, vec2 world, float luck, float pixel, float detail) {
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
			color *= 1.0 - 0.5 * seen * within(abs(q.x - path) * size.x, 0.006, pixel);
		}
		return vec4(color * (1.0 - 0.5 * grid_lines(st, size, 0.011)), 0.9);
	}
	if (style == 1) {
		// Plain cement, floated by hand and scored in squares.
		vec3 color = mix(vec3(0.215, 0.215, 0.21), vec3(0.285, 0.27, 0.245), luck);
		color *= 0.86 + 0.28 * noise(world * 1.7 + luck * 40.0);
		return vec4(color * (1.0 - 0.3 * grid_lines(st, vec2(0.5), 0.006)), 0.92);
	}
	if (style == 2) {
		float black = city_tile(st, pixel);
		vec3 color = mix(vec3(0.40, 0.39, 0.355), vec3(0.07, 0.07, 0.075), black);
		color *= 0.88 + 0.24 * hash(floor(st / 0.2) + luck);
		return vec4(color * (1.0 - 0.3 * seen * grid_lines(st, vec2(0.2), 0.003)), 0.78);
	}
	if (style == 3) {
		// Broken red and yellow tile, laid as it came.
		vec2 q = st / 0.13;
		float gap = pixel < 0.06 ? within(cracks(q), 0.09, pixel / 0.13) : 0.25;
		vec2 shard = floor(q + 0.3 * vec2(noise(q), noise(q + 7.0)));
		float tone = mix(hash(shard), 0.45, smoothstep(0.03, 0.08, pixel));
		vec3 color = mix(vec3(0.36, 0.105, 0.065), vec3(0.46, 0.20, 0.09), step(0.7, tone));
		color = mix(color, vec3(0.06), step(0.93, tone));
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
		return vec4(color * (1.0 - 0.5 * seen * within(min(edge.x, edge.y), 0.09, pixel / 0.055)), 0.66);
	}
	// Sawn granite in front of banks and offices.
	vec2 size = vec2(0.9, 0.45);
	vec2 q = st / size;
	q.x += 0.5 * mod(floor(q.y), 2.0);
	vec3 color = luck < 0.5 ? vec3(0.33, 0.325, 0.32) : vec3(0.40, 0.33, 0.28);
	color *= (0.88 + 0.2 * hash(floor(q))) * (0.9 + 0.25 * mix(hash(floor(world * 160.0)), 0.5, smoothstep(0.004, 0.012, pixel)));
	vec2 edge = (0.5 - abs(fract(q) - 0.5)) * size;
	return vec4(color * (1.0 - 0.4 * seen * within(min(edge.x, edge.y), 0.003, pixel)), 0.5);
}

// Small stones between the trees, green in the joints, with leaves blown over.
vec4 park_path(vec2 p, float pixel) {
	float seen = 1.0 - smoothstep(0.02, 0.10, pixel);
	vec2 q = p / 0.075;
	q.x += 0.5 * mod(floor(q.y), 2.0) + 0.3 * hash(vec2(floor(q.y), 3.0));
	vec3 color = mix(vec3(0.20, 0.19, 0.17), vec3(0.31, 0.295, 0.26), mix(hash(floor(q)), 0.5, 1.0 - seen));
	vec2 edge = 0.5 - abs(fract(q) - 0.5);
	float joint = seen * within(min(edge.x, edge.y), 0.09, pixel / 0.075);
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
	vec2 dx = dFdx(p) / 3.0;
	vec2 dy = dFdy(p) / 3.0;
	float range = length(VERTEX);
	float distant = smoothstep(25.0, 90.0, range);
	float large = layers(p * 0.11);
	float flat_ground = smoothstep(0.7, 0.95, facing.y);
	vec3 stone = vec3(0.09);
	float grain = 0.7;
	vec3 relief = vec3(0.5, 0.5, 1.0);
	if (photos && kind != GRASS && kind != WATER) {
		stones(p, dx, dy, stone, grain, relief);
	} else {
		stone *= 0.8 + 0.4 * mix(hash(floor(p * 55.0)), 0.5, smoothstep(4.0, 22.0, range));
	}
	// The photograph's average is 0.1: `detail` is its texture around 1.
	float detail = dot(stone, vec3(0.333)) / 0.098;
	vec3 color = tint;
	float shine = rough;
	float soak = wetness;
	float bumps = 0.7;

	if (kind == ASPHALT) {
		// The photograph brings its own cracks, too many of them: half of it goes.
		color = mix(vec3(dot(stone, vec3(0.333))), stone, 0.6) * tint / 0.098;
		color = mix(tint, color, 0.62) * (0.80 + 0.32 * large);
		// Oil and rubber in blotches.
		color *= 1.0 - 0.2 * smoothstep(0.55, 0.8, noise(p * vec2(0.45, 0.37) + 71.0));
		shine = 0.52 + 0.4 * grain;
		bumps = 0.55;
		if (known) {
			vec3 worn = worn_road(st, street, p, pixel, range);
			color *= worn.x;
			shine *= worn.y;
			bumps *= 1.0 - 0.8 * worn.z;
			METALLIC = 0.35 * worn.z;
		}
	} else if (kind == COBBLE) {
		// Rows of stones across the street.
		vec2 q = (known ? st.yx : p) / vec2(0.2, 0.12);
		q.x += step(1.0, mod(floor(q.y), 2.0)) * 0.5;
		vec2 c = fract(q);
		float joint = step(0.08, c.x) * step(0.1, c.y);
		float block = (0.7 + 0.45 * hash(floor(q))) * mix(1.0, detail, 0.4);
		color *= mix(mix(0.3, block, joint), 0.82, distant);
	} else if (kind == SIDEWALK) {
		int paved = int(street.g * 255.0 + 0.5);
		float seed = floor(street.r * 255.0 + 0.5);
		float width = street.a * 255.0 / 16.0;
		float clear_m = street.b * 25.5;
		vec4 look;
		float leafy = 0.0;
		if (paved == 4) {
			// The cycle lane: red paint between two white lines.
			look = vec4(vec3(0.255, 0.062, 0.042) * (0.85 + 0.3 * large), 0.8);
			look.rgb *= mix(1.0, 0.8, smoothstep(0.5, 0.75, noise(p * 2.3)));
		} else if (paved == 5) {
			look = park_path(p, pixel);
		} else if (!known || paved == 3 || clear_m < 0.05) {
			// Corners, refuges and squares belong to the city hall: slabs laid along
			// the axes of the map.
			look = paving_of(0, p, p, 0.4, pixel, detail);
		} else if (st.y > width + 0.8) {
			look = paving_of(5, p, p, 0.3, pixel, detail);
		} else if (paved == 2) {
			// The avenue: wide slabs, a dark band across every so often.
			look = paving_of(0, st * 0.8, p, 0.75, pixel, detail);
			float band = abs(fract(st.x / 24.0) - 0.5) * 24.0;
			look = mix(look, vec4(vec3(0.17, 0.17, 0.175), 0.6), within(band, 0.45, pixel));
		} else {
			vec3 front = frontage(st.x, seed);
			float luck = hash(vec2(front.x, seed + 71.0));
			int style = pavement_style(paved, luck);
			look = paving_of(style, st + vec2(luck * 9.0, 0.0), p, hash(vec2(front.x, seed + 72.0)), pixel, detail);
			// A joint where one owner's work ends and the next begins.
			float border = min(front.y, front.z - front.y);
			look.rgb *= 1.0 - 0.45 * within(border, 0.015, pixel) * clamp(0.03 / pixel, 0.0, 1.0);
			// The way into the garage: scored concrete, black with rubber.
			float gate = hash(vec2(front.x, seed + 73.0));
			float entry = abs(front.y - front.z * (0.3 + 0.4 * gate));
			bool drive = gate < (paved == 0 ? 0.5 : 0.22);
			if (drive && entry < 1.5) {
				vec3 ramp = vec3(0.26, 0.255, 0.24) * (0.85 + 0.25 * large);
				ramp *= 1.0 - 0.35 * mix(within(abs(fract(st.y / 0.12) - 0.5) * 0.12, 0.012, pixel), 0.2, smoothstep(0.02, 0.08, pixel));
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
			look = mix(look, vec4(vec3(0.42, 0.29, 0.07) * ribs, 0.8), within(path, 0.13, pixel));
		}
		color = look.rgb * mix(1.0, detail, 0.35) * (0.84 + 0.3 * large);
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
		color *= (0.80 + 0.28 * large) * mix(1.0, detail, 0.45);
		color *= 0.86 + 0.26 * hash(vec2(floor(st.x), seed));
		float joint = abs(fract(st.x + 0.5) - 0.5);
		color *= 1.0 - 0.45 * within(joint, 0.008, pixel) * clamp(0.02 / pixel, 0.0, 1.0);
		if (part == 201) {
			// The gutter: poured concrete, black with what runs in it.
			color = vec3(0.225, 0.22, 0.205) * (0.75 + 0.4 * large) * mix(1.0, detail, 0.4);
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
		vec3 cement = color * (0.62 + 0.55 * large) * mix(1.0, detail, 0.45);
		cement *= 0.9 + 0.2 * hash(floor(p / 3.1));
		cement *= 1.0 - 0.3 * grid_lines(p, vec2(3.1), 0.012);
		vec3 earth = vec3(0.235, 0.155, 0.10) * (0.6 + 0.6 * large) * mix(1.0, detail, 0.6);
		float weeds = smoothstep(0.5, 0.72, noise(p * 0.6 + 21.0) * 0.6 + noise(p * 3.3) * 0.4);
		vec3 turf = vec3(0.105, 0.15, 0.05) * (0.45 + 0.95 * mix(layers(p * vec2(9.0, 7.0)), 0.5, distant));
		earth = mix(earth, turf, weeds);
		color = mix(cement, earth, bare);
		shine = mix(shine, 0.97, bare);
		soak *= mix(0.7, 0.35, bare);
	} else if (kind == GRASS) {
		float blades = mix(layers(p * vec2(9.0, 7.0)), 0.5, distant);
		color *= 0.35 + 0.9 * blades + 0.4 * large;
		if (street.g > 0.0) {
			color = forest_floor(p, blades, large, distant);
			shine = 0.95;
		}
		soak *= 0.2;
	} else if (kind == WATER) {
		shine = 0.05;
		soak = 0.0;
		vec2 wave = vec2(noise(p * 1.7 + TIME * 0.4), noise(p * 1.9 - TIME * 0.3)) - 0.5;
		relief = vec3(0.5 + wave * 0.12, 1.0);
		bumps = 1.0;
	} else if (kind == MARKING) {
		// Paint that traffic has been wearing off for years.
		color = COLOR.rgb * tint * (0.85 + 0.15 * detail);
		float worn = layers(p * 1.4) * 0.55 + 0.25 * noise(p * 31.0) + 0.2 * detail;
		color *= mix(0.38, 1.0, smoothstep(0.24, 0.52, worn));
	} else {
		color *= (0.6 + 0.5 * large) * mix(1.0, detail, 0.5);
	}

	// Water darkens what it soaks and gathers in the low spots.
	float low = noise(p * 0.23 + 9.0) * 0.62 + noise(p * 0.9) * 0.28 + noise(p * 3.7) * 0.10;
	float puddle = smoothstep(0.58, 0.74, low + 0.10 * (soak - 0.6)) * smoothstep(0.2, 0.8, soak) * flat_ground;
	float film = soak * flat_ground * (0.75 + 0.25 * large);
	color *= 1.0 - 0.38 * film - 0.12 * puddle;
	shine = mix(shine, mix(0.20, 0.03, mirrors) + mix(0.22, 0.13, mirrors) * grain, film);
	shine = mix(shine, mix(0.15, 0.04, mirrors), puddle);

	ALBEDO = color;
	ROUGHNESS = shine;
	SPECULAR = 0.5;
	NORMAL_MAP = relief;
	NORMAL_MAP_DEPTH = bumps * mix(1.0, mix(0.35, 0.2, mirrors), film) * (1.0 - 0.9 * puddle) * (1.0 - distant) * flat_ground;

	vec3 glow = vec3(0.0);
	if (film > 0.05 && lamp_power > 0.0) {
		// The image of each lamp on the wet road, stretched towards the viewer
		// and broken up by the stones.
		vec3 eye = normalize(CAMERA_POSITION_WORLD - at);
		vec2 ripple = (relief.xy - 0.5) * mix(0.34, 0.10, puddle) * (1.0 - distant);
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
		vec2 light = texture(lamp_map, (at.xz - lamp_area.xy) / lamp_area.zw).rg;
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
			glow += color * vec3(1.0, 0.92, 0.78) * beam * beam_at.w * mix(1.0, 0.6, film);
		}
	}
	EMISSION = glow;
}
