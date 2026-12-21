// Wet asphalt patch: dark, glossy, low grip (dc_grip on the body).
shader_type spatial;

void fragment() {
	ALBEDO = vec3(0.06, 0.065, 0.07);
	METALLIC = 0.0;
	ROUGHNESS = 0.08;
	SPECULAR = 0.7;
}
