// The planes of the airport, all of them invented airlines. plane_mesh.gd has the
// shapes and says in COLOR.r what each face is; the livery, windows, doors and the name
// are drawn here from the place on the plane, in metres: y over the ground, z from the
// wheels to the back.
//
// INSTANCE_CUSTOM: which livery, in sixteenths; how many lamps are on (0 none, 0.5 those
// of the ground, 1 those for landing); how much of the wheels is out; a random share.
shader_type spatial;

/// 0 the plane of the airlines, 1 the turboprop, 2 the small jet.
uniform int kind = 0;
uniform float night = 0.0;
uniform float wetness = 0.0;
/// Six names, one under the other.
uniform sampler2D names : filter_linear_mipmap, repeat_disable, hint_default_black;

const int NAMES = 6;
/// Radius and middle of the fuselage, nose and tail, as in plane_mesh.gd.
vec2 plane_tube(int i) {
	vec2 found = vec2(1.98, 3.72);
	found = i == 1 ? vec2(1.43, 2.15) : found;
	found = i == 2 ? vec2(0.92, 1.75) : found;
	return found;
}
vec2 plane_ends(int i) {
	vec2 found = vec2(-17.7, 19.9);
	found = i == 1 ? vec2(-11.0, 14.6) : found;
	found = i == 2 ? vec2(-8.2, 7.4) : found;
	return found;
}
vec3 plane_main(int i) {
	vec3 found = vec3(0.030, 0.090, 0.300);
	found = i == 1 ? vec3(0.520, 0.060, 0.020) : found;
	found = i == 2 ? vec3(0.010, 0.230, 0.150) : found;
	found = i == 3 ? vec3(0.600, 0.260, 0.010) : found;
	found = i == 4 ? vec3(0.230, 0.020, 0.230) : found;
	found = i == 5 ? vec3(0.030, 0.260, 0.420) : found;
	found = i == 6 ? vec3(0.060, 0.065, 0.075) : found;
	found = i == 7 ? vec3(0.300, 0.020, 0.040) : found;
	return found;
}
vec3 plane_second(int i) {
	vec3 found = vec3(0.050, 0.420, 0.620);
	found = i == 1 ? vec3(0.640, 0.380, 0.020) : found;
	found = i == 2 ? vec3(0.520, 0.560, 0.060) : found;
	found = i == 3 ? vec3(0.120, 0.050, 0.020) : found;
	found = i == 4 ? vec3(0.620, 0.160, 0.240) : found;
	found = i == 5 ? vec3(0.650, 0.560, 0.080) : found;
	found = i == 6 ? vec3(0.420, 0.300, 0.080) : found;
	found = i == 7 ? vec3(0.500, 0.480, 0.440) : found;
	return found;
}

varying vec3 at;
varying vec2 lens;
varying flat vec2 part;
varying flat vec4 ride;
/// How much a plane looks at the camera.
varying flat float ahead;

void vertex() {
	at = VERTEX;
	part = COLOR.rg;
	ride = INSTANCE_CUSTOM;
	lens = UV2;
	ahead = 0.0;
	int what = int(part.x * 10.0 + 0.5);
	if (what == 4) {
		// The wheels fold into the belly.
		VERTEX = mix(vec3(VERTEX.x * 0.5, plane_tube(kind).y, VERTEX.z), VERTEX, smoothstep(0.0, 1.0, ride.z));
	} else if (what == 5) {
		// A lamp looks at whoever sees it, and never gets smaller than a point.
		vec4 seen = MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
		int which = int(part.y * 10.0 + 0.5);
		ahead = dot(normalize((MODELVIEW_MATRIX * vec4(0.0, 0.0, -1.0, 0.0)).xyz), normalize(-seen.xyz));
		// Those for landing and those that flash are the first one sees of a plane by night.
		float wide = which == 5 ? 0.55 : (which == 4 ? 0.35 : 0.16);
		float size = max(wide, -seen.z * (which == 5 ? 0.0105 : (which == 4 ? 0.0065 : 0.0036)));
		VERTEX = (inverse(MODELVIEW_MATRIX) * vec4(seen.xyz + vec3(UV2 * size, 0.0) + vec3(0.0, 0.0, 0.25), 1.0)).xyz;
	}
}

float within(float d, float edge, float pixel) {
	return 1.0 - smoothstep(edge - pixel, edge + pixel, d);
}

float box(vec2 q, vec2 half_m, float r) {
	vec2 d = abs(q) - half_m + r;
	return length(max(d, vec2(0.0))) + min(max(d.x, d.y), 0.0) - r;
}

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

