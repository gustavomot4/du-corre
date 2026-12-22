// The lit face of a street lamp. The instance colour (dc-bridge, world.rs) says
// whether it is a sodium one.
shader_type spatial;

uniform float power = 0.0;
uniform vec3 led_color : source_color = vec3(0.80, 0.89, 1.0);
uniform vec3 sodium_color : source_color = vec3(1.0, 0.62, 0.27);

varying flat float sodium;

void vertex() {
	sodium = COLOR.g;
}

void fragment() {
	ALBEDO = vec3(0.6);
	ROUGHNESS = 0.3;
	EMISSION = mix(led_color, sodium_color, sodium) * power;
}
