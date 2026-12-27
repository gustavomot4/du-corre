// The black column of Avenida Paulista, with the name of the next street written
// from its foot up in white. UV is 1 to 2 over the name, x along it, and 0 on the
// rest. Which name comes in the blue of the instance colour (dc-bridge, world.rs)
// or, once a car has sent it flying, in its own labels.
shader_type spatial;

#include "res://world/street_glow.gdshaderinc"
#include "res://world/sign_labels.gdshaderinc"

uniform sampler2D names : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;
uniform float wetness = 0.0;
uniform float night = 0.0;

const vec2 CELL = vec2(256.0, 96.0);
const int COLUMNS = 32;
const int NO_NAME = 4095;
/// Of the height of a cell, the band in the middle that shows.
const float BAND = 0.46;
const vec3 BLACK = vec3(0.012, 0.0125, 0.0135);
const vec3 WHITE = vec3(0.85, 0.85, 0.82);

varying flat int name;
varying vec3 at;
varying vec3 out_dir;

void vertex() {
	name = own_labels.x < 0.0 ? int(COLOR.b + 0.5) : labels_of(own_labels).x;
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = MODEL_NORMAL_MATRIX * NORMAL;
}

void fragment() {
	vec2 q = UV - 1.0;
	bool written = UV.x > 0.5;
	q.y = 0.5 + (q.y - 0.5) * BAND;
	vec2 dx = dFdx(q);
	vec2 dy = dFdy(q);
	float ink = 0.0;
	bool drawn = textureSize(names, 0).x >= COLUMNS * int(CELL.x);
	if (written && drawn && name >= 0 && name < NO_NAME) {
		vec2 cell = vec2(float(name % COLUMNS), float(name / COLUMNS));
		ink = cell_at(names, cell, CELL, q, dx, dy).r;
	}
	ALBEDO = mix(BLACK, WHITE, ink);
	ROUGHNESS = mix(0.38, 0.2, wetness);
	EMISSION = ALBEDO * street_glow(at, out_dir, 2.5, length(VERTEX));
	float back = max(dot(NORMAL, VIEW), 0.0);
	EMISSION += WHITE * ink * night * 0.14 * back * back;
}
