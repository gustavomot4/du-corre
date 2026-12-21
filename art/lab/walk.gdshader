shader_type spatial;

uniform sampler2D diffuse_map : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D rough_map : filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D bump_map : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform float wetness : hint_range(0.0, 1.0) = 0.85;
uniform vec2 tree_centers[6];
uniform bool retail = false;
uniform vec4 stop_bounds = vec4(0.0);
uniform vec4 awning = vec4(9.25, -11., 1.05, 3.5);
uniform int kind : hint_range(0, 2) = 0;

varying vec3 world;
varying vec3 world_normal;

float grain_hash(vec2 cell) {
	vec3 q = fract(vec3(cell.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

float grain_noise(vec2 point) {
	vec2 cell = floor(point);
	vec2 weight = smoothstep(vec2(0.0), vec2(1.0), fract(point));
	return mix(mix(grain_hash(cell), grain_hash(cell + vec2(1.0, 0.0)), weight.x),
		mix(grain_hash(cell + vec2(0.0, 1.0)), grain_hash(cell + vec2(1.0)), weight.x), weight.y);
}

// A junta perde contraste quando fica menor do que um pixel.
float groove(float distance_m, float radius_m, float pixel_m) {
	float blur = max(pixel_m * 0.5, 0.0005);
	return (1.0 - smoothstep(max(radius_m - blur, 0.0), radius_m + blur, distance_m))
		* min(1.0, radius_m / blur);
}

void vertex() {
	world = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	world_normal = MODEL_NORMAL_MATRIX * NORMAL;
}

void fragment() {
	vec3 n = normalize(world_normal);
	vec3 axis_u = vec3(1.0, 0.0, 0.0);
	vec3 axis_v = vec3(0.0, 0.0, -1.0);
	if (abs(n.y) < max(abs(n.x), abs(n.z))) {
		axis_u = abs(n.x) > abs(n.z) ? vec3(0.0, 0.0, -sign(n.x)) : vec3(sign(n.z), 0.0, 0.0);
		axis_v = vec3(0.0, 1.0, 0.0);
	}
	vec2 projected = vec2(dot(world, axis_u), dot(world, axis_v));
	vec2 uv = projected * 0.82;
	float aggregate = dot(texture(diffuse_map, uv).rgb, vec3(0.213, 0.715, 0.072));
	float texture_roughness = texture(rough_map, uv).r;
	vec2 detail_normal = texture(bump_map, uv).xy * 2.0 - 1.0;

	vec2 ground = world.xz;
	vec2 footprint = fwidth(ground);
	float pixel = max(max(footprint.x, footprint.y), 0.0005);
	float stain = grain_noise(ground * 0.73);
	float lot = grain_hash(vec2(sign(world.x), floor((world.z + 6.0) / 12.0)));
	bool transverse = abs(world.x) > 9.0 && abs(world.z + 30.0) < 10.0;
	float gutter = transverse ? abs(world.z + 30.0) - 6.0 : abs(world.x) - 7.0;
	float border = 1.0 - smoothstep(0.05, 0.62, abs(gutter - 0.14));
	vec2 shelter_edge = awning.zw - abs(ground - awning.xy);
	float shelter = smoothstep(-0.16, 0.20, min(shelter_edge.x, shelter_edge.y) + (stain - 0.5) * 0.20);
	if(retail) {
		vec2 local = ground.x<0.? vec2(-10.38,-8.):vec2(10.84,-44.);
		vec2 margin = vec2(ground.x<0.?1.45:1.60,4.)-abs(ground-local);
		shelter = max(shelter,smoothstep(-.14,.21,min(margin.x,margin.y)+(stain-.5)*.22));
	}
	if (stop_bounds.z > 0.0) {
		vec2 edge = stop_bounds.zw - abs(ground - stop_bounds.xy);
		shelter = max(shelter, smoothstep(-0.08, 0.34, min(edge.x, edge.y) + 0.18 * (stain - 0.5)));
	}
	float film = wetness * (1.0 - 0.94 * shelter) * mix(0.58, 1.0, stain);
	vec3 color = mix(vec3(0.27, 0.258, 0.23), vec3(0.35, 0.35, 0.33), lot);
	float joints = 0.0;
	float stone_polish = 0.0;
	if (kind == 0) {
		if (world.x > 7.35 && world.z >= -16.0 && world.z <= -6.0) {
			// As fiadas desencontradas desenham espinhas escuras em pedra clara.
			float row = floor(world.z / 0.085);
			vec2 units = ground / vec2(0.095, 0.085) + vec2(grain_hash(vec2(row, 5.1)) * 0.74, 0.0);
			vec2 stone = floor(units);
			vec2 center = ground + (0.5 - fract(units)) * vec2(0.095, 0.085);
			float fold = abs(fract((center.x - 7.35) / 1.52) - 0.5) * 1.52;
			float band = abs(fract((center.y + fold) / 1.34) - 0.5) * 1.34;
			float dark = 1.0 - smoothstep(0.17, 0.17 + max(0.035, pixel), band);
			dark = mix(dark, 0.29, smoothstep(0.15, 0.50, pixel));
			color = mix(vec3(0.51, 0.475, 0.40), vec3(0.066, 0.071, 0.067), dark);
			color *= 1.0 + (grain_hash(stone) - 0.5) * 0.31 * (1.0 - smoothstep(0.035, 0.14, pixel));
			vec2 edge = (0.5 - abs(fract(units) - 0.5)) * vec2(0.095, 0.085);
			joints = groove(min(edge.x, edge.y), 0.0036, pixel);
			stone_polish = 0.12;
		} else {
			vec2 size_m = vec2(0.96, mix(1.12, 1.52, lot));
			vec2 units = (ground + vec2(0.15, lot * 2.0)) / size_m;
			float slab = grain_hash(floor(units));
			vec2 edge = (0.5 - abs(fract(units) - 0.5)) * size_m;
			joints = groove(min(edge.x, edge.y), 0.006, pixel);
			if (slab > 0.81) {
				float path = 0.18 + fract(units.y) * 0.47 + 0.17 * grain_noise(ground * 9.0);
				float crack = abs(fract(units.x) - path) * size_m.x;
				joints = max(joints, groove(crack, 0.0038, pixel) * 0.68);
			}
			color *= 0.89 + slab * 0.20;
		}
		// Dois rastros de borracha saem da garagem. As ranhuras atravessam a rampa.
		float entry = abs(world.z + (world.x > 0.0 ? 2.0 : 14.0));
		if (entry < 2.2) {
			float tire = abs(entry - 0.73 + (stain - 0.5) * 0.18);
			float rubber = (1.0 - smoothstep(0.065, 0.245, tire)) * (0.35 + 0.65 * stain);
			float scored = groove(abs(fract(gutter / 0.092) - 0.5) * 0.092, 0.004, pixel);
			color *= 1.0 - 0.29 * rubber;
			joints = max(joints, scored * 0.76 * (1.0 - smoothstep(1.6, 2.2, entry)) * step(gutter, 2.0));
		}
		if (abs(abs(world.x) - 8.0) < 0.65) {
			float pit = 1.0;
			for (int i = 0; i < 6; i++) {
				vec2 gap = abs(ground - tree_centers[i]);
				pit = min(pit, max(gap.x, gap.y));
			}
			float earth = 1.0 - smoothstep(0.424, 0.465, pit);
			color = mix(color, vec3(0.063, 0.039, 0.02) * (0.35 + aggregate * 1.65), earth);
			film *= 1.0 - earth * 0.88;
		}
	} else if (kind == 1) {
		float segment = floor(transverse ? world.x : world.z);
		color = vec3(0.37, 0.36, 0.32) * (0.85 + 0.23 * grain_hash(vec2(segment, sign(world.x))));
		color *= mix(0.66, 1.0, smoothstep(0.012, 0.13, world.y + 0.015 * max(0.0, abs(world.x) - 14.0)));
	} else {
		color = vec3(0.51, 0.258, 0.052);
	}
	// Poros menores que uma junta e manchas de respingo rente à sarjeta.
	float pores = grain_noise(projected * 164.0);
	float splash = grain_noise(projected * 18.0);
	float coarse = mix(1.0, 0.62 + 0.7 * pores, 1.0 - smoothstep(0.003, 0.018, pixel));
	color *= coarse * mix(0.71, 1.2, splash);
	color *= clamp(0.54 + aggregate * 1.55, 0.62, 1.27);
	color *= 1.0 - 0.45 * border * smoothstep(0.4, 0.85, splash);
	color *= 1.0 - (1.0 - stain) * (0.13 + 0.20 * border);
	ALBEDO = color * (1.0 - 0.42 * joints) * (1.0 - 0.39 * film);
	ROUGHNESS = clamp(0.66 + 0.22 * texture_roughness - stone_polish - 0.53 * film + 0.10 * joints, 0.14, 0.97);
	SPECULAR = 0.44;

	// As rampas e as pastilhas mantêm o relevo próprio da malha.
	vec3 relief = axis_u * detail_normal.x + axis_v * detail_normal.y;
	relief -= n * dot(n, relief);
	NORMAL = normalize(mat3(VIEW_MATRIX) * (n + relief * mix(0.27, 0.13, film)));
}
