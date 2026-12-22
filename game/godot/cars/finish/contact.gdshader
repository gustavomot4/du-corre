shader_type spatial;
render_mode unshaded, depth_draw_never, fog_disabled;

void fragment() {
	vec2 p = (UV - .5) * vec2(3.1, 5.2);
	vec2 corner = abs(p) - vec2(.732, 1.245);
	float tires = 1. - smoothstep(.055, .31, length(corner * vec2(1., .85)));
	float body = length(max(abs(p - vec2(0., -.095)) - vec2(.49, 1.43), 0.));
	float shade = 1. - smoothstep(0., .78, body);
	ALBEDO = vec3(.001, .0015, .003);
	ALPHA = 1. - (1. - .8 * shade) * (1. - .96 * tires);
}
