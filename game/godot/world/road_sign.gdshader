// Traffic signs: one square plate on a post, cut to the outline of its face.
// The faces are dc_world::Face, drawn once by sign_faces.gd. UV is 1 to 2 over
// the plate, from the top left as seen from the front, and 0 on the post.
shader_type spatial;
render_mode cull_disabled;

#include "res://world/street_glow.gdshaderinc"
#include "res://world/sign_labels.gdshaderinc"

uniform sampler2D faces : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
uniform float wetness = 0.0;
uniform float night = 0.0;

const vec2 CELL = vec2(256.0);
const int COLUMNS = 4;
const int STOP = 0;
const int GIVE_WAY = 1;
const int PEDESTRIANS = 9;
const int SCHOOL = 10;
const vec3 STEEL = vec3(0.21, 0.235, 0.255);
const vec3 RED = vec3(0.479, 0.004, 0.004);
const vec3 WHITE = vec3(0.85, 0.85, 0.79);
const vec3 YELLOW = vec3(0.888, 0.456, 0.005);

varying flat int face;
varying vec3 at;
varying vec3 out_dir;

void vertex() {
	face = labels_of(INSTANCE_CUSTOM).x;
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = MODEL_NORMAL_MATRIX * NORMAL;
}

// How far inside the outline, in half plates; p has y up.
float inside(vec2 p) {
	vec2 a = abs(p);
	if (face == STOP) {
		return 0.97 - max(max(a.x, a.y), (a.x + a.y) * 0.7071);
	}
	if (face == GIVE_WAY) {
		return min(0.76 - p.y, dot(vec2(-0.866, 0.5), vec2(a.x, p.y + 0.92)));
	}
	if (face == PEDESTRIANS || face == SCHOOL) {
		return (0.98 - a.x - a.y) * 0.7071;
	}
	return 0.97 - length(p);
}

// Until the drawing arrives, and where there is no window to draw it in.
vec3 plain(float d) {
	if (face == STOP) {
		return d < 0.08 ? WHITE : RED;
	}
	if (face == PEDESTRIANS || face == SCHOOL) {
		return YELLOW;
	}
	return d < 0.19 ? RED : WHITE;
}

void fragment() {
	vec2 q = UV - 1.0;
	vec2 dx = dFdx(q);
	vec2 dy = dFdy(q);
	bool plate = UV.x > 0.5;
	vec2 p = vec2(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0);
	float d = inside(p);
	float soft = max(fwidth(d), 0.0001);
	vec3 color = STEEL;
	ALPHA = 1.0;
	ALPHA_SCISSOR_THRESHOLD = 0.5;
	if (plate) {
		ALPHA = clamp(d / soft + 0.5, 0.0, 1.0);
		if (FRONT_FACING) {
			bool drawn = textureSize(faces, 0).x >= COLUMNS * int(CELL.x);
			vec2 cell = vec2(float(face % COLUMNS), float(face / COLUMNS));
			color = drawn ? cell_at(faces, cell, CELL, q, dx, dy).rgb : plain(d);
		}
	}
	bool shown = plate && FRONT_FACING;
	ALBEDO = color;
	METALLIC = shown ? 0.0 : 0.4;
	ROUGHNESS = mix(shown ? 0.5 : 0.55, 0.3, wetness);
	float height = plate ? 2.4 : 1.5;
	EMISSION = ALBEDO * street_glow(at, out_dir, height, length(VERTEX));
	// The film on the plate sends light back to where it came from, and at night
	// that is always the car.
	float back = max(dot(NORMAL, VIEW), 0.0);
	EMISSION += shown ? ALBEDO * night * 0.10 * back * back : vec3(0.0);
}
