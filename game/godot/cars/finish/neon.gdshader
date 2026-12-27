shader_type spatial;
// The fog adds its own colour to every pixel of a quad that only adds light, also where
// the light is zero: without `fog_disabled` the quad shows as a pale rectangle.
render_mode unshaded, blend_add, depth_draw_never, shadows_disabled, fog_disabled;

// The light of the tubes under the car, laid on the road over the contact shadow.
// 1 around the car, 2 the same but breathing, 3 at the wheels.
uniform int style;
uniform vec4 color : source_color;
uniform float power;

// As in contact.gdshader. The tubes go a little further out than the shadow.
uniform vec2 tyres = vec2(.732, 1.245);
uniform vec2 body = vec2(.49, 1.43);
uniform float middle = -.095;

// SIZE in neon.gd.
const vec2 SIZE = vec2(4.4, 7.5);
// How far from the car the light ends, m. On the longest car the quad goes on a little
// further, so the light dies in a round shape and never at a straight edge.
const float REACH = 1.6;
// How much nearer to the eye it counts as, m: a road that is not flat would cut the
// glow in a straight line. Little by the tyres, so it does not climb on them.
const float NEARER = .04;
const float NEARER_AT_BORDER = .45;

float speckle(vec2 cell) {
	vec3 seed = fract(cell.xyx * vec3(.1031, .1030, .0973));
	seed += dot(seed, seed.yzx + 33.33);
	return fract((seed.x + seed.y) * seed.z);
}

void vertex() {
	vec3 eye_to = (MODELVIEW_MATRIX * vec4(VERTEX, 1.)).xyz;
	vec2 out_of_car = abs(UV - .5) * SIZE - vec2(.8, 1.7);
	float away = clamp(max(out_of_car.x, out_of_car.y), 0., 1.);
	float nearer = mix(NEARER, NEARER_AT_BORDER, away);
	vec4 moved = PROJECTION_MATRIX * vec4(eye_to * (1. - min(nearer / length(eye_to), .5)), 1.);
	POSITION = PROJECTION_MATRIX * vec4(eye_to, 1.);
	// Only the depth: the drawing stays where it is.
	POSITION.z = moved.z / moved.w * POSITION.w;
}

void fragment() {
	vec2 p = (UV - .5) * SIZE;
	vec2 corner = abs(p) - tyres;
	// The rounded rectangle the tubes make, and how far this is from it.
	vec2 q = abs(p - vec2(0., middle + .045)) - body - vec2(.01, .07);
	float outside = length(max(q, 0.));
	float glow;
	if (style == 3) {
		glow = 1.15 * exp(-3.1 * length(corner * vec2(.85, 1.)));
	} else {
		float away = outside + min(max(q.x, q.y), 0.) - .2;
		glow = away > 0. ? exp(-2.5 * away) : mix(.4, 1., exp(5. * away));
	}
	// The tyres stand in the way.
	glow *= .25 + .75 * smoothstep(.06, .24, length(max(abs(corner) - vec2(.05, .02), 0.)));
	glow *= smoothstep(REACH, REACH * .25, outside);
	float pixel = length(fwidth(p));
	glow *= mix(1., .72 + .56 * speckle(floor(p * 160.)), smoothstep(.02, .004, pixel));
	if (style == 2) {
		glow *= .22 + .95 * pow(.5 + .5 * sin(TIME * 2.6 + p.y * 1.3), 1.6);
	}
	ALBEDO = color.rgb * glow * power;
}
