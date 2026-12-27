// Railways: the bed of stones with its sleepers, the rails and the steel of the
// overhead line. Numbers and measures change together with
// tools/osm-import/src/rails.rs. After building_style, masonry and stayed_looks.
const int RAIL_BALLAST = 0;
const int RAIL_STEEL = 1;
/// Between two sleepers, and half of one along and across the track, m.
const float SLEEPER_EVERY_M = 0.60;
const vec2 SLEEPER_HALF_M = vec2(1.40, 0.125);

// `m` is metres from the middle of the track and along it.
Mast rail_look(vec2 m, vec2 at, int detail, float up, float pixel) {
	Mast r = Mast(vec3(0.0), vec3(0.0), 0.95, 0.0, 0.0);
	if (detail == RAIL_STEEL) {
		// Shiny where the wheels run, rust on the sides.
		float top = smoothstep(0.6, 0.9, up);
		r.tone = mix(vec3(0.085, 0.045, 0.028), vec3(0.42, 0.42, 0.43), top);
		r.shine = mix(0.9, 0.28, top);
		r.metal = 0.9 * top;
		return r;
	}
	if (detail != RAIL_BALLAST) {
		r.tone = vec3(0.235, 0.245, 0.250) * (0.8 + 0.3 * noise(at * 2.0 + m.y));
		r.shine = 0.55;
		r.metal = 0.45;
		return r;
	}
	float near = 1.0 - smoothstep(0.02, 0.09, pixel);
	float stones = mix(0.5, noise(at * 21.0) * 0.6 + noise(at * 47.0) * 0.4, near);
	// Darker between the rails, where the trains drip, and rusty beside them.
	float oil = exp(-pow(m.x / 0.55, 2.0));
	float rust = exp(-pow((abs(m.x) - 0.835) / 0.35, 2.0));
	vec3 tone = mix(vec3(0.085, 0.078, 0.070), vec3(0.165, 0.152, 0.138), stones);
	tone *= 1.0 - 0.38 * oil;
	tone = mix(tone, tone * vec3(1.05, 0.78, 0.60), 0.55 * rust);
	float along = abs(fract(m.y / SLEEPER_EVERY_M) - 0.5) * SLEEPER_EVERY_M;
	float sleeper = within(along, SLEEPER_HALF_M.y, pixel) * within(abs(m.x), SLEEPER_HALF_M.x, pixel);
	sleeper = mix(sleeper, 0.4 * step(abs(m.x), SLEEPER_HALF_M.x), smoothstep(0.15, 0.5, pixel));
	tone = mix(tone, vec3(0.225, 0.212, 0.192) * (0.75 + 0.35 * noise(at * 9.0)) * (1.0 - 0.3 * rust), sleeper);
	r.dent = near * (1.0 - sleeper) * 0.05 * (1.0 - stones);
	r.tone = tone;
	return r;
}
