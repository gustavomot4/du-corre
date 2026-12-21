// Circuit asphalt. UV.x runs across the road (0 left edge, 1 right edge),
// UV.y along it in tens of metres.
shader_type spatial;
render_mode cull_disabled;

uniform vec3 asphalt : source_color = vec3(0.15, 0.155, 0.16);
uniform vec3 paint : source_color = vec3(0.86, 0.84, 0.78);

float band(float d, float width) {
	float aa = fwidth(d) * 0.75;
	return 1.0 - smoothstep(width - aa, width + aa, abs(d));
}

void fragment() {
	vec3 color = asphalt;
	// Edge lines 0.25 m in from each side of a 10 m road.
	color = mix(color, paint, band(UV.x - 0.03, 0.008));
	color = mix(color, paint, band(UV.x - 0.97, 0.008));
	// Dashed centre line: 3 m paint, 3 m gap.
	float dash = step(0.5, fract(UV.y * 10.0 / 6.0));
	color = mix(color, paint, band(UV.x - 0.5, 0.006) * dash);
	ALBEDO = color;
	ROUGHNESS = 0.9;
}
