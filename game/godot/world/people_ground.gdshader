// The soft shade under each person, which ties them to the pavement.
shader_type spatial;
render_mode unshaded, blend_mix, depth_draw_never, cull_disabled, shadows_disabled;

uniform float night = 1.0;

void fragment() {
	vec2 p = (UV - 0.5) * 2.0;
	float feet = exp(-dot(p * vec2(2.9, 2.6), p * vec2(2.9, 2.6)));
	float body = exp(-dot(p, p) * 3.2) * (1.0 - smoothstep(0.7, 1.0, length(p)));
	ALBEDO = vec3(0.0);
	ALPHA = clamp(feet * 0.55 + body * mix(0.22, 0.30, night), 0.0, 0.8);
}
