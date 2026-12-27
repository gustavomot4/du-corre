// The light of the street lamps on the ground, from `dc_world::LampMap`: one tile
// for each lit block of the city, and a plan that says which tile is whose.
uniform sampler2D lamp_map : filter_linear, repeat_disable, hint_default_black;
/// The number of the tile of each block, from 1, in two bytes; 0 is dark.
uniform sampler2D lamp_plan : filter_nearest, repeat_disable, hint_default_black;
/// World x and z of the corner of the plan, m.
uniform vec2 lamp_corner = vec2(0.0);

const float LAMP_BLOCK_M = 256.0;
/// Pixels of a block, and of its tile with the border around it.
const float LAMP_SIDE = 128.0;
const float LAMP_TILE = 130.0;
const int LAMP_ACROSS = 32;

/// White LED light in r and sodium light in g, at a place of the world.
vec2 lamp_light(vec2 place) {
	vec2 from = (place - lamp_corner) / LAMP_BLOCK_M;
	ivec2 block = ivec2(floor(from));
	ivec2 size = textureSize(lamp_plan, 0);
	if (any(lessThan(block, ivec2(0))) || any(greaterThanEqual(block, size))) {
		return vec2(0.0);
	}
	vec2 bytes = texelFetch(lamp_plan, block, 0).rg * 255.0 + 0.5;
	int tile = int(bytes.r) + int(bytes.g) * 256 - 1;
	if (tile < 0) {
		return vec2(0.0);
	}
	vec2 corner = vec2(float(tile % LAMP_ACROSS), float(tile / LAMP_ACROSS)) * LAMP_TILE;
	vec2 pixel = corner + 1.0 + (from - floor(from)) * LAMP_SIDE;
	return textureLod(lamp_map, pixel / vec2(textureSize(lamp_map, 0)), 0.0).rg;
}
