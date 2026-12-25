// What walls are made of, with its relief. After building_style.gdshaderinc. A shader
// first picks the `Coat` of a point, with no texture read, and then has it `laid` in
// a single place: with the reading inside every kind of wall, the graphics card took
// twenty seconds to build the shader of the buildings.
#include "res://world/grain.gdshaderinc"

/// Metal and glass, with no grain.
const int GRAIN_NONE = -1;

struct Coat {
	int grain;
	vec3 tone;
	float shine;
	/// Width of a tile, m.
	float tile;
	/// How much of its relief shows, and how much of its paint fell: from 0, none, to
	/// about 0.4.
	float bumps;
	float flaked;
};

Coat coat_of(int layer, vec3 tone) {
	Coat coat = Coat(layer, tone, 0.86, 0.05, 1.0, 0.0);
	if (layer == GRAIN_SCRATCHED || layer == GRAIN_BRICK || layer == GRAIN_BLOCK) {
		coat.shine = 0.93;
	} else if (layer == GRAIN_GRANITE) {
		coat.shine = 0.26;
	}
	return coat;
}

/// Glazed tile, `size` metres wide.
Coat tiled(vec3 tone, float size) {
	Coat coat = coat_of(GRAIN_TILE, tone);
	coat.tile = size;
	return coat;
}

/// Painted render, smooth or scratched downwards with a float.
Coat rendered(vec3 tone, bool scratched, float fallen) {
	Coat coat = coat_of(scratched ? GRAIN_SCRATCHED : GRAIN_PAINT, tone);
	coat.flaked = max(fallen, 0.0);
	return coat;
}

// Colour and roughness of a coat. `m` is metres along the wall and above the street,
// and `s` tells one building from the next. Adds what sticks out to `relief`.
vec4 laid(Coat coat, vec2 m, float s, vec2 dx, vec2 dy, inout Relief relief) {
	if (coat.grain == GRAIN_NONE) {
		return vec4(coat.tone, coat.shine);
	}
	float pixel = length(dx) + length(dy);
	bool brick = coat.grain == GRAIN_BRICK;
	bool tile = coat.grain == GRAIN_TILE;
	float scale = tile ? 0.05 / coat.tile : 1.0;
	vec4 g = grain(coat.grain, m * scale, dx * scale, dy * scale);
	vec3 tone = coat.tone;
	float shine = coat.shine;
	if (brick || tile || coat.grain == GRAIN_BLOCK) {
		// Each piece a little different, and what holds them together.
		vec2 piece = tile ? vec2(coat.tile) : (brick ? vec2(0.23, 0.075) : vec2(0.4, 0.2));
		vec2 q = m / piece;
		q.x += tile ? 0.0 : 0.5 * mod(floor(q.y), 2.0);
		float seen = 1.0 - smoothstep(piece.y * 0.25, piece.y, pixel);
		vec3 joint = tile ? mix(tone * 0.62, vec3(0.17, 0.162, 0.148), 0.5) : (brick ? vec3(0.225, 0.212, 0.188) : tone);
		tone *= 1.0 + (brick ? 0.32 : 0.19) * (mix(0.5, hash(floor(q)), seen) - 0.5);
		tone = mix(joint, tone, g.a);
		shine = tile ? mix(0.9, 0.24, g.a) : shine;
	} else if (coat.grain == GRAIN_BOARDS) {
		tone *= 0.88 + 0.24 * noise(m * vec2(0.7, 0.4));
	}
	tone *= g.r;
	relief.lean += g.yz * coat.bumps;
	if (coat.flaked <= 0.0 || pixel > 0.3) {
		return vec4(tone, shine);
	}
	// Paint that let go of a damp wall, down to the cement: more of it near the ground.
	float level = noise(m * vec2(0.45, 0.6) + s) * 0.55 + 0.22 * exp(-max(m.y, 0.0) * 0.8) - (0.86 - coat.flaked);
	if (level < -0.45) {
		return vec4(tone, shine);
	}
	level += noise(m * 1.9 + s) * 0.27 + noise(m * 7.0 + s) * 0.12 + noise(m * 25.0) * 0.06;
	float gone = smoothstep(0.0, 0.012 + 0.25 * pixel, level);
	if (gone <= 0.0) {
		return vec4(tone, shine);
	}
	g = grain(GRAIN_CEMENT, m, dx, dy);
	// Here and there the coat under the last one shows round the hole.
	float under = (1.0 - smoothstep(0.01, 0.05 + 0.25 * pixel, level)) * smoothstep(0.35, 0.65, noise(m * 2.7 + s + 30.0));
	vec3 cement = vec3(0.205, 0.194, 0.174) * g.r * (0.85 + 0.3 * noise(m * 3.0 + s));
	cement = mix(cement, mix(tone, vec3(0.40, 0.385, 0.35), 0.6), under * 0.6);
	relief.lean = mix(relief.lean, g.yz, gone);
	relief.height -= 0.0025 * gone;
	return vec4(mix(tone, cement, gone), mix(shine, 0.95, gone));
}
