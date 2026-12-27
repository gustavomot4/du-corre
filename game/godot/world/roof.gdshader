// Roofs, parapets and the undersides of overhangs. COLOR as in facade.gdshader,
// but b is the heading of the long side of the building, in half turns, and a = 1
// on sloped faces, whose UV is metres along the eaves and up the slope. Flat roofs
// measure from the axes of the map, turned to the building.
shader_type spatial;

#include "res://world/paint.gdshaderinc"
#include "res://world/building_style.gdshaderinc"
#include "res://world/masonry.gdshaderinc"

uniform float wetness = 0.0;
uniform float night = 1.0;

varying vec3 at;
varying flat float down;
varying flat vec4 data;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	data = COLOR;
	down = step(NORMAL.y, -0.5);
}

// Rows of round tiles, each a little different and darker where they overlap.
vec3 clay(vec2 p, vec3 tone, float pixel) {
	vec2 tile = p / vec2(0.21, 0.36);
	float seen = 1.0 - smoothstep(0.03, 0.12, pixel);
	float round_back = 0.62 + 0.50 * sqrt(max(1.0 - pow(abs(fract(tile.x) * 2.0 - 1.0), 2.0), 0.0));
	float lap = mix(0.62, 1.0, smoothstep(0.0, 0.22, fract(tile.y)));
	float each = 0.80 + 0.42 * hash(floor(tile));
	return tone * mix(1.0, round_back * lap * each, seen);
}

void fragment() {
	int code = int(data.g * 255.0 + 0.5);
	int style = code & 15;
	int seed = int(data.r * 255.0 + 0.5);
	int typology = typology_of(style, seed);
	int kind = typology < 0 ? style : use_of(typology);
	float s = float(seed);
	float turn = data.b * PI;
	vec2 p = vec2(at.x * cos(turn) + at.z * sin(turn), at.z * cos(turn) - at.x * sin(turn));
	bool sloped = data.a > 0.0;
	vec2 aa = fwidth(sloped ? UV : p) * 0.7 + 0.0005;
	float pixel = max(aa.x, aa.y);
	float luck = hash(vec2(s, 3.0));
	float blotch = noise(at.xz * 0.35 + s) * 0.6 + noise(at.xz * 1.7 + s) * 0.4;
	vec3 color;
	float shine = 0.9;
	Relief relief = Relief(vec2(0.0), 0.0);
	vec2 dx = dFdx(p);
	vec2 dy = dFdy(p);
	bool raw = kind == GALLERY;
	Coat coat = raw ? coat_of(GRAIN_BOARDS, vec3(0.33, 0.32, 0.30)) : coat_of(down > 0.5 ? GRAIN_PAINT : GRAIN_NONE, trim_tone(style, seed) * 0.9);
	vec4 skin = laid(coat, p, s, dx, dy, relief);
	if (kind == PAINTED) {
		color = paint(data.r);
	} else if (kind == GALLERY) {
		// Raw concrete, cast between boards that run along the building.
		color = skin.rgb;
		// What the lamps throw on the square comes back up.
		EMISSION = color * down * night * vec3(0.20, 0.19, 0.17);
	} else if (down > 0.5) {
		color = skin.rgb;
	} else if (sloped && kind == INDUSTRIAL) {
		// Sheets of metal over a vault or between the glass of a saw.
		float rib = lines(UV.x, 0.34, 0.03, pixel);
		color = mix(vec3(0.300, 0.310, 0.315), vec3(0.215, 0.205, 0.190), float(typology == T_BRICKWORKS || luck > 0.6));
		color *= (1.0 - 0.28 * rib) * (0.62 + 0.55 * blotch);
		shine = 0.5;
	} else if (sloped) {
		vec3 tone = mix(vec3(0.205, 0.082, 0.045), vec3(0.290, 0.128, 0.070), luck);
		color = clay(UV, tone, pixel);
		// Lichen and soot of many summers.
		color = mix(color, vec3(0.075, 0.068, 0.055), 0.62 * smoothstep(0.42, 0.85, blotch) * (0.35 + 0.65 * hash(vec2(s, 6.0))));
	} else if (kind == INDUSTRIAL || (kind != OFFICE && kind != APARTMENTS && luck < 0.55 && typology != T_MODERN && typology != T_PALACETE)) {
		// Corrugated fibre cement or zinc, sheets two metres long.
		float wave = 0.5 + 0.5 * sin(p.x * 6.283 / 0.177);
		float seen = 1.0 - smoothstep(0.03, 0.10, pixel);
		color = mix(vec3(0.205, 0.200, 0.188), vec3(0.265, 0.275, 0.285), step(0.7, luck));
		color *= mix(1.0, 0.66 + 0.5 * wave, seen) * (0.86 + 0.24 * hash(floor(p / vec2(1.1, 1.83)) + s));
		color *= 1.0 - 0.4 * lines(p.y, 1.83, 0.02, pixel);
		color *= 0.62 + 0.55 * blotch;
	} else {
		// Slab with asphalt felt, silver paint or bare cement, stained by puddles.
		float cover = hash(vec2(s, 12.0));
		color = cover < 0.35 ? vec3(0.225, 0.218, 0.205) : (cover < 0.65 ? vec3(0.300, 0.300, 0.295) : (cover < 0.85 ? vec3(0.085, 0.085, 0.088) : vec3(0.215, 0.105, 0.070)));
		color *= 0.55 + 0.75 * blotch;
		vec4 g = grain(cover < 0.65 ? GRAIN_CEMENT : GRAIN_ASPHALT, p, dx, dy);
		relief.lean = g.yz;
		color *= g.r * (1.0 - 0.22 * lines(p.x, cover < 0.35 ? 3.0 : 1.0, 0.02, pixel));
	}
	NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(leaning(relief, at, p, pixel), 0.0)).xyz);
	float wet = wetness * (1.0 - down);
	float puddle = sloped || kind == INDUSTRIAL ? 0.0 : smoothstep(0.52, 0.62, blotch);
	ALBEDO = color * mix(1.0, 0.62, wet);
	ROUGHNESS = mix(shine, mix(0.5, 0.12, puddle), wet);
}
