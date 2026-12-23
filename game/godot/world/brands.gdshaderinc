// The adverts of the brands in game/data/shops.toml, drawn by brand_signs.gd: one
// cell of 4:1 for each brand, two columns. In a cell, the symbol takes the first
// quarter and the name stands over the slogan in the rest, on the brand's colour.
uniform sampler2D brand_map : source_color, hint_default_black, repeat_disable, filter_linear_mipmap_anisotropic;

const int BRAND_ROWS = 10;
const vec2 BRAND_CELL = vec2(0.5, 1.0 / 10.0);

/// `q` goes from 0 to 1 across the cell and from 0 to 1 down it. `dx` and `dy` are
/// its derivatives, taken before any branch or fract().
vec3 brand_ad(int brand, vec2 q, vec2 dx, vec2 dy) {
	vec2 cell = vec2(float(brand % 2), float(brand / 2));
	// Half a texel inside, so that a neighbour never bleeds in.
	vec2 inner = clamp(q, vec2(0.004), vec2(0.996));
	return textureGrad(brand_map, (cell + inner) * BRAND_CELL, dx * BRAND_CELL, dy * BRAND_CELL).rgb;
}
