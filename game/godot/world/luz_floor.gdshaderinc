// The ground of the Pinacoteca de São Paulo and of the square over the metro at Luz:
// plain concrete cast in large squares, and the bays of the cars in front of the
// museum. Where it lies is in tools/osm-import/src/luz.rs, in whose plan it is drawn.
// For ground.gdshader, after its `hash`, `noise` and `within`.
const vec2 LUZ_CORNER = vec2(2167.955, -2522.447);
const vec2 LUZ_WEST = vec2(-0.962802, -0.27021);
const float LUZ_SLAB_M = 2.50;
const float LUZ_BAY_M = 2.50;
// Along the front of the museum, the bays, and the gate between them.
const vec4 LUZ_BAYS = vec4(-59.0, 4.0, -41.0, -36.2);
const vec2 LUZ_GATE = vec2(-34.0, -27.0);

// rgb = colour, a = shine.
vec4 luz_square(vec2 p, float pixel, inout float height) {
	vec2 d = p - LUZ_CORNER;
	vec2 q = vec2(dot(d, LUZ_WEST), dot(d, vec2(LUZ_WEST.y, -LUZ_WEST.x)));
	vec2 c = q / LUZ_SLAB_M;
	vec2 edge = (0.5 - abs(fract(c) - 0.5)) * LUZ_SLAB_M;
	float seen = 1.0 - smoothstep(0.03, 0.15, pixel);
	float joint = seen * within(min(edge.x, edge.y), 0.010, pixel);
	vec3 color = mix(vec3(0.132, 0.129, 0.120), vec3(0.186, 0.181, 0.168), hash(floor(c)));
	color *= 0.72 + 0.38 * noise(p * 0.30) + 0.16 * noise(p * 2.4);
	// Oil under the engines, and rain that never quite leaves the joints.
	color *= 1.0 - 0.35 * smoothstep(0.70, 0.86, noise(p * 0.9 + 31.0));
	color *= 1.0 - 0.55 * joint;
	height -= 0.006 * joint;
	bool bays = q.x > LUZ_BAYS.x && q.x < LUZ_BAYS.y && q.y > LUZ_BAYS.z && q.y < LUZ_BAYS.w;
	if (bays && (q.x < LUZ_GATE.x || q.x > LUZ_GATE.y)) {
		float off = abs(fract((q.x - LUZ_BAYS.x) / LUZ_BAY_M + 0.5) - 0.5) * LUZ_BAY_M;
		float worn = 0.35 + 0.65 * smoothstep(0.25, 0.60, noise(p * 3.1));
		color = mix(color, vec3(0.430, 0.425, 0.405), 0.85 * worn * within(off, 0.055, pixel));
	}
	return vec4(color, 0.82);
}
