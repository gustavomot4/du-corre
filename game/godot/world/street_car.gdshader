// A car of the game among the traffic: the light mesh of art/cars/coachwork/street.cjs,
// drawn by instances. What each point is made of comes with the mesh, and here it gets the
// paint of the instance, its lamps, its dents and the turn of its wheels.
//
// Instance colour and INSTANCE_CUSTOM are the ones of traffic_car.gdshader. In the mesh,
// CUSTOM0 is the colour of the material under a square root, with how much sky reaches the
// point in the alpha. UV.x is the KINDS of street.cjs and UV2, on the wheels, where the
// axle is and the radius, negative on the ones that steer.
shader_type spatial;

#include "res://world/traffic_car.gdshaderinc"

// Middle of the plates, how high, front and rear, m.
uniform vec2 plates = vec2(0.42, 0.66);

varying flat int what;
// Colour, and how much sky reaches it.
varying vec4 stuff;

const int PLAIN = 0;
const int PAINT = 1;
const int GLASS = 2;
const int HEAD = 3;
const int TAIL = 4;
const int BRAKE = 5;
const int REVERSE = 6;
const int BLINKER = 7;
const int CHROME = 8;
const int ALLOY = 9;
const int TYRE = 10;
const int PLATE = 11;
const int MIRROR = 12;
const int DARK = 13;
// Put on by traffic_cars.gd: the box of a taxi and the bar of a patrol.
const int SIGN = 14;
const int BAR = 15;

mat2 turned(float a) {
	return mat2(vec2(cos(a), -sin(a)), vec2(sin(a), cos(a)));
}

