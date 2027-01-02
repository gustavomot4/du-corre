shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_schlick_ggx;

// Clear resin of a gear knob with something inside. The cabin tells it the same things it
// tells every surface; the light of the street comes in through the windows here too.

#include "res://cars/cabin/window_light.gdshaderinc"

uniform vec4 base : source_color = vec4(0.9, 0.7, 0.35, 1.0);
uniform float work_light = 0.0;

instance uniform vec4 turn = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec3 pivot = vec3(0.0);

varying vec3 at;
varying flat vec3 axis_x;
varying flat vec3 axis_y;
varying flat vec3 axis_z;

vec3 rotated(vec3 v, vec4 q) {
	return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

void vertex() {
	at = rotated(VERTEX, turn) + pivot;
	mat3 to_view = mat3(VIEW_MATRIX * MODEL_MATRIX);
	vec4 back = vec4(-turn.xyz, turn.w);
	axis_x = to_view * rotated(vec3(1.0, 0.0, 0.0), back);
	axis_y = to_view * rotated(vec3(0.0, 1.0, 0.0), back);
	axis_z = to_view * rotated(vec3(0.0, 0.0, 1.0), back);
}

void fragment() {
	float facing = abs(dot(NORMAL, VIEW));
	float rim = pow(1.0 - facing, 3.0);
	ALBEDO = base.rgb;
	ROUGHNESS = 0.05;
	SPECULAR = 0.6;
	AO = 0.45;
	AO_LIGHT_AFFECT = 0.0;
	ALPHA = mix(0.16, 0.72, rim);
	vec3 ray = reflect(-VIEW, NORMAL);
	float panel = smoothstep(0.66, 0.76, ray.y) * smoothstep(0.42, 0.34, abs(ray.x + 0.1));
	EMISSION = (base.rgb * (0.10 + 0.5 * rim) + vec3(0.9 * panel)) * work_light;
	ALPHA = max(ALPHA, 0.8 * panel * work_light);
}

void light() {
	vec3 dir = vec3(dot(LIGHT, axis_x), dot(LIGHT, axis_y), dot(LIGHT, axis_z));
	float open = through_windows(at, dir) * ATTENUATION;
	float facing = clamp(dot(NORMAL, LIGHT), 0.0, 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR * open * facing / PI;
	float nh = clamp(dot(NORMAL, normalize(LIGHT + VIEW)), 0.0, 1.0);
	SPECULAR_LIGHT += LIGHT_COLOR * open * facing * pow(nh, 400.0) * 1.5;
}
