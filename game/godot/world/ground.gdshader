// Streets, sidewalks, lots, grass and water of the generated map. Everything is
// drawn from the world position, so blocks join without seams. `lamp_map` holds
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

void fragment() {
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
		color = stone * tint / 0.098;
		color *= 0.70 + 0.5 * large;
		// Trenches patched by the water company.
		vec2 cell = floor(p / vec2(11.0, 8.0));
		vec2 q = fract(p / vec2(11.0, 8.0)) - vec2(0.5) + (vec2(hash(cell + 8.0), hash(cell + 5.0)) - 0.5) * 0.4;
		vec2 size = vec2(0.10, 0.12) + 0.12 * vec2(hash(cell), hash(cell + 1.0));
		float patched = step(0.80, hash(cell + 3.0));
		float rim = max(abs(q.x) - size.x, abs(q.y) - size.y) * 9.0 + (noise(p * 6.0) - 0.5) * 0.08;
		color *= mix(1.0, 0.72, patched * (1.0 - smoothstep(-0.03, 0.03, rim)));
		color *= mix(1.0, 0.65, patched * (1.0 - smoothstep(0.02, 0.09, abs(rim))) * (1.0 - distant));
		// Oil and rubber in blotches.
		color *= 1.0 - 0.28 * smoothstep(0.55, 0.8, noise(p * vec2(0.45, 0.37) + 71.0));
		shine = 0.52 + 0.4 * grain;
	} else if (kind == COBBLE) {
		vec2 q = p / vec2(0.2, 0.12);
		q.x += step(1.0, mod(floor(q.y), 2.0)) * 0.5;
		vec2 c = fract(q);
		float joint = step(0.08, c.x) * step(0.1, c.y);
		float block = (0.7 + 0.45 * hash(floor(q))) * mix(1.0, detail, 0.4);
		color *= mix(mix(0.3, block, joint), 0.82, distant);
	} else if (kind == SIDEWALK) {
		// Concrete slabs, each cast on its own day, some already replaced.
		float slab = hash(floor(p / 1.5));
		color *= (0.68 + 0.22 * slab + 0.3 * large) * mix(1.0, detail, 0.5);
		color *= 1.0 - 0.3 * smoothstep(0.6, 0.85, noise(p * 0.8 + 13.0));
		color *= 1.0 - 0.55 * grid_lines(p, vec2(1.5), 0.012);
	} else if (kind == KERB) {
		color *= (0.75 + 0.35 * large) * mix(1.0, detail, 0.4);
	} else if (kind == LOT) {
		color *= (0.55 + 0.7 * large) * mix(1.0, detail, 0.5);
		color *= 1.0 - 0.25 * grid_lines(p, vec2(4.0), 0.015);
		soak *= 0.7;
	} else if (kind == GRASS) {
		float blades = mix(layers(p * vec2(9.0, 7.0)), 0.5, distant);
		color *= 0.35 + 0.9 * blades + 0.4 * large;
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
	float puddle = smoothstep(0.60, 0.70, low + 0.10 * (soak - 0.6)) * smoothstep(0.2, 0.8, soak) * flat_ground;
	float film = soak * flat_ground * (0.75 + 0.25 * large);
	color *= 1.0 - 0.38 * film - 0.12 * puddle;
	shine = mix(shine, 0.20 + 0.22 * grain, film);
	shine = mix(shine, 0.07, puddle);

	ALBEDO = color;
	ROUGHNESS = shine;
	SPECULAR = 0.5;
	NORMAL_MAP = relief;
	NORMAL_MAP_DEPTH = bumps * mix(1.0, 0.35, film) * (1.0 - 0.9 * puddle) * (1.0 - distant) * flat_ground;

	vec3 glow = vec3(0.0);
	if (film > 0.05 && lamp_power > 0.0) {
		// The image of each lamp on the wet road, stretched towards the viewer
		// and broken up by the stones.
		vec3 eye = normalize(CAMERA_POSITION_WORLD - at);
		vec2 ripple = (relief.xy - 0.5) * mix(0.34, 0.10, puddle) * (1.0 - distant);
		vec3 ray = reflect(-eye, normalize(vec3(ripple.x, 1.0, ripple.y)));
		float spread = mix(0.0019, 0.00055, puddle);
		vec3 mirrored = vec3(0.0);
		for (int i = 0; i < glint_count; i++) {
			vec3 diff = normalize(glint_at[i].xyz - at) - ray;
			float error = dot(diff.xz, diff.xz) + diff.y * diff.y * 0.17;
			float lobe = spread / (spread + error);
			mirrored += glint_color[i] * glint_at[i].w * lobe * lobe;
		}
		glow = mirrored * film * film * mix(0.30, 0.95, puddle);
	}
	if (lamp_power > 0.0) {
		vec2 light = texture(lamp_map, (at.xz - lamp_area.xy) / lamp_area.zw).rg;
		glow += color * (led_color * light.r + sodium_color * light.g) * lamp_power * smoothstep(lamp_fade.x, lamp_fade.y, range);
	}
	EMISSION = glow;
}
