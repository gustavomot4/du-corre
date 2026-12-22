// Tree leaves: cut-out sprigs that sway. After art/lab/canopy.gdshader.
shader_type spatial;
render_mode cull_disabled, diffuse_lambert_wrap;

uniform sampler2D sprig : filter_linear_mipmap, repeat_disable;
uniform vec3 tint : source_color = vec3(0.30, 0.46, 0.17);

uniform sampler2D lamp_map : filter_linear, repeat_disable, hint_default_black;
uniform vec4 lamp_area = vec4(0.0, 0.0, 1.0, 1.0);
uniform vec3 led_color : source_color = vec3(0.86, 0.93, 1.0);
uniform vec3 sodium_color : source_color = vec3(1.0, 0.69, 0.35);
uniform float lamp_power = 0.0;
uniform vec2 lamp_fade = vec2(40.0, 62.0);

varying flat float luck;
varying flat vec3 lamps;
varying float shade;

void vertex() {
	luck = COLOR.r;
	shade = UV2.x;
	vec3 p = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec2 light = textureLod(lamp_map, (MODEL_MATRIX[3].xz - lamp_area.xy) / lamp_area.zw, 0.0).rg;
	// The lamps hang at the height of the crown: they light its lower half.
	lamps = (led_color * light.r + sodium_color * light.g) * lamp_power * exp(-max(VERTEX.y - 5.0, 0.0) * 0.5);
	float gust = sin(TIME * 1.32 + dot(p, vec3(0.31, 0.12, 0.27)));
	float flick = sin(TIME * 3.1 + dot(p, vec3(4.3, 0.2, 3.7)));
	VERTEX += vec3(0.032, 0.005, 0.013) * gust + vec3(0.012, 0.009, -0.006) * flick;
}

void fragment() {
	vec4 leaf = texture(sprig, UV);
	ALPHA = leaf.a;
	ALPHA_SCISSOR_THRESHOLD = 0.4;
	vec3 color = mix(tint, tint * vec3(1.25, 0.95, 0.7), luck) * shade;
	ALBEDO = color * leaf.r / max(leaf.a, 0.3);
	ROUGHNESS = 0.7;
	SPECULAR = 0.2;
	EMISSION = ALBEDO * lamps * 0.6 * smoothstep(lamp_fade.x, lamp_fade.y, length(VERTEX));
	BACKLIGHT = ALBEDO * vec3(0.34, 0.42, 0.12);
}
