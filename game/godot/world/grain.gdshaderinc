// The surfaces of game/crates/dc-surfaces, in the order of its `Finish`: change both
// together. Each layer has how light the surface is in r (half of it), its slope
// across and up in g and b, and in a whether it is the material or a joint or hole.
const int GRAIN_PAINT = 0;
const int GRAIN_SCRATCHED = 1;
const int GRAIN_BRICK = 2;
const int GRAIN_BLOCK = 3;
const int GRAIN_TILE = 4;
const int GRAIN_BOARDS = 5;
const int GRAIN_GRANITE = 6;
const int GRAIN_ASPHALT = 7;
const int GRAIN_WORN = 8;
const int GRAIN_CRACKS = 9;
const int GRAIN_CEMENT = 10;
/// Not a surface: how far the nearest long crack of a road is in r, of SPLIT_REACH
/// metres, how wide it is in g and how thick its tar in b.
const int GRAIN_SPLITS = 11;
const float SPLIT_REACH = 0.25;
/// Width and height of each, m; the tiles for one of 5 cm.
vec2 grain_size(int i) {
	vec2 found = vec2(2.0);
	found = i == 1 ? vec2(1.6) : found;
	found = i == 2 ? vec2(1.84, 1.80) : found;
	found = i == 3 ? vec2(1.6) : found;
	found = i == 4 ? vec2(0.8) : found;
	found = i == 5 ? vec2(2.4) : found;
	found = i == 6 ? vec2(1.0) : found;
	found = i == 7 ? vec2(1.4) : found;
	found = i == 8 ? vec2(1.4) : found;
	found = i == 9 ? vec2(4.0) : found;
	found = i == 10 ? vec2(2.0) : found;
	found = i == 11 ? vec2(12.0) : found;
	return found;
}

uniform sampler2DArray grain_map : filter_linear_mipmap_anisotropic, repeat_enable;

/// What a pixel adds to the flat surface it is on: `lean` is how much its normal
/// turns across and up, `height` what was drawn on it in metres.
struct Relief {
	vec2 lean;
	float height;
};

// `p` is metres across and up the surface. Returns how light it is around 1, the
// slope in yz and 1 on the material in a.
vec4 grain(int layer, vec2 p, vec2 dx, vec2 dy) {
	vec2 size = grain_size(layer);
	vec4 t = textureGrad(grain_map, vec3(p / size, float(layer)), dx / size, dy / size);
	return vec4(t.r * 2.0, (t.gb - 0.502) * 2.0, t.a);
}

// Where the normal of a pixel goes, in the world, for the relief it has. `p` is the
// same metres as above, `pixel` how many of them one pixel covers: steps in height
// are as steep as that lets them be, and fade before they shimmer.
vec3 leaning(Relief relief, vec3 at, vec2 p, float pixel) {
	vec3 px = dFdx(at);
	vec3 py = dFdy(at);
	vec2 dx = dFdx(p);
	vec2 dy = dFdy(p);
	vec2 dh = vec2(dFdx(relief.height), dFdy(relief.height));
	float turn = dx.x * dy.y - dy.x * dx.y;
	if (abs(turn) < 1e-12) {
		return vec3(0.0);
	}
	vec2 slope = vec2(dh.x * dy.y - dh.y * dx.y, dh.y * dx.x - dh.x * dy.x) / turn;
	// Gentle slopes come out as noise, which a wet road would mirror.
	float seen = smoothstep(0.05, 0.14, length(slope)) * (1.0 - smoothstep(0.004, 0.018, pixel));
	vec2 lean = relief.lean - clamp(slope, vec2(-0.4), vec2(0.4)) * seen;
	vec3 across = (px * dy.y - py * dx.y) / turn;
	vec3 upward = (py * dx.x - px * dy.x) / turn;
	return across * lean.x + upward * lean.y;
}
