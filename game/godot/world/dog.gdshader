// The dogs people walk, drawn with the body of dog_mesh.gd. INSTANCE_CUSTOM:
// steps in cycles, the coat plus the pace in its fraction (0..0.9), and the
// hand that holds the leash, x and z in the dog's own metres.
shader_type spatial;
render_mode cull_disabled;

varying vec3 at;
varying flat int coat;
varying flat int stuff;
varying flat int part_of;

const float HIP = 0.40;
/// Of the hand above the ground, m.
const float HAND_M = 0.80;
/// The first is the one every street of Brazil has.
vec3 dog_coats(int i) {
	vec3 found = vec3(0.42, 0.205, 0.060);
	found = i == 1 ? vec3(0.62, 0.60, 0.55) : found;
	found = i == 2 ? vec3(0.016, 0.014, 0.013) : found;
	found = i == 3 ? vec3(0.11, 0.055, 0.025) : found;
	found = i == 4 ? vec3(0.22, 0.21, 0.20) : found;
	return found;
}

vec2 swing(vec2 p, vec2 joint, float angle) {
	vec2 q = p - joint;
	float c = cos(angle);
	float s = sin(angle);
	return joint + vec2(c * q.x - s * q.y, s * q.x + c * q.y);
}

void vertex() {
	int part = int(COLOR.r * 16.0 + 0.5);
	stuff = int(COLOR.g * 16.0 + 0.5);
	part_of = part;
	coat = int(INSTANCE_CUSTOM.y);
	float pace = fract(INSTANCE_CUSTOM.y) / 0.9;
	float t = INSTANCE_CUSTOM.x * TAU;
	at = VERTEX;
	vec3 p = VERTEX;
	vec3 n = NORMAL;
	float stride = smoothstep(0.03, 0.25, pace);
	if (part >= 1 && part <= 4) {
		// A trot: legs across from each other go together.
		float turn = t + (part == 1 || part == 4 ? 0.0 : PI);
		float hip = 0.52 * cos(turn) * stride;
		float knee = (0.12 + 0.75 * max(sin(turn), 0.0)) * stride;
		float below = 1.0 - smoothstep(0.16, 0.24, p.y);
		p.yz = swing(p.yz, vec2(0.20, part <= 2 ? -0.17 : 0.205), -knee * below);
		float thigh = 1.0 - smoothstep(0.30, 0.42, p.y);
		p.yz = swing(p.yz, vec2(HIP, part <= 2 ? -0.17 : 0.205), hip * thigh);
		n.yz = swing(n.yz, vec2(0.0), hip * thigh - knee * below);
	} else if (part == 5) {
		// Standing about, the nose goes to the ground.
		float sniff = (1.0 - stride) * smoothstep(0.2, 0.7, sin(TIME * 0.6 + float(coat) * 2.0));
		float nod = -0.10 * sin(t * 2.0) * stride - 0.95 * sniff;
		float bend = smoothstep(0.42, 0.52, p.y);
		p.yz = swing(p.yz, vec2(0.47, -0.19), nod * bend);
		n.yz = swing(n.yz, vec2(0.0), nod * bend);
	} else if (part == 6) {
		float wag = 0.55 * sin(TIME * 11.0 + float(coat)) * smoothstep(0.46, 0.66, p.y);
		p.x += wag * 0.16;
	} else if (part == 7) {
		float size = length(MODEL_MATRIX[1].xyz);
		vec3 hand = vec3(INSTANCE_CUSTOM.z, HAND_M / size, INSTANCE_CUSTOM.w);
		float s = COLOR.b;
		vec3 along = mix(vec3(0.0, 0.52, -0.21), hand, s);
		along.y -= 4.0 * s * (1.0 - s) * 0.09;
		p = along + vec3(p.xy / size, 0.0);
		n = vec3(0.0, 1.0, 0.0);
	}
	if (part != 7) {
		p.y += 0.014 * abs(sin(t)) * stride;
	}
	VERTEX = p;
	NORMAL = normalize(n);
}

void fragment() {
	vec3 color = dog_coats(clamp(coat, 0, 4));
	float rough = 0.85;
	if (stuff == 1) {
		color = vec3(0.008);
		rough = 0.35;
	} else if (stuff == 2) {
		color = vec3(0.30, 0.02, 0.025);
		rough = 0.6;
	} else {
		// A paler belly and paws, a darker muzzle, and patches on some.
		float under = 1.0 - smoothstep(0.33, 0.42, at.y);
		if (part_of == 0) {
			color = mix(color, mix(color, vec3(0.6, 0.52, 0.42), 0.55), under);
		} else if (part_of <= 4) {
			color = mix(color, vec3(0.55, 0.47, 0.37), (1.0 - smoothstep(0.03, 0.08, at.y)) * 0.6);
		} else if (part_of == 5) {
			color *= mix(1.0, 0.45, smoothstep(-0.39, -0.45, at.z));
			vec2 eye = (vec2(abs(at.x), at.y) - vec2(0.034, 0.645)) / vec2(0.010, 0.010);
			color = mix(color, vec3(0.006), step(length(eye), 1.0) * step(at.z, -0.34));
		}
		if (coat == 1) {
			float spot = sin(at.z * 19.0 + 1.0) * sin(at.x * 23.0 + at.y * 17.0);
			color = mix(color, vec3(0.16, 0.075, 0.03), smoothstep(0.35, 0.45, spot));
		}
	}
	ALBEDO = color;
	ROUGHNESS = rough;
	SPECULAR = 0.3;
}
