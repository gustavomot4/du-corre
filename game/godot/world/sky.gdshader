// The sky over the city. At night the clouds are lit from below by the streets.
shader_type sky;

uniform float night = 1.0;
uniform float overcast = 0.75;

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

float clouds(vec2 p) {
	return noise(p) * 0.5 + noise(p * 2.1 + 7.0) * 0.27 + noise(p * 4.3 + 3.0) * 0.15 + noise(p * 9.0) * 0.08;
}

void sky() {
	float up = max(EYEDIR.y, 0.0);
	float low = exp(-up * 5.0);
	vec3 day_sky = mix(vec3(0.16, 0.32, 0.62), vec3(0.62, 0.70, 0.78), low);
	vec3 night_sky = mix(vec3(0.0035, 0.0065, 0.016), vec3(0.052, 0.05, 0.062), low);
	vec3 color = mix(day_sky, night_sky, night);
	vec2 p = EYEDIR.xz / (up + 0.12) * 0.9;
	float cover = smoothstep(0.62 - overcast * 0.4, 0.85 - overcast * 0.2, clouds(p));
	vec3 lit = mix(vec3(0.78, 0.80, 0.83), mix(vec3(0.016, 0.018, 0.027), vec3(0.085, 0.066, 0.058), low), night);
	color = mix(color, lit * (0.75 + 0.5 * clouds(p * 1.7 + 4.0)), cover * smoothstep(0.0, 0.08, EYEDIR.y));
	COLOR = color;
}
