shader_type canvas_item;
// Streets are one static mesh in world metres. The car's pose turns it into a
// car-up map here, so nothing is rebuilt while driving.
uniform vec2 car = vec2(0.0);
uniform float yaw = 0.0;
// A mark drawn round its own origin: where it is, and which way it faces.
uniform vec2 mark_at = vec2(0.0);
uniform float mark_turn = 0.0;
uniform vec2 center = vec2(0.0);
// Frame pixels per metre in the flat looks.
uniform float scale = 1.4;
// 0: circle, 1: slanted box, 2: laid on the ground, fading out.
uniform int style = 0;
uniform float radius = 142.0;
uniform vec4 box = vec4(0.0);
uniform float slant = 0.2;
uniform vec4 main_color : source_color = vec4(0.4, 0.45, 0.53, 1.0);
uniform vec4 side_color : source_color = vec4(0.25, 0.29, 0.35, 1.0);
uniform vec4 block_color : source_color = vec4(0.13, 0.16, 0.2, 1.0);

const float DISTANCE = 130.0;
const float LENS = 250.0;
const float HORIZON = 215.0;

varying vec2 place;
varying flat vec4 tone;
// The green channel fades a corner out.
varying float shown;

void vertex() {
	float tc = cos(mark_turn);
	float ts = sin(mark_turn);
	vec2 own = vec2(VERTEX.x * tc - VERTEX.y * ts, VERTEX.x * ts + VERTEX.y * tc);
	vec2 d = own + mark_at - car;
	float c = cos(yaw);
	float s = sin(yaw);
	vec2 m = vec2(d.x * c - d.y * s, d.x * s + d.y * c);
	if (style == 2) {
		// Vertices behind the lens are far below the mask, so clamping is safe.
		float depth = max(DISTANCE - m.y, 20.0);
		place = vec2(m.x * LENS / depth, -HORIZON * (1.0 - DISTANCE / depth));
	} else {
		place = m * scale;
	}
	VERTEX = center + place;
	shown = 1.0 - COLOR.g;
	tone = COLOR.r > 0.75 ? main_color : (COLOR.r > 0.25 ? side_color : block_color);
}

void fragment() {
	float inside = 1.0;
	if (style == 0) {
		float d = length(place + center - box.xy);
		inside = 1.0 - smoothstep(radius - 1.2, radius, d);
	} else if (style == 1) {
		vec2 p = place + center - box.xy;
		p.x += p.y * slant;
		vec2 edge = min(p, box.zw - p);
		inside = smoothstep(0.0, 1.2, min(edge.x, edge.y));
	} else {
		vec2 p = place + vec2(0.0, 56.0);
		p.y /= 0.56;
		inside = 1.0 - smoothstep(0.45, 1.0, length(p) / 224.0);
	}
	// UV.x crosses the street from edge to edge.
	float across = min(UV.x, 1.0 - UV.x);
	float edge_fade = smoothstep(0.0, fwidth(UV.x) * 1.2, across);
	COLOR = vec4(tone.rgb, tone.a * inside * edge_fade * shown);
}
