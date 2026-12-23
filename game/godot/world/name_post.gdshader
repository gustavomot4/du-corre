// The post at a corner with the names of its two streets, one blue plate over
// the other. The lower one turns to lie along its own street: how much is in the
// high bits of the labels (dc_world::NamePlates), as the names are in the low
// ones. UV is 1 to 2 over a plate and 0 on the rest; the names are drawn once by
// street_names.gd.
shader_type spatial;

#include "res://world/street_glow.gdshaderinc"
#include "res://world/sign_labels.gdshaderinc"

uniform sampler2D names : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;
uniform float wetness = 0.0;
uniform float night = 0.0;

const vec2 CELL = vec2(256.0, 96.0);
const int COLUMNS = 16;
const int NAME_BITS = 11;
const int NO_NAME = 2047;
/// Below this belongs to the lower plate, m.
const float SPLIT_Y = 2.46;
const vec2 PLATE_M = vec2(1.2, 0.45);
const vec3 BLUE = vec3(0.006, 0.048, 0.242);
const vec3 WHITE = vec3(0.85, 0.85, 0.80);
const vec3 STEEL = vec3(0.21, 0.235, 0.255);

varying flat int name;
varying vec3 at;
varying vec3 out_dir;

void vertex() {
	ivec2 labels = labels_of(INSTANCE_CUSTOM);
	bool low = VERTEX.y < SPLIT_Y;
	name = (low ? labels.y : labels.x) & NO_NAME;
	if (low) {
		int turn = (labels.x >> NAME_BITS) | ((labels.y >> NAME_BITS) << (16 - NAME_BITS));
		float angle = float(turn) / 1024.0 * PI;
		float s = sin(angle);
		float c = cos(angle);
		VERTEX.xz = vec2(c * VERTEX.x + s * VERTEX.z, c * VERTEX.z - s * VERTEX.x);
		NORMAL.xz = vec2(c * NORMAL.x + s * NORMAL.z, c * NORMAL.z - s * NORMAL.x);
	}
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = MODEL_NORMAL_MATRIX * NORMAL;
}

void fragment() {
	vec2 q = UV - 1.0;
	vec2 dx = dFdx(q);
	vec2 dy = dFdy(q);
	bool plate = UV.x > 0.5;
	vec3 color = STEEL;
	if (plate) {
		// From the nearest edge, m: a white line a finger inside it.
		vec2 edge = (0.5 - abs(q - 0.5)) * PLATE_M;
		float in_m = min(edge.x, edge.y);
		float soft = max(max(length(dx * PLATE_M), length(dy * PLATE_M)), 0.0005);
		float rim = 1.0 - smoothstep(0.006, 0.006 + soft, abs(in_m - 0.018));
		float ink = 0.0;
		bool drawn = textureSize(names, 0).x >= COLUMNS * int(CELL.x);
		if (drawn && name != NO_NAME) {
			vec2 cell = vec2(float(name % COLUMNS), float(name / COLUMNS));
			ink = cell_at(names, cell, CELL, q, dx, dy).r;
		}
		color = mix(BLUE, WHITE, max(ink, rim * 0.9));
	}
	ALBEDO = color;
	METALLIC = plate ? 0.0 : 0.4;
	ROUGHNESS = mix(plate ? 0.42 : 0.55, 0.28, wetness);
	EMISSION = ALBEDO * street_glow(at, out_dir, 2.5, length(VERTEX));
	float back = max(dot(NORMAL, VIEW), 0.0);
	EMISSION += plate ? ALBEDO * night * 0.10 * back * back : vec3(0.0);
}
