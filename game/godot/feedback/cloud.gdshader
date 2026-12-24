// One puff of smoke, spray or dust with a volume: the ray of each pixel crosses a
// ball of noise, and the light that reaches the inside depends on how much smoke is
// in its way. puff.gdshader is the flat version, for weaker graphics cards; both take
// the same parameters.
shader_type spatial;
render_mode depth_draw_never, cull_disabled, shadows_disabled, specular_disabled, world_vertex_coords;

uniform sampler3D volume_map : repeat_enable, filter_linear;
uniform vec3 tint : source_color = vec3(0.8, 0.81, 0.83);
uniform float density : hint_range(0.0, 1.0) = 0.5;
uniform float wisps : hint_range(0.0, 1.0) = 0.6;
// What stands behind the smoke. puff.gdshader does without it, because the copy
// comes out striped with MSAA; the levels that use this one have none.
uniform sampler2D behind : hint_depth_texture, repeat_disable, filter_nearest;
// How far from a wall or from the road it starts to thin out, m.
uniform float soft_m = 0.5;
// Stops along each ray.
uniform int stops = 6;

// Smoke in a ball of radius 1 with density 1 lets this little through.
const float THICKNESS = 3.4;
// Smoke shades itself more than it hides what is behind it.
const float SHADE = 1.9;

varying flat vec3 seed;
varying flat vec3 middle;
varying flat float radius;
varying flat float age;
varying vec3 spot;
// How much light comes in along x, y and z and from the other side of each.
varying vec3 open_to;
varying vec3 open_from;

void vertex() {
	radius = 0.5 * length(MODEL_MATRIX[0].xyz);
	middle = MODEL_MATRIX[3].xyz;
	vec3 to_eye = normalize(CAMERA_POSITION_WORLD - middle);
	vec3 side = normalize(cross(INV_VIEW_MATRIX[1].xyz, to_eye));
	vec3 above = cross(to_eye, side);
	// On the near side of the ball, or the road would cut it in a straight line.
	spot = middle + (to_eye + side * (UV.x * 2.0 - 1.0) + above * (1.0 - UV.y * 2.0)) * radius;
	VERTEX = spot;
	NORMAL = to_eye;
	age = INSTANCE_CUSTOM.y;
	seed = fract(vec3(float(INSTANCE_ID)) * vec3(0.6180, 0.3819, 0.7548)) + INSTANCE_CUSTOM.x * 0.08;
}

float smoke_at(vec3 p) {
	// It curls while it spreads, and the lumps grow into threads.
	float turn = age * 1.6 + p.y * 0.7;
	vec3 q = vec3(p.x * cos(turn) - p.z * sin(turn), p.y - age * 0.5, p.x * sin(turn) + p.z * cos(turn));
	float lumps = texture(volume_map, q * 0.21 + seed).r;
	float threads = texture(volume_map, q * 0.62 - seed.zxy + lumps * 0.12).r;
	float edge = 1.0 - dot(p, p);
	float noise = (lumps - 0.5) * 1.9 + (threads - 0.5) * 1.1;
	return smoothstep(0.08, 0.75, edge + noise * mix(0.5, 1.15, wisps) - 0.22 - 0.25 * age);
}

float past(vec3 p, vec3 way) {
	float met = smoke_at(p + way * 0.28) * 0.42 + smoke_at(p + way * 0.66) * 0.4;
	return exp(-met * THICKNESS * SHADE * density);
}

void fragment() {
	vec3 ray = normalize(spot - CAMERA_POSITION_WORLD);
	vec3 from = (spot - middle) / radius;
	vec3 nearest = from - ray * dot(from, ray);
	float half_way = sqrt(max(1.0 - dot(nearest, nearest), 0.0));
	if (half_way < 0.02) {
		discard;
	}
	vec4 wall = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, textureLod(behind, SCREEN_UV, 0.0).x, 1.0);
	float eye = dot(CAMERA_POSITION_WORLD - middle, ray) / radius;
	float end = eye + -wall.z / wall.w / max(dot(ray, -INV_VIEW_MATRIX[2].xyz), 0.1) / radius;
	float start = max(-half_way, eye);
	float stride = (min(half_way, end) - start) / float(stops);
	if (stride <= 0.0) {
		discard;
	}
	float jitter = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))));
	float through = 1.0;
	float weight = 0.0;
	vec3 mean = vec3(0.0);
	for (int i = 0; i < stops; i++) {
		float along = start + stride * (float(i) + jitter);
		vec3 p = nearest + ray * along;
		float met = smoke_at(p) * smoothstep(0.0, soft_m, (end - along) * radius);
		float held = 1.0 - exp(-met * stride * THICKNESS * density * COLOR.a);
		mean += p * through * held;
		weight += through * held;
		through *= 1.0 - held;
	}
	float body = 1.0 - through;
	if (body < 0.004) {
		discard;
	}
	mean /= max(weight, 0.001);
	open_to = vec3(past(mean, vec3(1.0, 0.0, 0.0)), past(mean, vec3(0.0, 1.0, 0.0)), past(mean, vec3(0.0, 0.0, 1.0)));
	open_from = vec3(past(mean, vec3(-1.0, 0.0, 0.0)), past(mean, vec3(0.0, -1.0, 0.0)), past(mean, vec3(0.0, 0.0, -1.0)));
	ALBEDO = tint * COLOR.rgb;
	ROUGHNESS = 1.0;
	// The sky comes from above, and the road gives some back.
	AO = mix(0.35, 1.0, open_to.y);
	NORMAL = normalize((VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz);
	// Also fades right in front of the lens, where a puff would fill the view.
	ALPHA = body * smoothstep(0.4, 2.2, -VERTEX.z);
}

void light() {
	vec3 way = (INV_VIEW_MATRIX * vec4(LIGHT, 0.0)).xyz;
	float open = dot(way * way, mix(open_from, open_to, step(0.0, way)));
	// Smoke sends light mostly onwards: it glows when the lamp is behind it.
	float onwards = max(dot(LIGHT, -VIEW), 0.0);
	float glow = 0.44 + 0.8 * pow(onwards, 5.0);
	DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * open * glow / PI;
}
