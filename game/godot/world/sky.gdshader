// The sky over the city. Its colours come from daylight.gd, by the height of the
// sun. At night the clouds are lit from below by the streets.
shader_type sky;

/// From the ground to the sun.
uniform vec3 sun_way = vec3(0.0, 1.0, 0.0);
uniform vec3 zenith = vec3(0.0035, 0.0065, 0.016);
uniform vec3 horizon = vec3(0.052, 0.05, 0.062);
/// Light that gathers around the sun.
uniform vec3 sunward = vec3(0.0);
uniform vec3 cloud_high = vec3(0.016, 0.018, 0.027);
uniform vec3 cloud_low = vec3(0.085, 0.066, 0.058);
uniform float overcast = 0.75;
uniform float drift = 0.0;

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0)), f.x), f.y);
}

// The noise is bent by itself, which gives a cloud lumps instead of smears.
float clouds(vec2 p) {
	p += (vec2(noise(p * 0.8 + 11.0), noise(p * 0.8 + 29.0)) - 0.5) * 1.1;
	mat2 turn = mat2(vec2(1.62, 1.21), vec2(-1.21, 1.62));
	float sum = 0.5 * noise(p);
	float part = 0.24;
	for (int i = 0; i < 5; i++) {
		p = turn * p + 5.3;
		sum += part * (1.0 - 0.9 * abs(noise(p) * 2.0 - 1.0));
		part *= 0.48;
	}
	return sum * 0.93;
}

float cover_at(vec2 p) {
	return smoothstep(0.66 - overcast * 0.42, 0.98 - overcast * 0.26, clouds(p));
}

void sky() {
	float up = max(EYEDIR.y, 0.0);
	float low = exp(-up * 5.0);
	vec3 color = mix(zenith, horizon, low);
	float facing = max(dot(EYEDIR, sun_way), 0.0);
	// The glow of a low sun spreads along the horizon.
	vec3 flat_way = normalize(vec3(sun_way.x, 0.0001, sun_way.z));
	float beside = max(dot(normalize(vec3(EYEDIR.x, 0.0, EYEDIR.z) + vec3(0.0001)), flat_way), 0.0);
	float band = pow(beside, 3.0) * exp(-up * 7.0) * (1.0 - smoothstep(0.1, 0.5, sun_way.y));
	vec3 warm = sunward * (band * 0.75 + pow(facing, 9.0) * 0.3 + pow(facing, 90.0) * 0.8);
	vec2 p = EYEDIR.xz / (up + 0.12) * 0.9 + vec2(drift, drift * 0.35);
	float cover = cover_at(p) * smoothstep(0.0, 0.08, EYEDIR.y);
	vec3 plain = mix(cloud_high, cloud_low, low);
	// By night the streets light the clouds from below, all of them alike.
	vec3 lit = plain * (0.75 + 0.5 * noise(p * 1.7 + 4.0));
	float day = smoothstep(-0.02, 0.10, sun_way.y);
	if (day > 0.0 && cover > 0.0) {
		// How much cloud the sun goes through on its way to this point.
		vec2 way = sun_way.xz / (max(sun_way.y, 0.0) + 0.35) * 0.075;
		float deep = 0.0;
		for (int i = 1; i <= 4; i++) {
			deep += cover_at(p + way * float(i)) * 0.25;
		}
		float through = exp(-deep * 2.6) * mix(1.0, 0.55, cover);
		// Droplets send most of the light on ahead: the edges burn around the sun.
		const float LEAN = 0.72;
		float phase = (1.0 - LEAN * LEAN) / pow(1.0 + LEAN * LEAN - 2.0 * LEAN * facing, 1.5);
		vec3 shade = plain * vec3(0.42, 0.47, 0.56);
		vec3 bright = plain * 1.35 + sunward * 0.35;
		vec3 sunny = mix(shade, bright, through);
		sunny += sunward * phase * 0.045 * through * (1.0 - cover * 0.75);
		// Under a closed sky no part of a cloud is in the shade of another.
		lit = mix(lit, sunny, day * (1.0 - smoothstep(0.6, 1.0, overcast) * 0.8));
	}
	color = mix(color + warm, lit + warm * mix(0.6, mix(0.3, 0.12, day), cover), cover);
	if (AT_CUBEMAP_PASS) {
		// What shines mirrors this. In a street the lower sky is buildings, and
		// under it there is the road: without them every edge would burn.
		float turn = atan(EYEDIR.x, EYEDIR.z) * 2.6;
		float roofs = 0.24 + 0.22 * noise(vec2(turn, 3.0)) + 0.10 * noise(vec2(turn * 3.0, 9.0));
		float town = 1.0 - smoothstep(roofs - 0.05, roofs + 0.05, EYEDIR.y);
		vec3 walls = (horizon * 0.34 + zenith * 0.12) * (0.8 + 0.4 * noise(vec2(turn * 4.0, EYEDIR.y * 14.0)));
		vec3 road = horizon * 0.15;
		color = mix(color, mix(road, walls, smoothstep(-0.05, 0.03, EYEDIR.y)), town);
	} else {
		float disc = smoothstep(0.99986, 0.99993, dot(EYEDIR, sun_way));
		color += sunward * disc * 26.0 * (1.0 - cover * 0.97) * (1.0 - smoothstep(0.7, 0.95, overcast));
	}
	COLOR = color;
}
