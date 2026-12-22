// The three lenses of a traffic light, on one quad: UV.y runs from red (0) to
// green (1). Each junction has its own plan, in the custom values of the
// instance, and what shows follows from it as in dc_world::signals. The two must
// always agree: drivers and police go by the other one.
shader_type spatial;

// More than this and the green washes out to white.
uniform float power = 1.25;
// The clock the traffic obeys; without traffic it is the shader's own time.
uniform float clock_s = -1.0;
// The small hours, when the lights of quiet junctions only blink.
uniform bool late = false;

const float YELLOW_S = 3.5;
const float CLEAR_S = 1.5;
const uint SWAY_S = 4u;

varying flat vec4 plan;

void vertex() {
	plan = INSTANCE_CUSTOM;
}

// How long the turn of the first way is in cycle `n`, s.
float first_turn(int n, uint seed) {
	uint h = uint(n) * 0x9E3779B1u + seed * 0x85EBCA77u;
	h ^= h >> 15u;
	h *= 0x2C1B3C6Du;
	h ^= h >> 13u;
	return plan.z + float(h % (2u * SWAY_S + 1u)) - float(SWAY_S);
}

void fragment() {
	float now = clock_s < 0.0 ? TIME : clock_s;
	float cycle = max(plan.x, 1.0);
	int rest = int(plan.w + 0.5);
	bool second = (rest & 256) != 0;
	float n = floor((now + plan.y) / cycle);
	float t = now + plan.y - n * cycle;
	float first = first_turn(int(n), uint(rest & 255));
	float end = second ? cycle : first;
	// Green, yellow, and then red with a moment in which nobody goes.
	float state = t >= end - CLEAR_S - YELLOW_S ? 1.0 : 2.0;
	if (t >= end - CLEAR_S || (second && t < first)) {
		state = 0.0;
	}
	if (late && (rest & 512) != 0) {
		state = fract(now) < 0.5 ? 1.0 : -1.0;
	}
	float lens = floor(UV.y * 3.0);
	vec2 p = vec2((UV.x - 0.5) * 1.15, fract(UV.y * 3.0) - 0.5);
	float disc = 1.0 - smoothstep(0.38, 0.42, length(p));
	vec3 color = lens < 0.5 ? vec3(1.0, 0.035, 0.02) : (lens < 1.5 ? vec3(1.0, 0.42, 0.02) : vec3(0.0, 0.9, 0.27));
	float on = step(abs(lens - state), 0.25);
	ALBEDO = mix(vec3(0.012), color * 0.05, disc);
	ROUGHNESS = 0.35;
	// The bulb shows through the middle of the glass.
	float bulb = 1.0 - smoothstep(0.0, 0.40, length(p));
	EMISSION = (color * (0.75 + 0.5 * bulb) + vec3(0.03 * bulb)) * disc * on * power;
}
