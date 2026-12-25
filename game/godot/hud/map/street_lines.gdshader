shader_type canvas_item;
// The streets of both maps. Each piece is a rounded stroke whose width is worked
// out here, on screen: it follows the zoom, never gets thinner than what a
// screen can hold still, and nothing is rebuilt. The mesh is in world metres and
// comes from street_lines.gd.
uniform vec2 middle = vec2(0.0);
uniform vec2 center = vec2(0.0);
uniform float yaw = 0.0;
// Pixels per metre, and per frame pixel.
uniform float scale = 1.0;
uniform float ui = 1.0;
// Frame pixels: the least a main and a side line measure, and what goes round.
uniform float main_least = 3.0;
uniform float side_least = 1.4;
uniform float border = 0.0;
// Plain triangles instead of lines.
uniform bool flat_ground = false;
uniform vec4 main_color : source_color = vec4(1.0);
uniform vec4 side_color : source_color = vec4(1.0);
// What it is seen through. 0: the whole window, 1: a circle round `box.xy`,
// 2: a leaning box.
uniform int glass = 0;
uniform float radius = 142.0;
uniform vec4 box = vec4(0.0);
uniform float slant = 0.2;

varying vec2 along;
varying vec2 place;
varying flat float reach;
varying flat float half_wide;
varying flat vec4 tone;

void vertex() {
	mat2 turn = mat2(vec2(cos(yaw), sin(yaw)), vec2(-sin(yaw), cos(yaw)));
	vec2 at = center + turn * (VERTEX - middle) * scale;
	tone = main_color;
	along = vec2(0.0);
	reach = 0.0;
	half_wide = 1e4;
	if (!flat_ground) {
		bool is_main = COLOR.r > 0.75;
		float wide = COLOR.a * 51.0 * scale;
		float least = (is_main ? main_least : side_least) * ui;
		// Grows out of the least width without a corner.
		half_wide = 0.5 * sqrt(wide * wide + least * least) + border * ui;
		tone = is_main ? main_color : side_color;
		reach = length(UV) * scale;
		vec2 way = turn * normalize(UV);
		bool at_end = COLOR.b > 0.5;
		float out_by = half_wide + 2.0;
		along = vec2(at_end ? reach + out_by : -out_by, COLOR.g > 0.5 ? out_by : -out_by);
		at += way * (at_end ? out_by : -out_by) + vec2(-way.y, way.x) * along.y;
	}
	place = at;
	VERTEX = at;
}

void fragment() {
	float away = length(vec2(along.x - clamp(along.x, 0.0, reach), along.y));
	// What a pixel measures here: the small map is drawn bigger than it shows.
	float pixel = max(length(dFdx(place)), 0.001);
	float ink = clamp((half_wide - away) / pixel + 0.5, 0.0, 1.0);
	if (glass == 1) {
		ink *= clamp((radius - length(place - box.xy)) / pixel, 0.0, 1.0);
	} else if (glass == 2) {
		vec2 p = place - box.xy;
		p.x += p.y * slant;
		vec2 edge = min(p, box.zw - p);
		ink *= clamp(min(edge.x, edge.y) / pixel, 0.0, 1.0);
	}
	COLOR = vec4(tone.rgb, tone.a * ink);
}
