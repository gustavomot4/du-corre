// The paving of Praça Antônio Prado: small pale stones, and a grid of grey granite
// slabs over them that goes by the front of the Edifício Altino Arantes. From
// photographs that were only looked at (docs/mapa.md); where it lies is in
// tools/osm-import/src/old_town.rs.
// For ground.gdshader, after its `hash`, `noise` and `within`.
const vec2 PRADO_CORNER = vec2(2233.2, -1749.4);
const vec2 PRADO_ALONG = vec2(-0.6797, 0.7335);
const float PRADO_GRID_M = 4.20;

// rgb = colour, a = shine.
vec4 prado_square(vec2 p, float pixel, inout float height) {
	vec2 d = p - PRADO_CORNER;
	vec2 q = vec2(dot(d, PRADO_ALONG), dot(d, vec2(-PRADO_ALONG.y, PRADO_ALONG.x)));
	float seen = 1.0 - smoothstep(0.02, 0.10, pixel);
	float close = 1.0 - smoothstep(0.012, 0.045, pixel);
	vec2 cell = abs(fract(q / PRADO_GRID_M) - 0.5) * PRADO_GRID_M;
	float off = 0.5 * PRADO_GRID_M - max(cell.x, cell.y) - 0.30;
	float band = within(off, 0.0, pixel);
	// The slabs of the grid, each sawn a little apart from the next.
	vec2 c = q / vec2(0.60, 0.60);
	vec2 edge = (0.5 - abs(fract(c) - 0.5)) * 0.60;
	vec3 slab = mix(vec3(0.112, 0.112, 0.114), vec3(0.158, 0.158, 0.159), mix(hash(floor(c) + 7.0), 0.5, 1.0 - seen));
	float joint = seen * within(min(edge.x, edge.y), 0.006, pixel);
	slab *= 1.0 - 0.45 * joint;
	// Limestone broken by hand, no two alike; here and there one of basalt.
	vec2 s = q / 0.065 + 0.25 * vec2(noise(q * 9.0), noise(q * 9.0 + 5.0));
	s.x += 0.5 * mod(floor(s.y), 2.0);
	vec2 rim = 0.5 - abs(fract(s) - 0.5);
	float gap = close * within(min(rim.x, rim.y), 0.07, pixel / 0.065);
	vec3 pale = mix(vec3(0.190, 0.182, 0.165), vec3(0.280, 0.269, 0.246), mix(hash(floor(s)), 0.5, 1.0 - close));
	pale = mix(pale, vec3(0.110, 0.108, 0.104), step(0.985, hash(floor(s) + 9.0)) * close);
	pale *= 1.0 - 0.45 * gap;
	vec3 color = mix(pale, slab, band);
	height -= mix(0.005 * gap, 0.004 * joint, band);
	// Trodden, spilt on and patched with cement.
	color *= 0.74 + 0.40 * noise(p * 0.40) * (0.7 + 0.6 * noise(p * 1.9));
	color = mix(color, vec3(0.165, 0.161, 0.153), 0.60 * smoothstep(0.80, 0.84, noise(p * 0.55 + 20.0)) * (1.0 - band));
	return vec4(color, mix(0.80, 0.64, band));
}
