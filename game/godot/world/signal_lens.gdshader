// The three lenses of a traffic light, on one quad: UV.y runs from red (0) to
// green (1). Crossing directions (instance colour g) take turns.
shader_type spatial;

uniform float cycle_s = 44.0;
uniform float power = 5.0;
// The clock the traffic obeys; without traffic it is the shader's own time.
uniform float clock_s = -1.0;

varying flat float turn;

void vertex() {
	turn = COLOR.g;
}

void fragment() {
	float now = clock_s < 0.0 ? TIME : clock_s;
	float t = fract(now / cycle_s + turn * 0.5) * cycle_s;
	float half_cycle = cycle_s * 0.5;
	// Green, 3.5 s of yellow, then red with 1.5 s in which nobody goes.
	float state = t < half_cycle - 5.0 ? 2.0 : (t < half_cycle - 1.5 ? 1.0 : 0.0);
	float lens = floor(UV.y * 3.0);
	vec2 p = vec2((UV.x - 0.5) * 1.15, fract(UV.y * 3.0) - 0.5);
	float disc = 1.0 - smoothstep(0.38, 0.42, length(p));
	vec3 color = lens < 0.5 ? vec3(1.0, 0.035, 0.02) : (lens < 1.5 ? vec3(1.0, 0.42, 0.02) : vec3(0.02, 1.0, 0.36));
	float on = step(abs(lens - state), 0.25);
	ALBEDO = mix(vec3(0.012), color * 0.05, disc);
	ROUGHNESS = 0.35;
	EMISSION = color * disc * on * power;
}
