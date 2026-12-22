shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled;

uniform float brightness = 0.05;

void fragment() {
	// Thinner than a pixel, UV runs past its ends; without the limit the drops
	// would take light away.
	float across = max(1.0 - abs(UV.x - 0.5) * 2.0, 0.0);
	float along = smoothstep(0.0, 0.35, UV.y) * smoothstep(1.0, 0.75, UV.y);
	// Drops against the lens would draw thick bars.
	float near = smoothstep(0.6, 2.5, -VERTEX.z);
	ALBEDO = vec3(0.72, 0.82, 1.0) * brightness * across * along * near;
}
