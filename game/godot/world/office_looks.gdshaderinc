// The glass of the offices of the Avenida Faria Lima and the Marginal, by the
// number of the landmark in tools/osm-import/src/landmarks.rs: change both
// together. After landmark_looks.gdshaderinc.
const int FIRST_OFFICE = 110;
const int OFFICE_GATE = 110;
const int OFFICE_CRYSTAL = 111;
const int OFFICE_STEEL = 112;
const int OFFICE_COLUMN = 113;

Wall office_wall(int which, vec2 m, vec3 ray, vec3 outside, vec2 aa, float stain) {
	float pixel = max(aa.x, aa.y);
	float s = float(which) + 40.0;
	Wall w;
	w.metal = 0.0;
	w.glow = vec3(0.0);
	if (which == OFFICE_COLUMN) {
		// Sheets of aluminium bent round, with a thin strip of glass at each floor.
		float storey = 3.9;
		float level = floor(m.y / storey);
		float q = m.y - level * storey;
		float strip = box(vec2(0.0, q), vec2(-1.0, 1.35), vec2(1.0, 2.55), aa);
		float joint = max(lines(m.x, 1.3, 0.02, pixel), lines(m.y, storey * 0.5, 0.02, pixel));
		vec4 city = mirrored_city(reflect(ray, outside), m.y);
		vec3 sheet = vec3(0.40, 0.42, 0.45) * (0.92 + 0.10 * hash(floor(vec2(m.x / 1.3, m.y / storey * 2.0)))) * stain;
		vec3 glass = vec3(0.05, 0.075, 0.10) + city.rgb * city.a * 0.4 * (1.0 - night);
		w.tone = mix(sheet * (1.0 - 0.45 * joint), glass, strip);
		w.shine = mix(0.34, 0.08, strip);
		w.metal = mix(0.55, 0.35, strip);
		float lit = step(hash(vec2(level, 7.0)), 0.6);
		w.glow = vec3(0.80, 0.92, 1.0) * night * strip * lit * 0.45;
		return w;
	}
	bool gate = which == OFFICE_GATE;
	bool steel = which == OFFICE_STEEL;
	float foot = steel ? 8.0 : (gate ? 6.0 : 7.5);
	float storey = steel ? 3.9 : (gate ? 4.0 : 4.35);
	float module = steel ? 1.35 : (gate ? 1.25 : 1.5);
	float wide = module * 4.0;
	float level = floor((m.y - foot) / storey);
	bool lobby = level < 0.0;
	vec2 q = vec2(mod(m.x, wide), lobby ? max(m.y, 0.0) : m.y - foot - level * storey);
	vec2 room = vec2(floor(m.x / wide), level);
	float blur = smoothstep(0.3, 1.0, pixel);
	float busy = hash(vec2(level, s)) < 0.45 ? 0.62 : 0.12;
	float lit = night * (lobby ? 0.9 : step(hash(room + s), busy) * mix(0.25, 0.6, hash(room + s + 3.0)));
	// Little of it comes out through a mirror.
	lit *= gate ? 0.30 : 0.55;
	vec3 tint = gate ? vec3(0.055, 0.062, 0.070) : (steel ? vec3(0.07, 0.08, 0.09) : vec3(0.27, 0.36, 0.43));
	float coat = lobby ? 0.10 : (gate ? 0.80 : (steel ? 0.35 : 0.62));
	Wall glass = pane_of(ray, outside, q, vec2(wide, lobby ? foot : storey), room, m.y, tint, coat, lit, vec3(1.0, 0.93, 0.80), true, blur);
	// The sheets are never quite flat: each one mirrors a little of its own.
	vec2 sheet = floor(vec2(m.x / module, (m.y - foot) / storey));
	glass.tone *= (0.90 + 0.18 * hash(sheet + s) * (1.0 - blur)) * (gate ? 0.55 : 1.0);
	float post = lines(m.x, module, gate ? 0.025 : 0.05, pixel);
	float slab = lobby ? step(foot - 0.5, m.y) : within(q.y, 0.05, pixel);
	if (steel) {
		// A band of aluminium under the glass of each floor.
		slab = lobby ? step(foot - 1.0, m.y) : 1.0 - smoothstep(1.05 - aa.y, 1.05 + aa.y, q.y);
	}
	float solid = max(slab, post * 0.8);
	vec3 frame = gate ? vec3(0.012, 0.013, 0.015) : (steel ? vec3(0.30, 0.31, 0.32) * stain : vec3(0.32, 0.36, 0.39));
	w.tone = mix(glass.tone, frame, solid);
	w.shine = mix(glass.shine, 0.4, solid);
	w.metal = glass.metal * (1.0 - solid) + (steel ? 0.4 * solid : 0.0);
	w.glow = glass.glow * (1.0 - solid);
	return w;
}
