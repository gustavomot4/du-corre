// Streets, sidewalks, lots, grass and water of the generated map. Everything is
// drawn from the world position, so blocks join without seams and there is
// nothing to download. `lamp_map` holds the light of every street lamp of the
// city on the ground (r = white LED, g = sodium); near the camera real lights
// take over.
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
uniform sampler2D lamp_map : filter_linear, repeat_disable, hint_default_black;
/// World x and z of the lamp map's corner, and its size in metres.
uniform vec4 lamp_area = vec4(0.0, 0.0, 1.0, 1.0);
uniform vec3 led_color : source_color = vec3(0.80, 0.89, 1.0);
uniform vec3 sodium_color : source_color = vec3(1.0, 0.62, 0.27);
uniform float lamp_power = 0.0;
/// Street lamps mirrored in the water film: position and share, colour.
uniform vec4 glint_at[24];
uniform vec3 glint_color[24];
uniform int glint_count = 0;

varying vec3 at;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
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

// A line of the given width on every multiple of `step_m`, without shimmer.
float grid(vec2 p, vec2 step_m, float width) {
	vec2 d = abs(fract(p / step_m - 0.5) - 0.5) * step_m;
	vec2 aa = fwidth(p) + 0.0001;
	vec2 line = 1.0 - smoothstep(vec2(width) - aa, vec2(width) + aa, d);
	line *= clamp(vec2(width * 3.0) / aa, 0.0, 1.0);
	return max(line.x, line.y);
}

void fragment() {
	vec2 p = at.xz;
	float far_away = smoothstep(25.0, 90.0, length(VERTEX));
	float large = layers(p * 0.11);
	float fine = mix(hash(floor(p * 55.0)), 0.5, smoothstep(4.0, 22.0, length(VERTEX)));
	vec3 color = tint;
	float shine = rough;
	float soak = wetness;

	if (kind == ASPHALT) {
		color *= 0.78 + 0.34 * large + 0.16 * (fine - 0.5);
		// Trenches patched by the water company, and the cracks around them.
		vec2 cell = floor(p / vec2(9.0, 7.0));
		vec2 inside_cell = fract(p / vec2(9.0, 7.0));
		float patched = step(0.86, hash(cell + 3.0));
		vec2 edge = smoothstep(vec2(0.2), vec2(0.215), inside_cell) * smoothstep(vec2(0.2), vec2(0.215), 1.0 - inside_cell);
		color *= mix(1.0, 0.72, patched * edge.x * edge.y * (1.0 - 0.5 * far_away));
		float crack = abs(noise(p * 0.9 + 40.0) - 0.5);
		color *= mix(1.0, 0.7, (1.0 - smoothstep(0.0, 0.012, crack)) * step(0.45, large) * (1.0 - far_away));
	} else if (kind == COBBLE) {
		vec2 q = p / vec2(0.2, 0.12);
		q.x += step(1.0, mod(floor(q.y), 2.0)) * 0.5;
		vec2 c = fract(q);
		float joint = step(0.08, c.x) * step(0.1, c.y);
		float stone = 0.75 + 0.4 * hash(floor(q));
		color *= mix(mix(0.35, stone, joint), 0.85, far_away);
	} else if (kind == SIDEWALK) {
		// Concrete slabs, each cast on its own day.
		float slab = hash(floor(p / 1.5));
		color *= 0.72 + 0.2 * slab + 0.25 * large + 0.1 * (fine - 0.5);
		color *= 1.0 - 0.5 * grid(p, vec2(1.5), 0.012);
	} else if (kind == KERB) {
		color *= 0.8 + 0.3 * large;
	} else if (kind == LOT) {
		color *= 0.65 + 0.6 * large;
		color *= 1.0 - 0.25 * grid(p, vec2(4.0), 0.015);
		soak *= 0.6;
	} else if (kind == GRASS) {
		float blades = layers(p * 3.1);
		color *= 0.5 + 0.7 * blades + 0.35 * large;
		soak *= 0.25;
	} else if (kind == WATER) {
		shine = 0.06;
		soak = 0.0;
		NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(noise(p * 1.7 + TIME * 0.4) - 0.5, 0.0, noise(p * 1.9 - TIME * 0.3) - 0.5, 0.0)).xyz * 0.12);
	} else if (kind == MARKING) {
		// Paint that traffic has been wearing off for years.
		color = COLOR.rgb * tint;
		float worn = layers(p * 1.9);
		color *= 0.55 + 0.5 * smoothstep(0.25, 0.7, worn);
	} else {
		color *= 0.7 + 0.45 * large;
	}

	// Water darkens what it soaks and gathers in the low spots.
	float puddle = smoothstep(0.56, 0.68, noise(p * 0.21 + 9.0) * 0.7 + noise(p * 0.9) * 0.3) * soak;
	puddle *= smoothstep(0.85, 0.97, (INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).y);
	color *= mix(1.0, 0.55, soak);
	shine = mix(shine, 0.32 + 0.12 * large, soak);
	shine = mix(shine, 0.04, puddle);

	vec3 glow_wet = vec3(0.0);
	ALBEDO = color;
	ROUGHNESS = shine;
	SPECULAR = mix(0.4, 0.6, soak);

	if (soak > 0.05 && lamp_power > 0.0) {
		// After art/lab/wet.gdshader: the reflection of each lamp, stretched
		// towards the viewer by the small ripples of the wet road.
		vec3 eye = normalize(CAMERA_POSITION_WORLD - at);
		vec2 ripple = (vec2(noise(p * 9.0), noise(p * 9.0 + 31.0)) - 0.5) * mix(0.10, 0.02, puddle) * (1.0 - far_away);
		vec3 ray = reflect(-eye, normalize(vec3(ripple.x, 1.0, ripple.y)));
		float spread = mix(0.0020, 0.0005, puddle);
		vec3 mirrored = vec3(0.0);
		for (int i = 0; i < glint_count; i++) {
			vec3 diff = normalize(glint_at[i].xyz - at) - ray;
			float error = dot(diff.xz, diff.xz) + diff.y * diff.y * 0.10;
			float lobe = spread / (spread + error);
			mirrored += glint_color[i] * glint_at[i].w * lobe * lobe;
		}
		glow_wet = mirrored * soak * soak * mix(0.5, 1.5, puddle) * lamp_power;
	}
	EMISSION = glow_wet;

	if (lamp_power > 0.0) {
		vec2 light = texture(lamp_map, (p - lamp_area.xy) / lamp_area.zw).rg;
		vec3 glow = led_color * light.r + sodium_color * light.g;
		// Within reach of the real lights the map fades out: see street_lights.gd.
		EMISSION += color * glow * lamp_power * smoothstep(38.0, 62.0, length(VERTEX));
	}
}
