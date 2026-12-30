// The trains beside the Radial Leste. train_mesh.gd has the shape and says in COLOR.r
// what each face is; doors, windows, stripes and lamps are drawn here from the place
// on the car in metres: UV is along it, from the middle, and over the rails.
//
// INSTANCE_CUSTOM: a random share, 1 when this end leads, 0.5 when it is the tail, and
// how open the doors are.
shader_type spatial;

/// 1 for the steel cars of the metro, 0 for the red ones of the train.
uniform float metro = 0.0;
uniform float night = 0.0;
uniform float wetness = 0.0;

varying vec3 at;
varying flat float part;
varying flat vec4 ride;

void vertex() {
	at = VERTEX;
	part = COLOR.r;
	ride = INSTANCE_CUSTOM;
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
	float pixel = max(length(fwidth(at)), 0.002);
	vec3 steel = vec3(0.420, 0.425, 0.430);
	vec3 red = vec3(0.480, 0.022, 0.026);
	vec3 graphite = vec3(0.060, 0.062, 0.066);
	vec3 color = graphite;
	float rough = 0.75;
	float metal = 0.0;
	vec3 lit = vec3(0.0);
	int kind = int(part * 5.0 + 0.5);
	if (kind == 0) {
		float y = at.y;
		// Four doors on each side, windows between them.
		float bay = 5.15;
		float place = at.z + bay * 2.0;
		float n = clamp(floor(place / bay), 0.0, 3.0);
		float z = place - (n + 0.5) * bay;
		if (metro > 0.5) {
			color = mix(steel, vec3(0.020, 0.060, 0.260), within(abs(y - 1.42), 0.10, pixel));
			// Ribs pressed into the steel under the windows.
			float ribs = 0.5 + 0.5 * cos(y * 90.0);
			color *= mix(1.0, 0.88 + 0.16 * ribs, step(y, 1.30) * (1.0 - smoothstep(0.01, 0.05, pixel)));
			metal = 0.65;
			rough = 0.38;
		} else {
			color = mix(red, steel * 0.42, within(y, 1.72, pixel));
			rough = 0.34;
		}
		float slide = 0.62 * ride.z;
		float door = box(vec2(z, y - 2.00), vec2(0.68, 0.97), 0.05);
		float leaf = abs(z) - slide;
		float opened = within(max(abs(z) - slide, abs(y - 2.00) - 0.95), 0.0, pixel);
		float frame = within(abs(door), 0.025, pixel);
		vec3 door_color = metro > 0.5 ? steel * 0.80 : steel * 0.55;
		float in_door = within(door, 0.0, pixel);
		color = mix(color, door_color, in_door);
		float pane = box(vec2(leaf - 0.33, y - 2.32), vec2(0.20, 0.46), 0.08);
		float window = box(vec2(abs(z) - 1.65, y - 2.35), vec2(0.62, 0.40), 0.10);
		float glass = max(within(pane, 0.0, pixel) * in_door, within(window, 0.0, pixel));
		// Black round the windows of the red ones.
		float band = within(box(vec2(abs(z) - 1.65, y - 2.35), vec2(0.70, 0.47), 0.12), 0.0, pixel);
		color = mix(color, vec3(0.018), band * 0.85);
		color = mix(color, vec3(0.012, 0.014, 0.016), glass);
		color = mix(color, vec3(0.010), max(frame, within(abs(leaf), 0.012, pixel) * in_door));
		rough = mix(rough, 0.08, glass);
		metal *= 1.0 - max(glass, band);
		// People stand and sit in there: darker below the shoulders, some gaps.
		float crowd = 0.55 + 0.45 * hash(vec2(floor(at.z / 0.42), floor(ride.x * 97.0)));
		vec3 lamp = vec3(0.92, 0.97, 1.0) * mix(crowd * 0.45, 1.0, smoothstep(2.25, 2.55, y));
		lit = lamp * glass * mix(0.10, 0.85, night);
		color = mix(color, vec3(0.05), opened);
		lit = mix(lit, lamp * mix(0.35, 1.0, night), opened);
	} else if (kind == 1) {
		color = metro > 0.5 ? vec3(0.250, 0.252, 0.255) : vec3(0.155, 0.150, 0.148);
		color *= 0.85 + 0.15 * step(0.06, fract(at.z * 0.5));
		rough = 0.7;
	} else if (kind == 3) {
		color = metro > 0.5 ? vec3(0.560, 0.565, 0.560) : red;
		rough = 0.3;
		float x = abs(at.x);
		// The windscreen, black from the lamps to the roof.
		float ahead = step(NORMAL.y * 0.0 + x, 1.17);
		float screen = within(box(vec2(x, at.y - 2.52), vec2(1.10, 0.86), 0.22), 0.0, pixel) * ahead;
		color = mix(color, vec3(0.010, 0.011, 0.013), screen);
		rough = mix(rough, 0.06, screen);
		float low = within(box(vec2(x, at.y - 1.30), vec2(1.06, 0.22), 0.08), 0.0, pixel) * ahead;
		color = mix(color, vec3(0.030), low);
		color = mix(color, graphite, within(at.y, 0.96, pixel));
		if (metro > 0.5) {
			color = mix(color, vec3(0.020, 0.060, 0.260), within(abs(at.y - 1.60), 0.05, pixel));
		}
		float lamps = within(length(vec2(x - 0.82, at.y - 1.30)), 0.10, pixel) * ahead;
		vec3 beam = ride.y > 0.75 ? vec3(1.0, 0.95, 0.85) * 7.0 : (ride.y > 0.25 ? vec3(1.0, 0.03, 0.02) * 2.4 : vec3(0.0));
		color = mix(color, vec3(0.5), lamps);
		lit = beam * lamps * mix(0.45, 1.0, night);
		// Where it goes, in amber over the glass.
		float sign_box = within(box(vec2(x, at.y - 3.18), vec2(0.42, 0.09), 0.02), 0.0, pixel) * ahead;
		float dots = step(0.42, hash(floor(vec2(at.x, at.y) / 0.045) + ride.x * 9.0));
		lit += vec3(1.0, 0.55, 0.08) * sign_box * dots * 1.1 * step(0.75, ride.y);
	} else if (kind == 4) {
		color = vec3(0.030);
	} else {
		color = vec3(0.052, 0.047, 0.042) * (0.7 + 0.5 * hash(floor(at.zy * 3.0)));
		rough = 0.92;
	}
	// Brown dust of the brakes near the rails.
	float dust = (1.0 - smoothstep(0.7, 1.7, at.y)) * 0.45;
	color = mix(color, vec3(0.110, 0.082, 0.060), dust * (1.0 - metal * 0.4));
	ALBEDO = color;
	METALLIC = metal;
	ROUGHNESS = clamp(rough + 0.1 * dust - 0.15 * wetness, 0.05, 1.0);
	EMISSION = lit;
}
