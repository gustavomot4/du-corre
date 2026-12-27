// Cables between the poles. Each is a flat ribbon with both edges in the same
// place: NORMAL is the way of the cable, UV.y its radius with the sign of the
// edge, in metres. The ribbon turns to the camera and is never thinner than a
// pixel: past that it fades instead of breaking into dashes.
shader_type spatial;
render_mode cull_disabled, shadows_disabled, unshaded, blend_mix, depth_draw_never;

uniform float night = 1.0;

varying float cover;
/// The stays of a bridge have a colour of their own and are seen from kilometres away.
varying flat vec4 paint;
/// From the middle of the stay, and its radius, in pixels.
varying vec2 across;

void vertex() {
	vec3 here = (MODELVIEW_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec3 way = normalize((MODELVIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
	vec3 side = normalize(cross(way, normalize(here)) + vec3(0.00001));
	// The renderer turns the picture over: this one comes negative.
	float pixel = -here.z / (abs(PROJECTION_MATRIX[1][1]) * VIEWPORT_SIZE.y * 0.5);
	float radius = abs(UV.y);
	float drawn = max(radius, pixel * 0.85);
	paint = COLOR;
	cover = clamp(1.5 * radius / drawn, 0.30, 1.0);
	if (paint.b < 0.9) {
		drawn = radius * 1.4 + pixel;
		across = vec2(sign(UV.y) * drawn, radius) / pixel;
	}
	POSITION = PROJECTION_MATRIX * vec4(here + side * drawn * sign(UV.y), 1.0);
}

void fragment() {
	ALBEDO = mix(vec3(0.020, 0.021, 0.024), vec3(0.004, 0.004, 0.005), night);
	float away = length(VERTEX);
	float gone = smoothstep(140.0, 210.0, away);
	if (paint.b < 0.9) {
		// Lit from the decks at night. The air between takes some of it.
		ALBEDO = paint.rgb * paint.rgb * mix(vec3(0.62), vec3(0.50, 0.62, 0.22), night);
		gone = 1.0 - exp(-away / 2600.0);
	}
	float seen = cover;
	if (paint.b < 0.9) {
		// As much of the pixel as the stay covers: no steps, whatever the quality.
		float half_m = max(across.y * 1.3, min(0.42, 0.1 + 1.6 * across.y));
		seen = clamp(min(across.x + 0.5, half_m) - max(across.x - 0.5, -half_m), 0.0, 1.0);
	}
	ALPHA = seen * (1.0 - gone);
	FOG = vec4(0.0);
}
