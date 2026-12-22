// The lit face of a street lamp. The instance colour (dc-bridge, world.rs) says
// whether it is a sodium one.
shader_type spatial;

uniform float power = 0.0;
uniform vec3 led_color : source_color = vec3(0.80, 0.90, 1.0);
/// Deeper than the light it gives: the bright lens would wash out to white.
uniform vec3 sodium_color : source_color = vec3(1.0, 0.56, 0.16);

varying flat float sodium;

void vertex() {
	sodium = COLOR.g;
}

void fragment() {
	ALBEDO = vec3(0.6);
	ROUGHNESS = 0.3;
	EMISSION = mix(led_color, sodium_color * 0.55, sodium) * power;
}
