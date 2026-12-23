// The papers of the street, drawn by street_paper.gd: posters, covers, stickers
// and the boards of the bus stops. Until it is there everything comes back with
// no alpha, and whoever asks paints something plain instead.
uniform sampler2D paper_map : source_color, hint_default_transparent, repeat_disable, filter_linear_mipmap_anisotropic;

const vec2 PAPER_TEXEL = vec2(1.0 / 1024.0, 1.0 / 2048.0);
const int PAPER_POSTERS = 16;
const int PAPER_COVERS = 28;
const int PAPER_PAGES = 4;
const int PAPER_STICKERS = 16;
const int PAPER_BOARDS = 3;

/// `q` goes from 0 to 1 across the piece and from 0 to 1 down it. `dx` and `dy` are
/// its derivatives, taken before any branch or fract().
vec4 paper_piece(vec2 corner, vec2 size, vec2 q, vec2 dx, vec2 dy) {
	vec2 inner = clamp(q * size, vec2(1.0), size - 1.0);
	return textureGrad(paper_map, (corner + inner) * PAPER_TEXEL, dx * size * PAPER_TEXEL, dy * size * PAPER_TEXEL);
}

vec4 paper_poster(int i, vec2 q, vec2 dx, vec2 dy) {
	return paper_piece(vec2(float(i % 4), float(i / 4)) * vec2(256.0, 384.0), vec2(256.0, 384.0), q, dx, dy);
}

/// The 28 covers, and the front pages after them.
vec4 paper_cover(int i, vec2 q, vec2 dx, vec2 dy) {
	return paper_piece(vec2(0.0, 1536.0) + vec2(float(i % 16), float(i / 16)) * vec2(64.0, 96.0), vec2(64.0, 96.0), q, dx, dy);
}

vec4 paper_sticker(int i, vec2 q, vec2 dx, vec2 dy) {
	return paper_piece(vec2(0.0, 1728.0) + vec2(float(i % 8), float(i / 8)) * vec2(128.0, 64.0), vec2(128.0, 64.0), q, dx, dy);
}

/// Wide strips: 0 what a newsstand sells, 1 the bus stop.
vec4 paper_strip(int i, vec2 q, vec2 dx, vec2 dy) {
	return paper_piece(vec2(0.0, 1856.0 + 64.0 * float(i)), vec2(512.0, 64.0), q, dx, dy);
}

/// The lines of a bus stop.
vec4 paper_board(int i, vec2 q, vec2 dx, vec2 dy) {
	return paper_piece(vec2(512.0 + 144.0 * float(i), 1856.0), vec2(144.0, 192.0), q, dx, dy);
}
