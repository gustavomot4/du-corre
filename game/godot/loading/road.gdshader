// The wet avenue of the loading reel. World metres; the lanes run along Z.
shader_type spatial;

uniform float wet = 1.0;
uniform float half_width = 8.0;
varying vec3 at;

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

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 p = at.xz;
	float far = length(VERTEX);
	float fine = 1.0 - smoothstep(4.0, 22.0, far);
	float grit = noise(p * 95.0) * 0.6 + noise(p * 210.0) * 0.4;
	float patches = noise(p * vec2(0.35, 0.14)) * 0.65 + noise(p * vec2(1.3, 0.7) + 9.0) * 0.35;
	float pool = smoothstep(0.42, 0.68, patches) * wet;
	vec3 tar = vec3(0.030, 0.032, 0.037) * mix(1.0, 0.55 + 0.9 * grit, fine);
	float side = abs(p.x);
	float dash = step(fract(p.y / 9.0), 0.42);
	float soft = max(fwidth(p.x), 0.004);
	float line = (1.0 - smoothstep(0.055, 0.055 + soft, abs(side - 2.7))) * dash;
	line = max(line, 1.0 - smoothstep(0.06, 0.06 + soft, abs(side - half_width + 0.45)));
	line *= 0.75 + 0.25 * noise(p * 14.0);
	bool walk = side > half_width;
	if (walk) {
		vec2 tile = fract(p / 0.6);
		float joint = step(0.03, tile.x) * step(0.03, tile.y);
		tar = vec3(0.13, 0.13, 0.135) * mix(0.6, 1.0, mix(1.0, joint, fine)) * (0.8 + 0.3 * noise(p * 3.0));
		line = 0.0;
		pool *= 0.6;
	}
	ALBEDO = mix(tar, vec3(0.62, 0.62, 0.6), line);
	ROUGHNESS = mix(mix(0.62, 0.34, wet) + 0.1 * grit * fine, 0.045, pool);
	SPECULAR = 0.5;
	vec2 bump = vec2(noise(p * 95.0 + 0.7) - grit, noise(p * 95.0 + vec2(0.0, 0.7)) - grit);
	vec3 up = normalize(vec3(bump.x * 0.16 * (1.0 - pool) * fine, 1.0, bump.y * 0.16 * (1.0 - pool) * fine));
	NORMAL = normalize((VIEW_MATRIX * vec4(up, 0.0)).xyz);
}
