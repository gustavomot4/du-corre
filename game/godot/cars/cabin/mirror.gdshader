shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, fog_disabled;

#include "res://cars/cabin/window_light.gdshaderinc"

// All the mirrors share one picture taken from the back of the car. Each pixel
// looks up the direction it reflects, so moving the head moves the picture.

uniform sampler2D rear_view : source_color, repeat_disable, filter_linear;
/// Half the picture's opening, tangent, across and up.
uniform vec2 opening_tan = vec2(1.0, 0.32);
uniform vec3 pivot;
/// The mirror's own axes in the car.
uniform mat3 stance;
/// The one inside only sees what the rear window lets through.
uniform bool inside = false;
uniform float powered = 0.0;

varying vec3 at;
varying vec3 seen;

void vertex() {
	at = stance * VERTEX + pivot;
	vec3 eye = (inverse(MODEL_MATRIX) * INV_VIEW_MATRIX * vec4(0.0, 0.0, 0.0, 1.0)).xyz;
	seen = stance * (VERTEX - eye);
}

void fragment() {
	vec3 bounce = reflect(normalize(seen), stance[2]);
	float ahead = max(bounce.z, 0.02);
	vec2 uv = 0.5 - 0.5 * bounce.xy / (ahead * opening_tan);
	vec2 edge = smoothstep(vec2(0.0), vec2(0.03), uv) * smoothstep(vec2(1.0), vec2(0.97), uv);
	vec3 picture = textureLod(rear_view, uv, 0.0).rgb * edge.x * edge.y * powered;
	if (inside) {
		picture *= mix(0.03, 1.0, through_windows(at, bounce));
	}
	ALBEDO = picture * vec3(0.82, 0.86, 0.88) + vec3(0.002, 0.0024, 0.003);
}
