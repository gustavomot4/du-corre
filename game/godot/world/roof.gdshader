// Roofs, parapets and the undersides of overhangs. COLOR as in facade.gdshader,
// but the b of a gallery is the heading of its long side, in half turns.
shader_type spatial;

#include "res://world/paint.gdshaderinc"

uniform float wetness = 0.0;
uniform float night = 1.0;

varying vec3 at;
varying flat float down;
varying flat vec4 data;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	data = COLOR;
	down = step(NORMAL.y, -0.5);
}

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

void fragment() {
	int kind = int(data.g * 255.0 + 0.5);
	float seed = data.r * 255.0;
	float tone = hash(vec2(seed, 3.0));
	vec3 color = mix(vec3(0.13, 0.13, 0.13), vec3(0.24, 0.23, 0.21), tone);
	if (kind == 0) {
		// Clay tiles.
		color = mix(vec3(0.22, 0.085, 0.045), vec3(0.30, 0.13, 0.07), tone);
		float rows = 0.85 + 0.15 * sin(at.x * 28.0 + at.z * 28.0);
		color *= mix(rows, 1.0, smoothstep(10.0, 40.0, length(VERTEX)));
	} else if (kind == 5) {
		color = vec3(0.2, 0.21, 0.22);
	}
	float dry = down;
	if (kind == 6) {
		color = paint(data.r);
	} else if (kind == 7) {
		// Raw concrete, cast between boards that run along the building.
		float turn = data.b * PI;
		vec2 p = vec2(at.x * cos(turn) + at.z * sin(turn), at.z * cos(turn) - at.x * sin(turn));
		float near = 1.0 - smoothstep(25.0, 60.0, length(VERTEX));
		color = vec3(0.33, 0.32, 0.30) * (0.88 + 0.2 * hash(floor(p / vec2(2.4, 0.3))));
		color *= 1.0 - 0.3 * near * max(step(fract(p.x / 2.4), 0.012), step(fract(p.y / 0.3), 0.05));
		// What the lamps throw on the square comes back up.
		EMISSION = color * down * night * vec3(0.20, 0.19, 0.17);
	} else {
		color *= 0.8 + 0.35 * hash(floor(at.xz * 0.8));
	}
	float wet = wetness * (1.0 - dry);
	ALBEDO = color * mix(1.0, 0.65, wet);
	ROUGHNESS = mix(0.9, 0.45, wet);
}
