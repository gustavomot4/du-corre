// The paving of Pátio do Colégio: pale granite slabs between bands of small dark
// stones, along the front of the college and across it. The plan is in
// tools/osm-import/src/college.rs: change both together. From photographs that were
// only looked at (docs/mapa.md).
// For ground.gdshader, after its `hash`, `noise` and `within`.
const vec2 COLLEGE_CORNER = vec2(2363.9, -1454.5);
const vec2 COLLEGE_NORTH = vec2(-0.3865, -0.9223);
/// The first band out of the front, how far apart they are and half of one.
const vec4 COLLEGE_BANDS = vec4(4.6, 10.4, 0.55, 12.5);

// rgb = colour, a = shine.
vec4 college_square(vec2 p, float pixel, inout float height) {
	vec2 d = p - COLLEGE_CORNER;
	// North, and out of the front.
	vec2 q = vec2(dot(d, COLLEGE_NORTH), dot(d, vec2(COLLEGE_NORTH.y, -COLLEGE_NORTH.x)));
	float seen = 1.0 - smoothstep(0.02, 0.10, pixel);
	float far = 1.0 - smoothstep(0.10, 0.60, pixel);
	float long_band = abs(mod(q.y - COLLEGE_BANDS.x + COLLEGE_BANDS.y * 0.5, COLLEGE_BANDS.y) - COLLEGE_BANDS.y * 0.5);
	float cross_band = abs(mod(q.x + 5.2, COLLEGE_BANDS.w) - COLLEGE_BANDS.w * 0.5);
	float off = min(long_band, cross_band) - COLLEGE_BANDS.z;
	float band = within(off, 0.0, pixel);
	// Slabs, some pinker and some greyer, wet and dirty in patches.
	vec2 size = vec2(0.90, 0.60);
	vec2 c = q / size;
	c.x += 0.5 * mod(floor(c.y), 2.0);
	float slab = mix(hash(floor(c)), 0.5, 1.0 - far);
	vec3 color = mix(vec3(0.128, 0.119, 0.111), vec3(0.186, 0.173, 0.161), slab);
	color = mix(color, color * vec3(1.05, 0.97, 0.94), step(0.62, hash(floor(c) + 3.0)) * far);
	vec2 edge = (0.5 - abs(fract(c) - 0.5)) * size;
	float joint = seen * within(min(edge.x, edge.y), 0.005, pixel);
	color *= 1.0 - 0.45 * joint;
	// Small stones in rows.
	vec2 s = q / 0.075;
	s.x += 0.5 * mod(floor(s.y), 2.0);
	vec2 rim = 0.5 - abs(fract(s) - 0.5);
	float gap = seen * (1.0 - smoothstep(0.03, 0.14, pixel)) * within(min(rim.x, rim.y), 0.08, pixel / 0.075);
	vec3 dark = mix(vec3(0.040, 0.041, 0.042), vec3(0.074, 0.074, 0.073), mix(hash(floor(s)), 0.5, 1.0 - seen));
	dark *= 1.0 - 0.45 * gap;
	color = mix(color, dark, band);
	height -= mix(0.004 * joint, 0.006 * gap, band);
	color *= 0.80 + 0.36 * noise(p * 0.45) * (0.7 + 0.6 * noise(p * 2.1));
	return vec4(color, mix(0.62, 0.78, band));
}
