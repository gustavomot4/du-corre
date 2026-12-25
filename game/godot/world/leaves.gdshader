// Tree leaves: cut-out sprigs that sway. After art/lab/canopy.gdshader. The
// pictures come from dc_surfaces::leaves: light, two numbers of each leaf, cover.
shader_type spatial;
render_mode cull_disabled, diffuse_lambert_wrap;

uniform sampler2DArray sheets : filter_linear_mipmap_anisotropic, repeat_disable;
uniform vec3 tint : source_color = vec3(0.36, 0.50, 0.17);

uniform sampler2D lamp_map : filter_linear, repeat_disable, hint_default_black;
uniform vec4 lamp_area = vec4(0.0, 0.0, 1.0, 1.0);
uniform vec3 led_color : source_color = vec3(0.86, 0.93, 1.0);
uniform vec3 sodium_color : source_color = vec3(1.0, 0.69, 0.35);
uniform float lamp_power = 0.0;
uniform vec2 lamp_fade = vec2(40.0, 62.0);
uniform float wetness = 0.0;

// One flowering tree in so many of those that can.
const float IN_FLOWER = 0.34;

varying flat float luck;
varying flat vec3 lamps;
varying flat float sheet;
varying float shade;
varying flat float bloom;

void vertex() {
	luck = COLOR.r;
	shade = UV2.x;
	bloom = UV2.y * step(1.0 - IN_FLOWER, luck);
	sheet = floor(UV.x * 0.5);
	UV.x -= sheet * 2.0;
	vec3 p = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec2 light = textureLod(lamp_map, (MODEL_MATRIX[3].xz - lamp_area.xy) / lamp_area.zw, 0.0).rg;
	// The lamps hang at the height of the crown: they light its lower half.
	lamps = (led_color * light.r + sodium_color * light.g) * lamp_power * exp(-max(VERTEX.y - 5.0, 0.0) * 0.5);
	float gust = sin(TIME * 1.32 + dot(p, vec3(0.31, 0.12, 0.27)));
	float flick = sin(TIME * 3.1 + dot(p, vec3(4.3, 0.2, 3.7)));
	VERTEX += vec3(0.032, 0.005, 0.013) * gust + vec3(0.012, 0.009, -0.006) * flick;
}

void fragment() {
	vec4 leaf = texture(sheets, vec3(UV, sheet));
	// A piece seen from its edge is a line, which no twig looks like.
	vec3 face = normalize(cross(dFdx(VERTEX), dFdy(VERTEX)));
	ALPHA = leaf.a * smoothstep(0.04, 0.20, abs(dot(face, VIEW)));
	ALPHA_SCISSOR_THRESHOLD = 0.4;
	// Each tree leans to olive or to deep green, and each leaf a little on its own.
	vec3 color = mix(tint * vec3(0.80, 0.94, 0.92), tint * vec3(1.28, 1.0, 0.72), luck);
	color *= mix(vec3(0.80, 0.86, 0.90), vec3(1.26, 1.14, 0.96), leaf.g);
	vec3 petal = luck > 1.0 - IN_FLOWER * 0.5 ? vec3(0.86, 0.55, 0.03) : vec3(0.72, 0.20, 0.42);
	color = mix(color, petal * mix(0.75, 1.15, leaf.g), bloom * step(0.14, leaf.b));
	ALBEDO = color * leaf.r * shade;
	// Every leaf looks its own way.
	NORMAL = normalize(NORMAL + (vec3(leaf.gb, 0.5) - 0.5) * vec3(0.9, 0.9, 0.0));
	ROUGHNESS = mix(0.78, 0.5, wetness);
	SPECULAR = mix(0.12, 0.3, wetness);
	EMISSION = ALBEDO * lamps * 0.6 * smoothstep(lamp_fade.x, lamp_fade.y, length(VERTEX));
	BACKLIGHT = ALBEDO * mix(vec3(0.42, 0.52, 0.14), vec3(0.4), bloom);
}
