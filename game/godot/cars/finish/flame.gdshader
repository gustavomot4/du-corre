shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled;

// Fire at the mouth of the exhaust. UV.y runs from the pipe to the tip.
// `heat` is unburnt fuel going off, orange; `gas` is nitrous, blue and steady.
uniform float heat;
uniform float gas;
uniform float seed;

float wave(vec2 p) {
	return sin(p.x * 11. + seed) * .5 + sin(p.y * 17. - TIME * 61. + seed * 3.) * .3 + sin(p.y * 41. - TIME * 97.) * .2;
}

float tongue(vec2 at, float reach, float wide) {
	float along = at.y / max(reach, .001);
	float width = wide * sqrt(max(along, 0.) + .05) * (1. - along) * 1.9;
	float side = abs(at.x + .05 * along * wave(at));
	return smoothstep(width, width * .15, side) * step(along, 1.) * smoothstep(1., .35, along);
}

void fragment() {
	vec2 at = vec2(UV.x - .5, UV.y);
	float fire = tongue(at, .35 + .62 * heat, .30) * smoothstep(0., .25, heat);
	float core = tongue(at, .16 + .3 * heat, .17) * smoothstep(0., .25, heat);
	float blue = tongue(at, .32 + .1 * wave(at * 3.), .16) * gas;
	ALBEDO = vec3(3.2, .95, .16) * fire + vec3(3.4, 2.5, 1.5) * core + vec3(.22, .55, 3.4) * blue
		+ vec3(1.3, 1.6, 2.2) * blue * smoothstep(.25, 0., UV.y);
}
