// Railings, fences and gates one can see through. COLOR as in trim.gdshader, with
// the style in b: 0 plain bars, 1 closer bars, 2 wire mesh, 3 the electric wires
// over a wall, 4 a balustrade of plaster, 5 the lattice of a mast, 6 a string of
// bulbs. UV is metres along and above the foot; on a mast, 0 to 1 across and one
// unit a cell; on a string, one unit a span and 0 to 1 up. Far away every other bar
// goes and the ones left get twice as wide, so that they never shimmer.
shader_type spatial;
render_mode cull_disabled;

#include "res://world/building_style.gdshaderinc"
#include "res://world/street_glow.gdshaderinc"

uniform float night = 1.0;
uniform float wetness = 0.0;

varying vec3 at;
varying vec3 out_dir;
varying flat vec4 data;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = NORMAL;
	data = COLOR;
}

vec3 bars_paints(int i) {
	vec3 found = vec3(0.022, 0.022, 0.024);
	found = i == 1 ? vec3(0.030, 0.060, 0.045) : found;
	found = i == 2 ? vec3(0.33, 0.33, 0.32) : found;
	found = i == 3 ? vec3(0.070, 0.048, 0.034) : found;
	found = i == 4 ? vec3(0.16, 0.165, 0.17) : found;
	return found;
}

