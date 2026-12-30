// Largo São Bento: small red tiles along the monastery and the church, and grey slabs
// with lines of the same red over the rest. From photographs that were only looked at
// (docs/mapa.md); where it lies is in tools/osm-import/src/bento.rs, in whose plan it
// is drawn. The slabs are the ones of `BENTO_FLOOR`, in bento_looks.gdshaderinc.
// For ground.gdshader, after its `hash`, `noise` and `within`.
const vec2 BENTO_CORNER = vec2(2187.918, -1966.456);
const vec2 BENTO_ALONG = vec2(0.891725, 0.452577);
const float BENTO_RED_M = 9.4;

// rgb = colour, a = shine.
vec4 bento_square(vec2 p, float pixel, inout float height) {
	vec2 d = p - BENTO_CORNER;
	vec2 q = vec2(dot(d, BENTO_ALONG), dot(d, vec2(BENTO_ALONG.y, -BENTO_ALONG.x)));
	bool red = q.y > -BENTO_RED_M;
	vec2 size = red ? vec2(0.24, 0.12) : vec2(0.90, 0.60);
	vec2 c = q / size;
	c.x += 0.5 * mod(floor(c.y), 2.0);
	vec2 edge = (0.5 - abs(fract(c) - 0.5)) * size;
	float seen = 1.0 - smoothstep(0.02, red ? 0.06 : 0.12, pixel);
	float joint = seen * within(min(edge.x, edge.y), red ? 0.004 : 0.006, pixel);
	float luck = mix(0.5, hash(floor(c)), seen);
	vec3 clay = mix(vec3(0.180, 0.078, 0.066), vec3(0.250, 0.118, 0.098), luck);
	vec3 slab = mix(vec3(0.150, 0.148, 0.142), vec3(0.205, 0.202, 0.192), luck);
	float across = abs(fract(q.x / 7.46 + 0.5) - 0.5) * 7.46;
	float along = abs(fract(q.y / 7.46 + 0.5) - 0.5) * 7.46;
	float band = max(within(across, 0.22, pixel), within(along, 0.22, pixel));
	vec3 color = red ? mix(clay, vec3(0.275, 0.165, 0.145), 0.7 * within(across, 0.12, pixel)) : mix(slab, clay * 1.1, band);
	color *= 1.0 - 0.4 * joint;
	height -= 0.003 * joint;
	color *= 0.78 + 0.34 * noise(p * 0.35) + 0.12 * noise(p * 2.0);
	return vec4(color, red ? 0.72 : 0.80);
}