void fragment() {
	int what = int(part.x * 10.0 + 0.5);
	int livery = int(ride.x * 16.0 + 0.5) % 8;
	vec3 main = plane_main(livery);
	vec3 second = plane_second(livery);
	float pixel = max(length(fwidth(at)), 0.002);
	vec3 white = vec3(0.62, 0.625, 0.62);
	vec3 color = white;
	float rough = 0.28;
	float metal = 0.0;
	vec3 lit = vec3(0.0);
	float y = at.y;
	float z = at.z;
	vec2 tube = plane_tube(kind);
	vec2 ends = plane_ends(kind);
	float side = sign(at.x);
	if (what == 0) {
		float r = tube.x;
		float over = (y - tube.y) / r;
		// The belly is grey; the colour rises from it towards the tail, in one of three ways.
		color = mix(white, vec3(0.30, 0.31, 0.32), within(over, -0.55, pixel));
		float back = (z - ends.x) / (ends.y - ends.x);
		int way = livery % 3;
		float line = way == 0 ? back - 0.74 + over * 0.05 : (way == 1 ? over + 1.5 - pow(max(back, 0.0), 3.0) * 3.4 : back - 0.66 - over * 0.10);
		float soft = pixel * (way == 1 ? 1.0 / r : 1.0 / (ends.y - ends.x)) + 0.0004;
		float on = way == 1 ? within(over + 1.45 - pow(max(back, 0.0), 2.6) * 3.2, 0.0, soft) : smoothstep(-soft, soft, line);
		float edge = way == 1 ? within(over + 1.33 - pow(max(back, 0.0), 2.6) * 3.2, 0.0, soft) : smoothstep(-soft, soft, line + 0.022);
		color = mix(color, second, edge);
		color = mix(color, main, on);
		if (kind != 2) {
			// The row of windows, one per half metre, and the doors.
			float first = ends.x + (kind == 0 ? 6.2 : 4.2);
			float last = ends.y - (kind == 0 ? 8.6 : 7.4);
			float each = kind == 0 ? 0.533 : 0.78;
			float n = floor((z - first) / each);
			vec2 q = vec2(fract((z - first) / each) * each - each * 0.5, y - tube.y - 0.42);
			float glass = within(box(q, vec2(0.115, 0.165), 0.10), 0.0, pixel) * step(first, z) * step(z, last);
			glass = mix(glass, 0.16 * step(first, z) * step(z, last) * step(abs(q.y), 0.17), smoothstep(0.05, 0.25, pixel));
			color = mix(color, vec3(0.018, 0.020, 0.024), glass);
			rough = mix(rough, 0.08, glass);
			float shade = step(0.72, hash(vec2(n, floor(ride.w * 91.0) + side)));
			lit += vec3(1.0, 0.86, 0.66) * glass * (1.0 - shade) * night * 0.9;
			for (int i = 0; i < 4; i++) {
				float place = i == 0 ? ends.x + 5.0 : (i == 1 ? ends.y - 7.3 : (i == 2 ? -3.4 : -1.6));
				bool big = i < 2;
				if (kind == 1 && i > 1) {
					continue;
				}
				float door = box(vec2(z - place, y - tube.y - (big ? 0.15 : 0.35)), big ? vec2(0.42, 0.95) : vec2(0.26, 0.52), 0.12);
				color = mix(color, color * 0.45, within(abs(door), 0.018, pixel) * clamp(0.03 / pixel, 0.0, 1.0));
			}
			// The name, over the windows of the front half.
			vec2 box_m = kind == 0 ? vec2(9.6, 1.2) : vec2(6.4, 0.8);
			float from = first + 0.6;
			float u = (z - from) / box_m.x;
			u = side > 0.0 ? 1.0 - u : u;
			float v = (tube.y + (kind == 0 ? 1.95 : 1.42) - y) / box_m.y;
			if (u > 0.0 && u < 1.0 && v > 0.0 && v < 1.0 && way != 1) {
				float ink = texture(names, vec2(u, (float(livery % NAMES) + v) / float(NAMES))).r;
				color = mix(color, main, ink);
			}
		} else {
			// Six round windows on each side.
			float n = (z + 4.6) / 0.95;
			vec2 q = vec2((fract(n) - 0.5) * 0.95, y - tube.y - 0.22);
			float glass = within(length(q / vec2(1.25, 1.0)), 0.17, pixel) * step(0.0, n) * step(n, 6.0);
			color = mix(color, vec3(0.018), glass);
			rough = mix(rough, 0.06, glass);
			lit += vec3(1.0, 0.86, 0.66) * glass * night * 0.5;
			color = mix(color, main, within(abs(over + 0.12 + 0.012 * z), 0.05, pixel / r));
		}
		// The glass of the cockpit: a band around the nose with posts between the panes.
		float nose = z - ends.x;
		float deep = kind == 0 ? 2.75 : (kind == 1 ? 2.3 : 1.9);
		float rise = tube.y + r * (kind == 0 ? 0.36 : 0.42);
		float slope = rise + (nose - deep) * 0.34;
		float tall = r * 0.17;
		float band = within(abs(y - slope), tall, pixel) * step(deep * 0.42, nose) * step(nose, deep * 1.02);
		float turn = atan(abs(at.x), 0.35 + nose * 0.35);
		float post = within(abs(fract(turn * 2.4) - 0.5) - 0.44, 0.0, 0.03);
		band *= mix(1.0, post, 0.9);
		color = mix(color, vec3(0.012, 0.014, 0.018), band);
		rough = mix(rough, 0.05, band);
		color *= 1.0 - 0.10 * smoothstep(0.55, 1.0, hash(floor(vec2(z * 0.7, y * 1.2)))) * step(pixel, 0.05);
	} else if (what == 1) {
		color = vec3(0.36, 0.37, 0.38);
		// The slats in front are bare metal.
		rough = 0.36;
		metal = 0.25;
	} else if (what == 2) {
		color = livery % 2 == 0 ? main : white;
		rough = 0.25;
	} else if (what == 3) {
		color = main;
		float up = (y - tube.y - tube.x * 0.8) * 0.4 + z * 0.16;
		color = mix(color, second, within(abs(fract(up * 0.9) - 0.5), 0.10 + 0.04 * float(livery % 3), pixel));
		rough = 0.25;
	} else if (what == 4) {
		color = vec3(0.025);
		rough = 0.8;
	} else if (what == 5) {
		int which = int(part.y * 10.0 + 0.5);
		float d = length(lens);
		float beat = fract(TIME * 0.92 + ride.w);
		float shines = ride.y > 0.2 ? 1.0 : 0.0;
		vec3 tone = vec3(1.0);
		if (which == 1) {
			tone = vec3(1.0, 0.05, 0.03);
		} else if (which == 2) {
			tone = vec3(0.05, 1.0, 0.25);
		} else if (which == 3) {
			tone = vec3(1.0, 0.04, 0.02) * 2.2;
			shines *= step(beat, 0.10);
		} else if (which == 4) {
			tone = vec3(1.0, 0.98, 0.95) * 3.2;
			shines *= ride.y > 0.75 ? max(step(beat, 0.035), step(abs(beat - 0.10), 0.018)) : 0.0;
		} else if (which == 5) {
			tone = vec3(1.0, 0.95, 0.86) * 5.0;
			shines = smoothstep(0.75, 1.0, ride.y);
			// They shine ahead: from behind nobody sees them.
			shines *= smoothstep(-0.05, 0.35, ahead);
		}
		// A hard middle, and a halo of dots that thins out.
		float glow = shines * exp(-d * d * 6.0);
		float dots = fract(52.9829189 * fract(dot(floor(FRAGCOORD.xy), vec2(0.06711056, 0.00583715))));
		if (glow < 0.02 || d > 1.0 || (d > 0.36 && glow * 0.9 < dots)) {
			discard;
		}
		color = vec3(0.0);
		rough = 1.0;
		lit = tone * glow * mix(2.2, 5.0, night);
	} else if (what == 6) {
		color = vec3(0.045, 0.047, 0.052);
		rough = 0.45;
		metal = 0.5;
	} else {
		// Six blades: still on the ground, a grey shade in the air.
		float d = length(UV);
		float fast = smoothstep(0.1, 0.3, ride.y);
		float turn = atan(UV.y, UV.x) + ride.w * 6.0;
		float blade = within(abs(fract(turn / 1.0472) - 0.5) * 1.0472 * d, 0.055, pixel * 0.5);
		float cover = mix(blade, 0.22, fast) * step(d, 1.0) * step(0.06, d);
		float dots = fract(52.9829189 * fract(dot(floor(FRAGCOORD.xy), vec2(0.06711056, 0.00583715))));
		if (cover < max(dots, 0.03)) {
			discard;
		}
		color = d > 0.92 ? vec3(0.45, 0.32, 0.02) : vec3(0.03);
		rough = 0.5;
	}
	ALBEDO = color;
	METALLIC = metal;
	ROUGHNESS = clamp(rough - 0.10 * wetness, 0.05, 1.0);
	EMISSION = lit;
}
