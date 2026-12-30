// The banks of the Tietê, for trim.gdshader: slabs of concrete cast on the slope,
// darker where the floods stand, on a foot of loose stones. After
// building_style.gdshaderinc and railway_looks.gdshaderinc.

/// Where the stones end and the slabs begin, m from the water.
const float RIPRAP = 4.6;
/// One slab, along the canal and up the slope as seen from above, m.
const vec2 BANK_SLAB = vec2(4.5, 2.7);

// `m` is metres along the canal and away from the water.
vec3 canal_bank(vec2 m, vec3 at, float pixel) {
	float seen = 1.0 - smoothstep(0.10, 0.45, pixel);
	vec2 cell = vec2(m.x / BANK_SLAB.x, (m.y - RIPRAP) / BANK_SLAB.y);
	vec2 id = floor(cell);
	vec2 q = fract(cell) * BANK_SLAB;
	float own = hash(id + 3.0);
	float cloud = noise(at.xz * 0.22) * 0.6 + noise(at.xz * 1.1 + 9.0) * 0.4;
	vec3 slab = mix(vec3(0.150, 0.138, 0.118), vec3(0.265, 0.245, 0.210), cloud) * (0.86 + 0.26 * own);
	// Water marks: dark below, streaks that run down from the grass.
	float streak = noise(vec2(m.x * 1.7, m.y * 0.16)) * noise(vec2(m.x * 0.23 + 4.0, 1.0));
	slab *= mix(1.0, 0.52, smoothstep(0.18, 0.62, streak));
	slab *= mix(0.62, 1.0, smoothstep(0.0, 3.4, m.y - RIPRAP + noise(vec2(m.x * 0.2, 5.0)) * 1.2));
	// Joints, with weeds in some of them.
	float edge = min(min(q.x, BANK_SLAB.x - q.x), min(q.y, BANK_SLAB.y - q.y));
	float joint = 1.0 - smoothstep(0.02, 0.05 + pixel, edge);
	float weed = step(0.62, noise(m * 0.45 + 20.0)) * (1.0 - smoothstep(0.05, 0.22 + pixel, edge));
	slab = mix(slab, vec3(0.040, 0.036, 0.030), joint * 0.75 * seen);
	slab = mix(slab, vec3(0.050, 0.085, 0.022), weed * 0.8 * seen);
	// Broken stone, brown with mud near the water.
	float big = noise(at.xz * 2.3) * 0.55 + noise(at.xz * 5.1 + 3.0) * 0.45;
	vec3 stones = mix(vec3(0.085, 0.066, 0.046), vec3(0.330, 0.285, 0.225), big);
	stones *= mix(1.0, 0.40 + 1.2 * noise(at.xz * 9.0), seen);
	stones = mix(vec3(0.070, 0.052, 0.034), stones, smoothstep(0.2, 1.6, m.y));
	return mix(stones, slab, smoothstep(RIPRAP - 0.15, RIPRAP + 0.10, m.y + (noise(at.xz * 1.6) - 0.5) * 0.7));
}
