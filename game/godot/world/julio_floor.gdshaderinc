// The pavement in front of Estação Júlio Prestes: dark red slabs between bands of
// grey. From photographs that were only looked at (docs/mapa.md); where it lies is in
// tools/osm-import/src/julio.rs, in whose plan it is drawn.
// For ground.gdshader, after its `hash`, `noise` and `within`.
const vec2 JULIO_CORNER = vec2(1562.3, -2643.7);
const vec2 JULIO_ALONG = vec2(0.56992, 0.82170);
const float JULIO_BAY_M = 5.545;

// rgb = colour, a = shine.
vec4 julio_square(vec2 p, float pixel, inout float height) {
	vec2 d = p - JULIO_CORNER;
	vec2 q = vec2(dot(d, JULIO_ALONG), dot(d, vec2(JULIO_ALONG.y, -JULIO_ALONG.x)));
	float across = abs(fract((q.x - 17.0) / JULIO_BAY_M + 0.5) - 0.5) * JULIO_BAY_M;
	float along = abs(fract(q.y / 9.0 + 0.5) - 0.5) * 9.0;
	float band = max(within(across, 0.45, pixel), within(along, 0.45, pixel));
	vec2 c = q / vec2(0.60, 0.40);
	c.x += 0.5 * mod(floor(c.y), 2.0);
	vec2 edge = (0.5 - abs(fract(c) - 0.5)) * vec2(0.60, 0.40);
	float seen = 1.0 - smoothstep(0.02, 0.10, pixel);
	float joint = seen * within(min(edge.x, edge.y), 0.006, pixel);
	float luck = mix(0.5, hash(floor(c)), seen);
	vec3 red = mix(vec3(0.078, 0.050, 0.043), vec3(0.116, 0.078, 0.067), luck);
	vec3 grey = mix(vec3(0.116, 0.114, 0.108), vec3(0.158, 0.155, 0.147), luck);
	vec3 color = mix(red, grey, band) * (1.0 - 0.45 * joint);
	height -= 0.004 * joint;
	color *= 0.76 + 0.36 * noise(p * 0.35) + 0.12 * noise(p * 2.0);
	return vec4(color, mix(0.62, 0.74, band));
}
