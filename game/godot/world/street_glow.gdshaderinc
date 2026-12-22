// Street light on walls far from the real lamps: it climbs from the ground and
// dies out above them. `lamp_map` has the light of every lamp of the city on the
// ground (r = white LED, g = sodium).
uniform sampler2D lamp_map : filter_linear, repeat_disable, hint_default_black;
uniform vec4 lamp_area = vec4(0.0, 0.0, 1.0, 1.0);
uniform vec3 led_color : source_color = vec3(0.86, 0.93, 1.0);
uniform vec3 sodium_color : source_color = vec3(1.0, 0.69, 0.35);
uniform float lamp_power = 0.0;
uniform vec2 lamp_fade = vec2(40.0, 62.0);

vec3 street_glow(vec3 at, vec3 out_dir, float height, float distance_m) {
	vec2 probe = at.xz + normalize(out_dir.xz + vec2(0.0001)) * 2.5;
	vec2 light = texture(lamp_map, (probe - lamp_area.xy) / lamp_area.zw).rg;
	float reach = exp(-max(height - 5.0, 0.0) * 0.16) * 0.8 * smoothstep(lamp_fade.x, lamp_fade.y, distance_m);
	// What the street itself throws back up, which no real light does here.
	reach += 0.16 * exp(-height * 0.035);
	return (led_color * light.r + sodium_color * light.g) * lamp_power * reach;
}
