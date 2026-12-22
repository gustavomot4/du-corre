// Tree trunks: bark cracked along the grain, darker near the ground, lit from
// afar by the lamp map like the leaves.
shader_type spatial;

uniform sampler2D lamp_map : filter_linear, repeat_disable, hint_default_black;
uniform vec4 lamp_area = vec4(0.0, 0.0, 1.0, 1.0);
uniform vec3 led_color : source_color = vec3(0.86, 0.93, 1.0);
uniform vec3 sodium_color : source_color = vec3(1.0, 0.69, 0.35);
uniform float lamp_power = 0.0;
uniform vec2 lamp_fade = vec2(40.0, 62.0);
uniform float wetness = 0.0;

varying vec3 local;
varying flat vec3 lamps;

void vertex() {
	local = VERTEX;
	vec2 root = MODEL_MATRIX[3].xz;
	vec2 light = textureLod(lamp_map, (root - lamp_area.xy) / lamp_area.zw, 0.0).rg;
	lamps = (led_color * light.r + sodium_color * light.g) * lamp_power;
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

void fragment() {
	vec2 grain = vec2((local.x + local.z * 1.31) * 34.0, local.y * 5.0);
	float cracks = noise(grain) * 0.6 + noise(grain * 2.3 + 7.0) * 0.4;
	vec3 color = mix(vec3(0.045, 0.034, 0.025), vec3(0.20, 0.165, 0.125), smoothstep(0.25, 0.75, cracks));
	// Lichen on the older parts, soil splashed at the foot.
	color = mix(color, vec3(0.17, 0.19, 0.14), 0.4 * smoothstep(0.55, 0.8, noise(local.xy * 4.0 + local.z * 3.0)));
	color *= mix(0.55, 1.0, smoothstep(0.0, 0.5, local.y));
	ALBEDO = color * mix(1.0, 0.7, wetness);
	ROUGHNESS = mix(0.95, 0.7, wetness);
	EMISSION = ALBEDO * lamps * 0.45 * exp(-local.y * 0.1) * smoothstep(lamp_fade.x, lamp_fade.y, length(VERTEX));
}
