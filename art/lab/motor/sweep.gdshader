shader_type spatial;

void fragment() {
	vec2 floor_point = (INV_VIEW_MATRIX * vec4(VERTEX, 1.)).xz;
	float distance_m = length(floor_point);
	vec2 local = abs(floor_point - vec2(0., -.09));
	float body = 1. - smoothstep(.4, 1.42, length(max(local - vec2(.26, .99), vec2(0.)) * vec2(1.25, 1.)));
	float wheel = 1. - smoothstep(.025, .295, length((abs(floor_point)-vec2(.732,1.245)) * vec2(.81, 1.12)));
	float shade = (1. - .86 * body) * (1. - .97 * wheel);
	vec3 slate = vec3(.14, .153, .176) * (.19 + .81 * exp(-.036 * distance_m * distance_m));
	float horizon = smoothstep(4., 12., distance_m);
	EMISSION = vec3(.043, .052, .067) * horizon;
	ALBEDO = slate * shade * (1. - horizon);
	ROUGHNESS = .55;
	SPECULAR = .2 * shade * (1. - horizon);
}
