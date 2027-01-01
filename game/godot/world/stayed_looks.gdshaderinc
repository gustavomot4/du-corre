// The mast of the Ponte Octávio Frias de Oliveira. Heights are above its foot and
// change together with tools/osm-import/src/stayed.rs. After building_style and
// masonry.
const int STAYED_FACE = 1;
const int STAYED_TUBE = 2;
const int STAYED_CAP = 3;
const float STAYED_TALL_M = 138.0;
/// Between two pours of concrete, m.
const float STAYED_POUR_M = 3.73;
/// The four lines of light run from the plate at the foot to the ring at the waist.
const vec2 STAYED_LINES_M = vec2(19.0, 86.4);
const vec2 STAYED_PLATE_M = vec2(12.4, 19.0);
const float STAYED_RING_M = 87.6;

struct Mast {
	vec3 tone;
	vec3 glow;
	float shine;
	float metal;
	float dent;
};

vec3 stayed_mast_lights(int i) {
	vec3 found = vec3(1.0, 0.56, 0.18);
	found = i == 1 ? vec3(0.74, 0.92, 1.0) : found;
	found = i == 2 ? vec3(1.0, 0.66, 0.30) : found;
	return found;
}

// `m` is metres from the middle of the face and above the foot, `skin` the concrete
// and `leg` 0 or 1, or 2 for what joins them. `up` is 1 for what looks at the sky.
Mast stayed_mast(vec2 m, vec3 skin, float stain, int leg, int detail, float up, float pixel) {
	Mast r = Mast(vec3(0.0), vec3(0.0), 0.86, 0.0, 0.0);
	if (detail == STAYED_TUBE) {
		r.tone = vec3(0.36, 0.37, 0.37) * (0.75 + 0.4 * stain);
		r.shine = 0.5;
		r.metal = 0.5;
		return r;
	}
	if (detail == STAYED_CAP) {
		r.tone = vec3(0.560, 0.490, 0.170);
		r.glow = r.tone * 0.16;
		r.shine = 0.5;
		return r;
	}
	// Each pour came out a little lighter or darker than the one before.
	float pour = m.y / STAYED_POUR_M;
	float joint = lines(m.y, STAYED_POUR_M, 0.035, pixel);
	vec3 tone = skin * vec3(1.34, 1.31, 1.26) * mix(0.90, 1.08, hash(vec2(floor(pour), float(leg) + 3.0)));
	// Sheets of the mould, and what the rain drew from each joint down.
	float sheets = lines(m.x + 0.6, 1.22, 0.012, pixel) * (1.0 - smoothstep(0.02, 0.12, pixel));
	float drip = noise(vec2(m.x * 2.6, floor(pour) * 7.0)) * (1.0 - fract(pour));
	tone *= (1.0 - 0.42 * joint) * (1.0 - 0.14 * sheets) * mix(1.0, stain, 0.55) * (1.0 - 0.16 * drip);
	r.dent = 0.02 * joint;

	// Floodlights at the foot and on the decks: one leg cold, the other amber.
	float reach = mix(1.0, 0.42, smoothstep(10.0, STAYED_TALL_M, m.y));
	reach *= 0.8 + 0.35 * exp(-pow((m.y - 34.0) / 16.0, 2.0));
	r.glow = tone * stayed_mast_lights(clamp(leg, 0, 2)) * reach * (up < -0.5 ? 1.2 : 1.0) * 1.25;

	if (detail == STAYED_FACE) {
		float x = abs(m.x);
		// The groove, all the way to the tip.
		float groove = within(x, 0.62, pixel) * step(STAYED_PLATE_M.y, m.y);
		float rim = within(abs(x - 0.62), 0.03, pixel) * step(STAYED_PLATE_M.y, m.y);
		tone = mix(tone, tone * vec3(0.62, 0.57, 0.52), groove);
		r.glow *= 1.0 - 0.45 * groove;
		tone *= 1.0 - 0.4 * rim;
		r.dent += 0.03 * rim;
		float run = step(STAYED_LINES_M.x, m.y) * step(m.y, STAYED_LINES_M.y);
		float light = within(abs(mod(x, 0.30) - 0.15), 0.055, pixel) * step(x, 0.6) * run;
		// The plate widens downwards, with half a ball on it.
		float along = (STAYED_PLATE_M.y - m.y) / (STAYED_PLATE_M.y - STAYED_PLATE_M.x);
		float plate = within(x, 0.10 + 1.25 * along, pixel) * step(0.0, along) * step(along, 1.0);
		float ball = length(vec2(m.x, m.y - STAYED_PLATE_M.x - 1.35));
		// And the ring at the waist.
		float ring = within(abs(length(vec2(m.x, m.y - STAYED_RING_M)) - 0.95), 0.12, pixel);
		float white = max(max(light, plate), ring);
		vec3 paint = vec3(0.62, 0.62, 0.60) * (1.0 - 0.35 * within(abs(ball - 0.42), 0.05, pixel));
		tone = mix(tone, paint, white);
		r.glow = mix(r.glow, vec3(0.80, 0.93, 1.0) * (light > 0.0 ? 2.4 : 0.55), white);
		r.shine = mix(r.shine, 0.45, white);
	}
	r.tone = tone;
	return r;
}
