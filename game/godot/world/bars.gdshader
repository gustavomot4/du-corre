// Railings, fences and gates one can see through. COLOR as in trim.gdshader, with
// the style in b: 0 plain bars, 1 closer bars, 2 wire mesh, 3 the electric wires
// over a wall. UV is metres along and above the foot. Far away every other bar
// goes and the ones left get twice as wide, so that they never shimmer.
shader_type spatial;
render_mode cull_disabled;

#include "res://world/building_style.gdshaderinc"
#include "res://world/street_glow.gdshaderinc"

uniform float wetness = 0.0;

varying vec3 at;
varying vec3 out_dir;
varying flat vec4 data;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = NORMAL;
	data = COLOR;
}

void fragment() {
	int seed = int(data.r * 255.0 + 0.5);
	int style = int(data.b * 255.0 + 0.5);
	vec2 aa = fwidth(UV) * 0.7 + 0.0005;
	float cover;
	if (style == 3) {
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
	const vec3 PAINTS[5] = {vec3(0.022, 0.022, 0.024), vec3(0.030, 0.060, 0.045), vec3(0.33, 0.33, 0.32), vec3(0.070, 0.048, 0.034), vec3(0.16, 0.165, 0.17)};
	ALBEDO = (style == 2 ? vec3(0.19, 0.195, 0.20) : PAINTS[pick(seed, 5)]) * mix(1.0, 0.85, wetness);
	ROUGHNESS = 0.55;
	METALLIC = 0.0;
	NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
	if (lamp_power > 0.0) {
		EMISSION = ALBEDO * street_glow(at, out_dir, max(UV.y, 0.0), length(VERTEX));
	}
}
