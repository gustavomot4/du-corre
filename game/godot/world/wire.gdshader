// Cables between the poles. Each is a flat ribbon with both edges in the same
// place: NORMAL is the way of the cable, UV.y its radius with the sign of the
// edge, in metres. The ribbon turns to the camera and is never thinner than a
// pixel: past that it fades instead of breaking into dashes.
shader_type spatial;
render_mode cull_disabled, shadows_disabled, unshaded, blend_mix, depth_draw_never;

uniform float night = 1.0;

varying float cover;

void vertex() {
	vec3 here = (MODELVIEW_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec3 way = normalize((MODELVIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
	vec3 side = normalize(cross(way, normalize(here)) + vec3(0.00001));
	float pixel = -here.z / (PROJECTION_MATRIX[1][1] * VIEWPORT_SIZE.y * 0.5);
	float radius = abs(UV.y);
	float drawn = max(radius, pixel * 0.85);
	cover = clamp(1.5 * radius / drawn, 0.30, 1.0);
	POSITION = PROJECTION_MATRIX * vec4(here + side * drawn * sign(UV.y), 1.0);
}

void fragment() {
	ALBEDO = mix(vec3(0.020, 0.021, 0.024), vec3(0.004, 0.004, 0.005), night);
	ALPHA = cover * (1.0 - smoothstep(140.0, 210.0, length(VERTEX)));
	FOG = vec4(0.0);
}
