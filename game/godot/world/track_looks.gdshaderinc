// The asphalt of a race track, for ground.gdshader, after its `Road`. COLOR and UV
// come from tools/osm-import/src/autodrome/ground.rs: UV is metres along the lap and
// to the right of its middle, r = seed, g = which asphalt, b = where the racing line
// goes, from 10 m left to 10 m right, a = half of the road in 1/8 m.
const int RACE_TRACK = 127;
const int PIT_LANE = 126;
const int RUN_OFF = 125;

bool is_race(float code) {
	int which = int(code * 255.0 + 0.5);
	return which >= RUN_OFF && which <= RACE_TRACK;
}

Road race_road(vec2 st, vec4 data, vec2 world, float pixel, float range) {
	int which = int(data.g * 255.0 + 0.5);
	float near = 1.0 - smoothstep(30.0, 110.0, range);
	Road road = Road(1.0, 1.0, 0.0, 0.0, 0.18, 0.0, 0.0);
	if (which == RUN_OFF) {
		// Laid at different times, washed out by the sun, with tyre marks that cross.
		float field = noise(world * 0.035 + 4.0) * 0.7 + noise(world * 0.19) * 0.3;
		road.tone = mix(0.86, 1.18, smoothstep(0.35, 0.65, field));
		road.worn = 0.62;
		float turn = noise(world * 0.011) * 6.0;
		vec2 way = vec2(cos(turn), sin(turn));
		float across = dot(world, vec2(-way.y, way.x));
		float mark = smoothstep(0.80, 0.88, noise(vec2(across * 3.2, dot(world, way) * 0.03)));
		road.tone *= 1.0 - 0.28 * mark;
		float joint = within(abs(fract(across / 7.4) - 0.5) * 7.4, 0.02, pixel) * near;
		road.tone *= 1.0 - 0.25 * joint;
		return road;
	}
	if (which == PIT_LANE) {
		road.tone = 0.86 - 0.16 * exp(-pow(st.y / 1.5, 2.0));
		road.worn = 0.45;
		road.tone *= 1.0 - 0.20 * smoothstep(0.62, 0.8, noise(vec2(st.x * 0.22, st.y * 1.1)));
		return road;
	}
	float off = st.y - (data.b * 20.0 - 10.0);
	// Rubber where everyone goes, thicker under the two wheels, in long streaks.
	float streaks = noise(vec2(st.x * 0.035, st.y * 5.0)) * 0.6 + noise(vec2(st.x * 0.012 + 40.0, st.y * 13.0)) * 0.4;
	float groove = exp(-pow(off / 2.3, 2.0));
	float wheels = exp(-pow((abs(off) - 0.80) / 0.34, 2.0));
	float rubber = clamp(groove * (0.55 + 0.75 * streaks) * 0.72 + 0.30 * wheels, 0.0, 1.0);
	road.tone = mix(0.80, 0.42, rubber);
	road.rough -= 0.16 * rubber;
	road.worn += 0.30 * (1.0 - rubber);
	// Beside it, what the tyres left behind and the dust of the infield.
	float dirt = smoothstep(2.6, 5.5, abs(off)) * (0.4 + 0.6 * noise(vec2(st.x * 0.15, st.y * 0.8)));
	road.tone *= 1.0 + 0.10 * dirt;
	// Someone braked too late.
	float slot = floor(st.x / 23.0);
	float luck = hash(vec2(slot, 7.0));
	if (luck < 0.42) {
		float from = (0.1 + 0.3 * hash(vec2(slot, 11.0))) * 23.0;
		float long_m = 6.0 + 9.0 * hash(vec2(slot, 13.0));
		float into = fract(st.x / 23.0) * 23.0 - from;
		float side = (hash(vec2(slot, 17.0)) - 0.5) * 3.4 + (hash(vec2(slot, 19.0)) - 0.5) * 0.08 * into;
		float skid = within(abs(abs(off - side) - 0.74), 0.11, pixel) * step(0.0, into) * smoothstep(long_m, long_m * 0.5, into);
		road.tone *= 1.0 - 0.38 * skid * (0.6 + 0.4 * noise(st * vec2(3.0, 30.0)));
	}
	// The passes of the paver.
	float half_width = data.a * 255.0 / 8.0;
	float pass = abs(fract((st.y + half_width) / 4.2) - 0.5) * 4.2 - 2.1;
	road.tone *= 1.0 - 0.16 * within(abs(pass), 0.012, pixel) * near;
	return road;
}
