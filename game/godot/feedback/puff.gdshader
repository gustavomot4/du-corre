// One soft puff of tyre smoke, spray or dust. Lit per vertex, so dozens of
// overlapping puffs stay cheap and still catch street lights and headlights.
shader_type spatial;
render_mode depth_draw_never, cull_disabled, shadows_disabled, diffuse_lambert_wrap, specular_disabled, vertex_lighting;

uniform sampler2D noise_map : repeat_enable, filter_linear_mipmap;
uniform vec3 tint : source_color = vec3(0.8, 0.81, 0.83);
uniform float density : hint_range(0.0, 1.0) = 0.5;
// How ragged the edge is, and over how many metres it melts into the ground.
uniform float wisps : hint_range(0.0, 1.0) = 0.6;
uniform float soft_m = 0.5;
// The road under the car, normal and offset. The depth texture would also know
// about walls, but costs a copy of the screen and comes out striped with MSAA.
uniform vec4 ground = vec4(0.0, 1.0, 0.0, -1000.0);

varying flat vec2 seed;
varying float height;

void vertex() {
	// Faces the camera and keeps the particle's scale and roll.
	mat4 facing = mat4(
		normalize(INV_VIEW_MATRIX[0]), normalize(INV_VIEW_MATRIX[1]),
		normalize(INV_VIEW_MATRIX[2]), MODEL_MATRIX[3]);
	float roll = INSTANCE_CUSTOM.x;
	mat4 spin = mat4(
		vec4(cos(roll), -sin(roll), 0.0, 0.0), vec4(sin(roll), cos(roll), 0.0, 0.0),
		vec4(0.0, 0.0, 1.0, 0.0), vec4(0.0, 0.0, 0.0, 1.0));
	mat4 size = mat4(
		vec4(length(MODEL_MATRIX[0].xyz), 0.0, 0.0, 0.0),
		vec4(0.0, length(MODEL_MATRIX[1].xyz), 0.0, 0.0),
		vec4(0.0, 0.0, length(MODEL_MATRIX[2].xyz), 0.0), vec4(0.0, 0.0, 0.0, 1.0));
	MODELVIEW_MATRIX = VIEW_MATRIX * facing * spin * size;
	height = dot((facing * spin * size * vec4(VERTEX, 1.0)).xyz, ground.xyz) - ground.w;
	// Smoke scatters light from every side: light it as if it faced the sky.
	NORMAL = normalize(inverse(mat3(facing * spin * size)) * vec3(0.0, 1.0, 0.0));
	seed = fract(vec2(float(INSTANCE_ID) * 0.6180, float(INSTANCE_ID) * 0.3819));
}

void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float disc = 1.0 - smoothstep(0.15, 1.0, length(p));
	float cloud = texture(noise_map, UV * 0.55 + seed).r;
	cloud *= 0.6 + 0.8 * texture(noise_map, UV * 1.3 - seed.yx).r;
	float body = disc * mix(1.0, smoothstep(0.12, 0.75, cloud), wisps);

	// Also fades right in front of the lens, where a puff would fill the view.
	float soft = smoothstep(0.0, soft_m, height) * smoothstep(0.4, 2.2, -VERTEX.z);

	ALBEDO = tint * COLOR.rgb;
	ROUGHNESS = 1.0;
	ALPHA = body * density * COLOR.a * soft;
}
