shader_type canvas_item;
// Metal rim and dark face of a cup instrument, or just its glass on top.
uniform float extent = 260.0;
uniform float radius = 200.0;
uniform float rim = 18.0;
uniform bool glass = false;

const int COUNT = 10;
const float AT[COUNT] = { 0.0, 0.09, 0.2, 0.32, 0.4, 0.55, 0.66, 0.74, 0.88, 1.0 };
const vec3 METAL[COUNT] = {
	vec3(0.667, 0.706, 0.769), vec3(0.294, 0.322, 0.369), vec3(0.114, 0.129, 0.157),
	vec3(0.322, 0.467, 0.678), vec3(0.125, 0.149, 0.184), vec3(0.059, 0.071, 0.086),
	vec3(0.369, 0.165, 0.188), vec3(0.110, 0.102, 0.122), vec3(0.349, 0.380, 0.431),
	vec3(0.667, 0.706, 0.769)
};

vec3 metal(float t) {
	vec3 tone = METAL[0];
	for (int i = 1; i < COUNT; i++) {
		tone = mix(tone, METAL[i], clamp((t - AT[i - 1]) / (AT[i] - AT[i - 1]), 0.0, 1.0));
	}
	return tone;
}

void fragment() {
	vec2 p = (UV - 0.5) * 2.0 * extent;
	float d = length(p);
	float aa = fwidth(d);
	float face = radius - rim;
	if (glass) {
		vec2 from = vec2(-face);
		vec2 to = vec2(0.2, 0.3) * face - from;
		float t = clamp(dot(p - from, to) / dot(to, to), 0.0, 1.0);
		float shine = t < 0.55 ? mix(0.2, 0.03, t / 0.55) : mix(0.03, 0.0, (t - 0.55) / 0.45);
		float cut = length(p - vec2(0.34, 0.52) * face) - 1.12 * face;
		shine *= smoothstep(-aa, aa, cut) * (1.0 - smoothstep(face - aa, face, d));
		COLOR = vec4(0.84, 0.894, 1.0, shine);
	} else {
		float shadow = 0.7 * (1.0 - smoothstep(-30.0, 46.0, length(p - vec2(0.0, 14.0)) - radius));
		float f = clamp(length(p + vec2(0.0, radius * 0.1)) / face, 0.0, 1.0);
		vec3 tone = mix(vec3(0.090, 0.129, 0.188), vec3(0.051, 0.071, 0.098), smoothstep(0.0, 0.7, f));
		tone = mix(tone, vec3(0.020, 0.027, 0.035), smoothstep(0.65, 1.0, f));
		float turn = fract((atan(p.y, p.x) + PI * 0.5) / TAU);
		// A groove separates the face from the rim.
		vec3 ring = metal(turn) * mix(0.72, 1.08, smoothstep(face, radius, d));
		tone = mix(tone, vec3(0.008), smoothstep(face - 3.0, face - 1.5, d));
		tone = mix(tone, ring, smoothstep(face - aa * 0.5, face + aa * 0.5, d));
		float body = 1.0 - smoothstep(radius - aa, radius, d);
		COLOR = vec4(tone * body, 1.0) * 1.0;
		COLOR.a = body + shadow * (1.0 - body);
		COLOR.rgb = COLOR.a > 0.0 ? tone * body / COLOR.a : vec3(0.0);
	}
}
