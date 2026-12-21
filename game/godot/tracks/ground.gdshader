// Test track floor: asphalt with a 1 m and 10 m grid, so speed and slides
// read clearly, plus a straight lane along -Z and a 60 m skidpad circle.
shader_type spatial;

uniform vec3 asphalt : source_color = vec3(0.16, 0.165, 0.17);
uniform vec3 fine_line : source_color = vec3(0.22, 0.225, 0.23);
uniform vec3 major_line : source_color = vec3(0.34, 0.345, 0.35);
uniform vec3 paint : source_color = vec3(0.86, 0.84, 0.78);
uniform vec3 lane : source_color = vec3(0.12, 0.122, 0.125);
uniform vec2 skidpad_center = vec2(150.0, -220.0);
uniform float skidpad_radius = 60.0;

varying vec3 world_pos;

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

// Anti-aliased line mask for a coordinate repeating every `spacing` metres.
float grid(vec2 p, float spacing, float width) {
	vec2 cell = abs(fract(p / spacing - 0.5) - 0.5) * spacing;
	vec2 aa = fwidth(p) * 0.75;
	vec2 mask = 1.0 - smoothstep(vec2(width) - aa, vec2(width) + aa, cell);
	return max(mask.x, mask.y);
}

float band(float d, float width) {
	float aa = fwidth(d) * 0.75;
	return 1.0 - smoothstep(width - aa, width + aa, abs(d));
}

void fragment() {
	vec2 p = world_pos.xz;
	vec3 color = asphalt;
	color = mix(color, fine_line, grid(p, 1.0, 0.02));
	color = mix(color, major_line, grid(p, 10.0, 0.06));

	// Straight lane: 8 m wide, from the start towards -Z.
	if (abs(p.x) < 4.0 && p.y < 40.0 && p.y > -1200.0) {
		color = lane;
		color = mix(color, paint, band(abs(p.x) - 3.8, 0.08));
		float dash = step(0.5, fract(p.y / 6.0));
		color = mix(color, paint, band(p.x, 0.07) * dash);
	}
	// Start line.
	color = mix(color, paint, band(p.y, 0.25) * step(abs(p.x), 4.0));

	// Skidpad ring.
	float ring = length(p - skidpad_center) - skidpad_radius;
	color = mix(color, paint, band(ring, 0.12));
	color = mix(color, paint, band(ring - 4.0, 0.08));

	ALBEDO = color;
	ROUGHNESS = 0.92;
}
