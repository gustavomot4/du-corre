// A closed wood seen from outside, for trim.gdshader: the surface over its crowns that
// tools/osm-import/src/canopy.rs makes. After building_style.gdshaderinc.

/// Distance between the middles of two crowns, m.
const float CROWN = 7.0;

// The crown a point of the surface belongs to: from its middle to the point, 1 at its
// rim, and its number. Looked for in space, so that a steep side is made of crowns too.
vec4 nearest_crown(vec3 p) {
	vec3 cell = floor(p / CROWN - 0.5);
	vec4 best = vec4(9.0, 9.0, 9.0, 0.0);
	float least = 1e9;
	for (int k = 0; k < 8; k++) {
		vec3 id = cell + vec3(float(k & 1), float((k >> 1) & 1), float(k >> 2));
		vec2 name = id.xz + id.y * vec2(37.0, 17.0);
		vec3 by = vec3(hash(name), hash(name + 17.3), hash(name + 41.9)) - 0.5;
		vec3 to = (p - (id + 0.5 + 0.62 * by) * CROWN) / (CROWN * (0.60 + 0.24 * hash(name + 5.1)));
		float far = dot(to, to);
		if (far < least) {
			least = far;
			best = vec4(to, hash(name + 9.7));
		}
	}
	return best;
}

// `m` is how far the corner stands out and the height over the ground; `side` where the
// wood ends. `lean` bends the light like round crowns and their leaves do.
vec3 forest_skin(vec3 at, vec2 m, bool side, float pixel, out vec3 lean) {
	float seen = 1.0 - smoothstep(0.9, 4.5, pixel);
	float clumps = 1.0 - smoothstep(0.30, 1.30, pixel);
	float close = 1.0 - smoothstep(0.06, 0.40, pixel);
	// What grows together is alike; each crown is a little of its own.
	float patch_tone = noise(at.xz * 0.011) * 0.55 + noise(at.xz * 0.05) * 0.45;
	vec3 tone = mix(vec3(0.024, 0.056, 0.008), vec3(0.062, 0.106, 0.013), patch_tone);
	lean = vec3(0.0);
	if (seen > 0.0) {
		// Boughs, not balls: the rim of a crown is as ragged as its leaves. Drawn on the
		// ground plan, or on the wall where the wood ends: a mix of the three axes runs
		// into streaks down some slopes.
		vec2 q = (side ? vec2(at.x + at.z, at.y * 1.2) : at.xz) * 0.62;
		vec3 bough = vec3(noise(q), noise(q.yx * 1.1 + 7.0), noise(q * 1.15 + vec2(19.0, 3.7))) - 0.5;
		vec3 fine = vec3(noise(q.yx * 2.7 + 5.3), noise(q * 2.9 + 3.0), noise(q.yx * 3.1 + 11.0)) - 0.5;
		vec4 crown = nearest_crown(at + 4.2 * bough + 1.9 * fine * clumps);
		float rim = length(crown.xyz);
		vec3 own = tone * mix(vec3(0.62, 0.78, 0.55), vec3(1.60, 1.42, 1.10), crown.w);
		// Silver leaves of the embauba, and the quaresmeira in flower.
		own = mix(own, vec3(0.095, 0.120, 0.070), step(0.970, crown.w) * (1.0 - smoothstep(0.45, 0.85, rim)));
		own = mix(own, vec3(0.105, 0.024, 0.115), step(crown.w, 0.008) * (1.0 - smoothstep(0.45, 0.85, rim)));
		own *= mix(1.18, 0.55, smoothstep(0.40, 1.10, rim));
		// Tufts in the light over the shade inside the crown.
		float tuft = smoothstep(-0.16, 0.20, fine.x + 0.7 * bough.y + 0.35 * fine.z);
		own *= mix(1.0, mix(0.46, 1.32, tuft), clumps);
		tone = mix(tone, own, seen);
		lean = (crown.xyz * 0.55 + bough * 1.7 + fine * 2.6 * clumps) * seen;
	}
	if (close > 0.0) {
		vec2 q = (side ? vec2(at.x + at.z, at.y) : at.xz) * 5.5;
		float leaf = noise(q) * 0.55 + noise(q.yx * 1.9 + 2.6) * 0.45;
		tone *= mix(1.0, mix(0.35, 1.55, smoothstep(0.28, 0.70, leaf)), close);
	}
	tone *= mix(0.85, 1.10, m.x);
	if (side) {
		tone *= mix(0.30, 1.0, smoothstep(0.0, 4.5, m.y));
	}
	return tone;
}
