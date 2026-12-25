// Paint of a police car that is after somebody, over the body of the Hatch 03.
// Takes the place of `pintura` in auto_surface.gdshader and listens to the same
// uniforms, so CarFinish keeps talking to it: water, road dirt and scratches.
shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_schlick_ggx;

#include "res://police/livery.gdshaderinc"

uniform vec4 base_color : source_color;
uniform float wetness;
uniform float dirt;
// The tactical cars: graphite where the others are white and black for navy.
uniform float tactical = 0.0;
// The pillar between the doors, as in auto_surface: from, to, middle and half width.
uniform vec4 post = vec4(0.876, 1.361, 0.39, 0.049);
uniform sampler2D stencil : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;

varying vec3 panel;
varying vec3 sheet;
// Paint gone in a crash, 0 to 1. The sound mesh is white.
varying float scar;

void vertex() {
	panel = VERTEX;
	sheet = NORMAL;
	scar = 1.0 - COLOR.r;
}

float grain(vec2 cell) {
	return fract(sin(dot(cell, vec2(127.1, 311.7))) * 43758.5453);
}

void fragment() {
	vec3 n = normalize(sheet);
	vec3 color = patrol_paint(panel, n, stencil);
	float amber = smoothstep(0.1, 0.3, color.r - color.b);
	vec3 dark = mix(vec3(0.006, 0.007, 0.009), vec3(0.115, 0.122, 0.13), smoothstep(0.08, 0.6, color.b));
	color = mix(color, mix(dark, color, amber), tactical);
	float rough = 0.27 - 0.07 * wetness;
	float metal = 0.22;
	float coat = 0.9;
	// In a car whose pillar is part of the same sheet, it is black.
	if (abs(panel.x) > 0.55 && panel.y > post.x && panel.y < post.y && abs(panel.z - post.z) < post.w) {
		color = vec3(0.009, 0.012, 0.016);
		coat = 0.38;
	}
	vec2 uv = abs(n.x) > max(abs(n.y), abs(n.z)) ? panel.zy : (abs(n.y) > abs(n.z) ? panel.xz : panel.xy);
	float dust = dirt * (0.2 + 0.3 * grain(floor(uv * 206.0))) * (1.0 - smoothstep(0.15, 0.6, panel.y));
	color = mix(color, vec3(0.14, 0.104, 0.074), dust);
	rough += dust * 0.6;
	float worn = clamp(scar * 1.5 - 0.62 * grain(vec2(floor(uv.y * 260.0), floor(uv.x * 7.0))) - 0.3 * grain(floor(uv * 41.0)), 0.0, 1.0);
	float primer = smoothstep(0.03, 0.16, worn);
	float steel = smoothstep(0.34, 0.6, worn);
	color = mix(color, mix(vec3(0.2), vec3(0.36, 0.35, 0.34), steel), primer * 0.85);
	metal = mix(metal, mix(0.1, 0.82, steel), primer);
	rough = mix(rough, 0.5, primer);
	ALBEDO = color;
	METALLIC = metal;
	ROUGHNESS = rough;
	CLEARCOAT = coat * (1.0 - primer);
	CLEARCOAT_ROUGHNESS = 0.12;
}
