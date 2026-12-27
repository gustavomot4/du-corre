// A drop that broke on the ground: six bits of water, each on an arc of its own, and the
// low crown they leave. Always upright and turned to the view.
shader_type spatial;
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled, fog_disabled;

/// How much of the light around they give back.
uniform float brightness = 0.26;

varying flat float luck;
varying flat float age;

void vertex() {
	age = INSTANCE_CUSTOM.y;
	luck = fract(sin(float(INSTANCE_ID) * 12.9898) * 43758.5453);
	MODELVIEW_MATRIX = VIEW_MATRIX * mat4(
		INV_VIEW_MATRIX[0], vec4(0.0, 1.0, 0.0, 0.0), INV_VIEW_MATRIX[2], MODEL_MATRIX[3]
	);
	VERTEX *= mix(0.6, 1.25, fract(luck * 7.3));
}

void fragment() {
	vec2 p = vec2(UV.x * 2.0 - 1.0, (1.0 - UV.y) * 1.3);
	float light = 0.0;
	for (int i = 0; i < 6; i++) {
		float aside = fract(luck * (3.1 + float(i) * 5.7));
		float leap = fract(luck * (9.7 + float(i) * 2.3));
		float high = (1.6 + 2.2 * leap) * age - (2.0 + 2.2 * leap) * age * age + 0.05;
		vec2 d = (p - vec2((aside * 2.0 - 1.0) * 0.85 * age, high)) * vec2(1.0, 0.7);
		light += exp(-dot(d, d) * 420.0);
	}
	float crown = length(p * vec2(1.0, 3.2)) - age * 0.5;
	light += 0.35 * exp(-crown * crown * 90.0) * (1.0 - age);
	ALBEDO = vec3(0.75, 0.86, 1.0) * min(light, 1.0) * (1.0 - age * age) * brightness;
}
