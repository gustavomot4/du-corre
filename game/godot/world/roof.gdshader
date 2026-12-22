// Roofs, parapets and the undersides of overhangs. COLOR as in facade.gdshader.
shader_type spatial;

uniform float wetness = 0.0;

varying vec3 at;
varying flat vec4 data;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	data = COLOR;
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
	color *= 0.8 + 0.35 * hash(floor(at.xz * 0.8));
	ALBEDO = color * mix(1.0, 0.65, wetness);
	ROUGHNESS = mix(0.9, 0.45, wetness);
}
