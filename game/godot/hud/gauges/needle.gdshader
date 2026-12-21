shader_type canvas_item;
// Lit needle with its own glow and a shadow on the face.
uniform float extent = 220.0;
uniform float reach = 180.0;
uniform float angle = 0.0;

const float TAIL = -34.0;

float needle(vec2 p) {
	vec2 q = vec2(p.x * cos(angle) + p.y * sin(angle), p.y * cos(angle) - p.x * sin(angle));
	float along = clamp(q.x, TAIL, reach);
	float half_width = mix(6.0, 1.6, (along - TAIL) / (reach - TAIL));
	return length(q - vec2(along, 0.0)) - half_width;
}

void fragment() {
	vec2 p = (UV - 0.5) * 2.0 * extent;
	float d = needle(p);
	float aa = fwidth(p.x);
	float shadow = 0.5 * (1.0 - smoothstep(-2.0, 9.0, needle(p - vec2(0.0, 6.0))));
	float glow = 0.55 * exp(-max(d, 0.0) / 8.0) * (1.0 - smoothstep(20.0, 34.0, d));
	float body = 1.0 - smoothstep(-aa * 0.5, aa * 0.5, d);
	vec3 lit = mix(vec3(1.0, 0.29, 0.204), vec3(1.0, 0.85, 0.81), smoothstep(-1.0, -3.0, d));
	float a = shadow;
	vec3 tone = vec3(0.0);
	tone = mix(tone * a, vec3(1.0, 0.227, 0.141), glow);
	a = a + glow * (1.0 - a);
	tone = mix(tone, lit, body);
	a = max(a, body);
	COLOR = vec4(a > 0.0 ? tone / a : vec3(0.0), a);
	COLOR.rgb = min(COLOR.rgb, vec3(1.0));
}
