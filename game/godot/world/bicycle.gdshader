// The bicycle under each rider of people.gdshader. COLOR.a says what turns: 0
// nothing, 1/3 the front wheel, 2/3 the rear one, 1 the crank; COLOR.r > 0.99
// with no green takes the paint of the frame. INSTANCE_CUSTOM: metres done,
// speed, nothing and a random share. Sizes follow bicycle_mesh.gd.
shader_type spatial;

uniform float night = 1.0;

varying flat vec3 frame;
varying flat vec3 paint;
varying flat float lamp;

const vec3 PAINTS[7] = {
	vec3(0.030, 0.030, 0.034), vec3(0.42, 0.055, 0.035), vec3(0.035, 0.11, 0.30), vec3(0.62, 0.21, 0.02),
	vec3(0.40, 0.41, 0.42), vec3(0.03, 0.17, 0.12), vec3(0.50, 0.43, 0.06)
};
const vec2 HUBS[2] = {vec2(0.335, -0.55), vec2(0.335, 0.48)};
const vec2 CRANK = vec2(0.29, 0.03);

void vertex() {
	int part = int(COLOR.a * 3.0 + 0.5);
	paint = COLOR.rgb;
	lamp = COLOR.b > 0.99 ? 1.0 : 0.0;
	frame = PAINTS[int(fract(INSTANCE_CUSTOM.w * 37.0) * 6.99)];
	if (part > 0) {
		vec2 hub = part == 3 ? CRANK : HUBS[part - 1];
		float turn = INSTANCE_CUSTOM.x * (part == 3 ? TAU / 5.2 : 1.0 / 0.335);
		mat2 spin = mat2(vec2(cos(turn), -sin(turn)), vec2(sin(turn), cos(turn)));
		VERTEX.yz = hub + spin * (VERTEX.yz - hub);
		NORMAL.yz = spin * NORMAL.yz;
	}
}

void fragment() {
	bool painted = paint.r > 0.99 && paint.g < 0.01 && lamp < 0.5;
	ALBEDO = painted ? frame : (lamp > 0.5 ? vec3(0.5) : paint);
	ROUGHNESS = painted ? 0.3 : 0.55;
	METALLIC = painted ? 0.1 : 0.0;
	// White ahead, red behind.
	EMISSION = lamp * (paint.g > 0.5 ? vec3(1.0, 0.95, 0.85) * 5.0 : vec3(1.0, 0.03, 0.02) * 3.0) * night;
}
