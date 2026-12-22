// Darkens the road under a sliding tyre. Multiplying keeps the road's own
// light, wet shine and colour, by day and at night, without lighting the mark.
shader_type spatial;
render_mode unshaded, blend_mul, depth_draw_never, cull_disabled, fog_disabled, shadows_disabled;

// Rubber on hard ground and bare earth on grass (COLOR.r picks).
uniform vec3 rubber : source_color = vec3(0.36, 0.36, 0.38);
uniform vec3 earth : source_color = vec3(0.62, 0.52, 0.42);
uniform float fade_from_m = 55.0;
uniform float fade_to_m = 130.0;

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = smoothstep(0.0, 1.0, fract(p));
	return mix(
		mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
		mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x),
		f.y);
}

void fragment() {
	float across = abs(UV.x);
	// The shoulders of the tread press harder than its middle.
	float profile = (1.0 - smoothstep(0.78, 1.0, across)) * mix(0.72, 1.0, smoothstep(0.2, 0.7, across));
	float ribs = 0.86 + 0.14 * smoothstep(-0.3, 0.3, sin(UV.x * 15.0));
	float streaks = mix(0.62, 1.0, noise(vec2(UV.x * 9.0, UV.y * 1.3)));
	float grain = mix(0.8, 1.0, noise(vec2(UV.x * 26.0, UV.y * 34.0)));
	float amount = COLOR.a * profile * ribs * streaks * grain;
	// A multiplied pixel would darken the fog in front of it too.
	amount *= 1.0 - smoothstep(fade_from_m, fade_to_m, -VERTEX.z);
	ALBEDO = mix(vec3(1.0), mix(rubber, earth, COLOR.r), clamp(amount, 0.0, 1.0));
}