void fragment() {
	int seed = int(data.r * 255.0 + 0.5);
	int style = int(data.b * 255.0 + 0.5);
	vec2 aa = fwidth(UV) * 0.7 + 0.0005;
	float cover;
	vec3 glow = vec3(0.0);
	vec3 tone = vec3(-1.0);
	if (style == 4) {
		// Little vases between two rails.
		float step_m = 0.21;
		float x = abs(fract(UV.x / step_m) - 0.5) * step_m;
		float y = clamp((UV.y - 0.13) / 0.62, 0.0, 1.0);
		float wide = 0.030 + 0.034 * pow(sin(3.1416 * pow(y, 0.62)), 2.0);
		cover = mix(within(x, wide, max(aa.x, 0.0005)), 0.45, smoothstep(0.03, 0.09, aa.x));
		cover = max(cover, max(step(UV.y, 0.13), step(0.75, UV.y)));
		cover = max(cover, within(abs(fract(UV.x / 2.6) - 0.5) * 2.6, 0.14, 0.0005));
		tone = trim_tone(LANDMARK, seed) * (0.8 + 0.25 * noise(at.xz * 3.0 + UV.y));
	} else if (style == 5) {
		float legs = min(UV.x, 1.0 - UV.x);
		float v = fract(UV.y);
		float ties = min(v, 1.0 - v);
		float cross_ties = min(abs(UV.x - v), abs(UV.x - 1.0 + v)) * 0.7;
		float wide = max(0.045, max(aa.x, aa.y) * 0.8);
		cover = max(within(legs, wide * 1.3, 0.0005), max(within(ties, wide * 0.7, 0.0005), within(cross_ties, wide * 0.6, 0.0005)));
		cover = mix(cover, 0.42, smoothstep(0.12, 0.35, max(aa.x, aa.y)));
		// Red and white against the aeroplanes, and lit from below for show.
		tone = mix(vec3(0.36, 0.36, 0.35), vec3(0.40, 0.045, 0.025), step(0.5, fract(at.y / 22.0)));
		if (seed == 7) {
			// The tower of a power line: bare steel, and dark at night.
			tone = vec3(0.30, 0.31, 0.32);
		}
		glow = (seed == 7 || seed == 8 ? vec3(0.0) : tone) * mix(vec3(0.45, 0.62, 1.0), vec3(1.0, 0.8, 0.5), step(0.5, float(seed == 3))) * night * 1.3;
	} else if (style == 6) {
		// Hangs from both ends of each span, 3 m or so apart.
		float t = fract(UV.x) * 2.0 - 1.0;
		float hang = 0.30 + 0.62 * t * t;
		float slope = 1.24 * t * 2.0 * 0.7 / 3.0;
		float d = abs(UV.y - hang) * 0.7 / sqrt(1.0 + slope * slope);
		float wide = max(0.006, aa.y * 0.5);
		vec2 bulb = vec2((fract(UV.x * 8.0) - 0.5) * 0.375, (UV.y - hang) * 0.7 + 0.045);
		float size = max(0.034, max(aa.x * 3.0, aa.y * 0.7) * 0.8);
		float lit = 1.0 - smoothstep(size * 0.8, size, length(bulb));
		cover = max(within(d, wide, 0.0005) * step(aa.y, 0.06), lit);
		tone = mix(vec3(0.02), vec3(0.6, 0.45, 0.25), lit);
		glow = vec3(1.0, 0.62, 0.26) * lit * night * 2.6;
	} else if (style == 3) {
		float wide = max(0.004, aa.y);
		float wire = within((0.5 - abs(fract(UV.y / 0.13) - 0.5)) * 0.13, wide, 0.0005);
		float post = within((0.5 - abs(fract(UV.x / 2.6) - 0.5)) * 2.6, max(0.012, aa.x), 0.0005);
		cover = max(wire * step(aa.y, 0.030), post);
	} else if (style == 2) {
		vec2 q = vec2(UV.x + UV.y, UV.x - UV.y) / 0.09;
		vec2 edge = (0.5 - abs(fract(q) - 0.5)) * 0.09;
		float wide = max(0.004, 0.35 * max(aa.x, aa.y));
		cover = max(1.0 - smoothstep(wide, wide + aa.x, min(edge.x, edge.y)), within(abs(fract(UV.x / 2.5) - 0.5) * 2.5, 0.03, aa.x));
		cover = mix(cover, 0.30, smoothstep(0.012, 0.04, max(aa.x, aa.y)));
	} else {
		float coarser = exp2(clamp(ceil(log2(max(aa.x, 0.001) / 0.013)), 0.0, 4.0));
		float step_m = (style == 1 ? 0.11 : 0.14) * coarser;
		float across = (0.5 - abs(fract(UV.x / step_m) - 0.5)) * step_m;
		float bar = within(across, 0.011 * coarser, 0.0005);
		float rail_wide = max(0.022, aa.y);
		float rail = max(within(abs(UV.y - 0.12), rail_wide, 0.0005), within(abs(fract((UV.y - 0.98) / 0.8 + 0.5) - 0.5) * 0.8, rail_wide, 0.0005));
		cover = max(bar, rail);
	}
	// Coverage by a fixed pattern of dots on the screen.
	float dots = fract(52.9829189 * fract(dot(floor(FRAGCOORD.xy), vec2(0.06711056, 0.00583715))));
	if (cover < mix(0.5, dots, 0.92)) {
		discard;
	}
	// The fence of the church of São Luís is black.
	bool church = seed == 11 && int(data.a * 255.0 + 0.5) == LANDMARK;
	bool palace = seed == 160 && int(data.a * 255.0 + 0.5) == LANDMARK;
	tone = tone.r >= 0.0 ? tone : palace ? (style == 1 ? vec3(0.215, 0.030, 0.022) : vec3(0.30, 0.27, 0.22)) : church ? bars_paints(0) : (style == 2 ? (seed == 7 ? vec3(0.055, 0.062, 0.058) : vec3(0.19, 0.195, 0.20)) : bars_paints(pick(seed, 5)));
	ALBEDO = tone * mix(1.0, 0.85, wetness);
	EMISSION = glow;
	ROUGHNESS = 0.55;
	METALLIC = 0.0;
	NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
	if (lamp_power > 0.0) {
		EMISSION += ALBEDO * street_glow(at, out_dir, style == 5 ? 99.0 : (style == 6 ? 3.2 : max(UV.y, 0.0)), length(VERTEX));
	}
}
