// The police of this São Paulo: navy, a white door cut on the slant and an amber
// stripe, drawn from the place on the car in metres (+X right, +Y up, front to
// -Z). Shared by the patrol in the traffic and by the one that comes after the
// player. From Codex's V07 (art/lab/night_traffic.gd).

const vec3 PATROL_NAVY = vec3(0.012, 0.030, 0.061);
const vec3 PATROL_WHITE = vec3(0.62, 0.66, 0.67);
const vec3 PATROL_AMBER = vec3(0.80, 0.40, 0.03);

// Drawn for the doors of a hatch. A taller car stretches it: by how much, and how
// far up and back it moves, m (stencil.gd).
uniform vec3 livery_fit = vec3(1.0, 0.0, 0.0);

float patrol_edge(float d) {
	return clamp(0.5 - d / max(fwidth(d), 1e-4), 0.0, 1.0);
}

// `p` on the car, `n` the way the sheet faces and `stencil` the word on the
// doors, white on black.
vec3 patrol_paint(vec3 p, vec3 n, sampler2D stencil) {
	p.yz = (p.yz - livery_fit.yz) / livery_fit.x;
	float forward = -p.z - 0.095;
	float slant = forward + 0.55 * (p.y - 0.62);
	float sheet = max(p.y - 0.955, 0.245 - p.y);
	float is_side = smoothstep(0.35, 0.6, abs(n.x)) * patrol_edge(sheet);
	float door = max(-0.80 - slant, forward - 0.64);
	vec3 color = mix(PATROL_NAVY, PATROL_WHITE, is_side * patrol_edge(door));
	float stripe = min(abs(slant + 0.89) - 0.036, abs(p.y - 0.413) - 0.023);
	color = mix(color, PATROL_AMBER, is_side * patrol_edge(stripe));
	// The word reads from left to right on both sides of the car.
	vec2 word = vec2((0.075 - forward) * -sign(p.x), 0.704 - p.y) / vec2(0.98, 0.184);
	float letters = texture(stencil, clamp(word + 0.5, 0.0, 1.0)).r;
	color = mix(color, PATROL_NAVY, is_side * letters);
	// A white roof is seen from the windows above.
	float roof = smoothstep(0.7, 0.9, n.y) * patrol_edge(1.32 - p.y);
	return mix(color, PATROL_WHITE, roof);
}
