// Zebra kerb: red and white blocks, 2 m each.
shader_type spatial;
render_mode cull_disabled;

void fragment() {
	float block = step(0.5, fract(UV.y * 10.0 / 4.0));
	ALBEDO = mix(vec3(0.75, 0.08, 0.06), vec3(0.9, 0.9, 0.88), block);
	ROUGHNESS = 0.7;
}