void vertex() {
	what = int(UV.x + 0.5);
	stuff = vec4(CUSTOM0.rgb * CUSTOM0.rgb, CUSTOM0.a);
	paint = COLOR.rgb;
	int bits = int(INSTANCE_CUSTOM.z + 0.5);
	chance = float(bits >> 4) / 4096.0;
	int code = int(INSTANCE_CUSTOM.w + 0.5);
	corners = vec4(patch_at(code, 0), patch_at(code, 2), patch_at(code, 6), patch_at(code, 4));
	nose = patch_at(code, 1);
	hurt = 0.0;
	driven = step(0.01, INSTANCE_CUSTOM.x);
	lamps = vec4(float(bits & 1), float((bits >> 1) & 1), float((bits >> 2) & 1), float((bits >> 3) & 1));
	at = VERTEX;
	way = NORMAL;
	vec3 to_eye = normalize(CAMERA_POSITION_WORLD - (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz);
	facing = max(-dot(to_eye, normalize(MODEL_MATRIX[2].xyz)), 0.0);
	eye = (CAMERA_POSITION_WORLD - MODEL_MATRIX[3].xyz) * mat3(MODEL_MATRIX);
	float radius = abs(UV2.y);
	if (radius > 0.1) {
		mat2 roll = turned(-INSTANCE_CUSTOM.x / radius);
		VERTEX.yz = roll * (VERTEX.yz - vec2(radius, UV2.x)) + vec2(radius, UV2.x);
		NORMAL.yz = roll * NORMAL.yz;
		if (UV2.y < 0.0) {
			mat2 steer = turned(INSTANCE_CUSTOM.y);
			vec2 middle = vec2(sign(VERTEX.x) * (half_width - 0.12), UV2.x);
			VERTEX.xz = steer * (VERTEX.xz - middle) + middle;
			NORMAL.xz = steer * NORMAL.xz;
		}
	} else if (code > 0) {
		VERTEX = crush(VERTEX, code, hurt);
	}
}

void fragment() {
	vec3 n = normalize(way);
	vec3 color = stuff.rgb;
	float rough = 0.55;
	float metal = 0.0;
	float shine = 0.5;
	vec3 glow = vec3(0.0);
	float luck = fract(chance * 31.0);
	float away = distance(eye, at);
	// A lamp goes with its corner.
	bool left = at.x < 0.0;
	bool ahead = at.z < 0.0;
	float works = 1.0 - step(0.4, ahead ? (left ? corners.x : corners.y) : (left ? corners.z : corners.w));
	float broken = 0.0;
	float coat = 0.0;

	if (what == PAINT) {
		coat = 1.0;
		color = style == PATROL ? patrol_paint(at, n, stencil) : paint;
		// Metallic or plain, waxed or left out in the sun.
		float metallic = step(0.35, luck) * step(max(paint.r, max(paint.g, paint.b)), 0.5) * (style == PATROL || style == -1 ? 0.0 : 1.0);
		metal = 0.45 * metallic;
		rough = mix(0.12, 0.38, chance * chance) + 0.06 * metallic;
		shine = 0.7;
	} else if (what == GLASS) {
		color = vec3(0.008, 0.010, 0.012);
		rough = 0.035;
		shine = 0.8;
		// By day one sees through; dark film is the fashion.
		float clear = smoothstep(30.0, 20.0, away);
		if (clear > 0.0) {
			float film = n.z < -0.4 ? 0.8 : (luck < 0.4 ? 0.7 : (luck < 0.75 ? 0.4 : 0.14));
			vec3 inside = cabin_view(at, normalize(at - eye));
			glow = inside * film * clear * mix(0.62, 0.02, night);
		}
		float hit = max(hurt, n.z < -0.4 ? nose * 0.9 : 0.0);
		if (hit > 0.35) {
			vec2 crazed = craze(abs(n.x) > 0.6 ? at.zy : at.xy, hit);
			color = mix(color, vec3(0.34, 0.37, 0.39), crazed.x * 0.5 + 0.06 * crazed.y);
			rough = mix(rough, 0.5, crazed.x);
		}
	} else if (what == HEAD) {
		metal = 0.7;
		rough = 0.09;
		// Bright from ahead, dim from beside: the beam points forward.
		glow = vec3(1.0, 0.86, 0.66) * lamps.x * (0.3 + 3.2 * facing * facing * facing) * (0.35 + 0.9 * pow(max(-n.z, 0.0), 3.0)) * mix(0.5, 1.0, night) * works * (ahead ? 1.0 : 0.0);
		broken = 1.0 - works;
	} else if (what == TAIL || what == BRAKE) {
		rough = 0.12;
		color *= 0.8;
		float stops = what == BRAKE ? 1.2 : 0.6;
		glow = vec3(1.0, 0.014, 0.008) * (0.35 * lamps.x * night + stops * lamps.y) * works * step(0.0, at.z);
		broken = 1.0 - works;
	} else if (what == REVERSE) {
		color *= 0.6;
		rough = 0.12;
		broken = 1.0 - works;
	} else if (what == BLINKER) {
		color *= 0.7;
		rough = 0.14;
		glow = vec3(1.0, 0.32, 0.02) * 4.0 * (left ? lamps.w : lamps.z) * works;
		broken = 1.0 - works;
	} else if (what == CHROME || what == MIRROR) {
		metal = 0.95;
		rough = what == MIRROR ? 0.05 : 0.2;
	} else if (what == ALLOY) {
		metal = 0.7;
		rough = 0.34;
		// Brake dust and the street.
		color = mix(color, vec3(0.05, 0.045, 0.04), 0.35 * chance + 0.1);
	} else if (what == TYRE) {
		color = vec3(0.020);
		rough = 0.86;
	} else if (what == PLATE) {
		color = plate_color(vec2(ahead ? -at.x : at.x, at.y - (ahead ? plates.x : plates.y)));
		glow = vec3(1.0, 0.9, 0.75) * 0.02 * lamps.x * night * (ahead ? 0.0 : 1.0);
	} else if (what == SIGN) {
		// The box on the roof of a taxi, with its place on the face in `stuff`.
		float letters = 0.0;
		if (abs(n.z) > 0.5) {
			vec2 place = vec2(stuff.x, stuff.y);
			letters = texture(signs, vec2(place.x, (7.0 + 1.0 - place.y) / 8.0)).r;
		}
		color = mix(vec3(0.75, 0.74, 0.68), vec3(0.03), letters);
		glow = color * vec3(1.0, 0.9, 0.68) * 1.5 * night * lamps.x;
	} else if (what == BAR) {
		// On its rounds one side and then the other lights up slowly. In a hurry it is
		// another car (police/).
		float side = abs(at.x);
		float turn = sin(TIME * 3.4 + chance * 6.2832);
		float level = smoothstep(-0.2, 0.8, left ? turn : -turn);
		vec3 lens = left ? vec3(1.0, 0.006, 0.03) : vec3(0.008, 0.14, 1.0);
		float rib = min(cover(min(abs(side - 0.11), abs(side - 0.40)) - 0.008) + cover(side - 0.10), 1.0);
		color = mix(lens * 0.35, vec3(0.02), rib);
		glow = lens * (1.0 - rib) * (0.15 + 3.4 * level) * mix(0.6, 1.0, night);
		rough = 0.18;
	} else if (what == DARK) {
		rough = 0.9;
	}

	color = mix(color, vec3(0.02), broken * 0.85);
	rough = mix(rough, 0.7, broken);
	// Road dirt climbs up the sides.
	float dirt = (1.0 - smoothstep(0.2, 0.75, at.y)) * (0.25 + 0.45 * chance) * (what == GLASS ? 0.0 : 1.0);
	color = mix(color, vec3(0.045, 0.04, 0.034), dirt * 0.6);
	rough = mix(rough, 0.75, dirt * (1.0 - 0.6 * wet));
	if (hurt > 0.02 && what != GLASS) {
		float gone = scraped((abs(n.x) > 0.6 ? at.zy : at.xy) + chance * 9.0) * coat;
		color = mix(color, vec3(0.2, 0.195, 0.19), gone * 0.65);
		rough = mix(rough, 0.45, gone);
		metal = mix(metal, 0.5, gone);
		color *= 1.0 - 0.35 * hurt;
		// Folded sheet has flat faces.
		vec3 facet = normalize(cross(dFdx(VERTEX), dFdy(VERTEX)));
		facet *= dot(facet, VIEW) < 0.0 ? -1.0 : 1.0;
		NORMAL = normalize(mix(NORMAL, facet, min(hurt * 1.6, 0.9)));
	}
	AO = clamp(stuff.a * 1.1, 0.0, 1.0);
	AO_LIGHT_AFFECT = 0.3;
	ALBEDO = color;
	ROUGHNESS = rough;
	METALLIC = metal;
	SPECULAR = shine;
	EMISSION = glow;
}
