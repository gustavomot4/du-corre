shader_type spatial;
// Ribbed steel: the roller door (horizontal slats) and the roof sheets.

uniform vec4 color : source_color = vec4(0.30, 0.33, 0.36, 1.0);
uniform float pitch_m = 0.085;
uniform bool horizontal = true;

varying vec3 place;
varying vec3 along;

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(
		mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
		mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x),
		f.y
	);
}

void vertex() {
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	along = mat3(VIEW_MATRIX) * (horizontal ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0));
}

void fragment() {
	float line = (horizontal ? place.y : place.x) / pitch_m;
	float pixel = fwidth(line);
	float strength = 1.0 - smoothstep(0.25, 0.8, pixel);
	float turn = fract(line) * TAU;
	NORMAL = normalize(NORMAL + along * cos(turn) * 0.62 * strength);
	vec2 at = vec2(place.x + place.z, place.y) * 1.3;
	float rust = smoothstep(0.62, 0.80, 0.6 * noise(at * 2.0) + 0.4 * noise(at * 7.0));
	float groove = mix(1.0, 0.62 + 0.38 * smoothstep(-1.0, -0.4, sin(turn)), strength);
	vec3 tone = color.rgb * (0.82 + 0.3 * noise(at * 3.0)) * groove;
	ALBEDO = mix(tone, vec3(0.16, 0.075, 0.035), rust * 0.6);
	METALLIC = mix(0.55, 0.05, rust);
	ROUGHNESS = mix(0.44, 0.85, rust);
}
