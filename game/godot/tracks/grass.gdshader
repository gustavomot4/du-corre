// Grass for the ground and the embankments, with a faint 10 m grid so speed
// still reads off the road.
shader_type spatial;
render_mode cull_disabled;

uniform vec3 grass : source_color = vec3(0.2, 0.3, 0.14);
uniform vec3 grid_tint : source_color = vec3(0.24, 0.34, 0.17);

varying vec3 world_pos;

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 p = world_pos.xz;
	vec2 cell = abs(fract(p / 10.0 - 0.5) - 0.5) * 10.0;
	vec2 aa = fwidth(p);
	vec2 line = 1.0 - smoothstep(vec2(0.08) - aa, vec2(0.08) + aa, cell);
	float noise = fract(sin(dot(floor(p * 2.0), vec2(12.9898, 78.233))) * 43758.5453);
	ALBEDO = mix(grass * (0.9 + 0.2 * noise), grid_tint, max(line.x, line.y));
	ROUGHNESS = 1.0;
}
