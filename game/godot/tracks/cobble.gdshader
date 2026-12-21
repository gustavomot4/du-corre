// Paralelepípedo: staggered granite blocks of 0.2 x 0.12 m.
shader_type spatial;

varying vec3 world_pos;

void vertex() {
	world_pos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 p = world_pos.xz / vec2(0.2, 0.12);
	p.x += step(1.0, mod(floor(p.y), 2.0)) * 0.5;
	vec2 cell = fract(p);
	float joint = step(0.08, cell.x) * step(0.1, cell.y);
	float tone = fract(sin(dot(floor(p), vec2(12.9898, 78.233))) * 43758.5453);
	vec3 stone = vec3(0.36, 0.35, 0.33) * (0.8 + 0.35 * tone);
	ALBEDO = mix(vec3(0.12, 0.11, 0.1), stone, joint);
	ROUGHNESS = 0.85;
}
