// Everybody on the sidewalks, drawn with the one body of people_mesh.gd: this
// picks what each person wears, hides the rest and moves the limbs.
//
// INSTANCE_CUSTOM: steps taken in cycles, speed in m/s, what they do (0 walks,
// 1 stands with a phone, 2 waits, 3 flees, 4 talks, 5 sits, 6 plays the guitar,
// 7 rides, 8 sits on the ground, 9 shakes a fist) plus how far into that pose
// they are in its fraction, 0..0.49; and the role plus a random share, in
// sixteenths (0 anybody, 1 office, 2 guard, 3 runner, 4 party, 5 courier,
// 6 sweeper, 7 has a dog, 8 police). Shares under a half are women. Who rides has metres
// done in place of the steps; the bicycle is bicycle_mesh.gd, whose sizes are
// here.
shader_type spatial;

uniform float wet = 0.5;

varying vec3 at;
varying flat vec3 cloth_top;
varying flat vec3 cloth_legs;
varying flat vec3 cloth_bag;
varying flat vec3 skin;
varying flat vec3 hair;
// Bare below this height on the legs and on the arms.
varying flat vec2 bare;
varying flat float pattern;
varying float stuff;
varying float limb_of;
varying flat float job;
varying flat float luck;

const float HIP = 0.91;
const float KNEE = 0.49;
const float ANKLE = 0.085;
const float SHOULDER = 1.395;
const float ELBOW = 1.125;

vec3 people_tops(int i) {
	vec3 found = vec3(0.035, 0.04, 0.055);
	found = i == 1 ? vec3(0.02, 0.02, 0.022) : found;
	found = i == 2 ? vec3(0.42, 0.42, 0.40) : found;
	found = i == 3 ? vec3(0.13, 0.14, 0.15) : found;
	found = i == 4 ? vec3(0.05, 0.085, 0.17) : found;
	found = i == 5 ? vec3(0.27, 0.05, 0.045) : found;
	found = i == 6 ? vec3(0.30, 0.25, 0.18) : found;
	found = i == 7 ? vec3(0.055, 0.10, 0.075) : found;
	found = i == 8 ? vec3(0.55, 0.54, 0.50) : found;
	found = i == 9 ? vec3(0.11, 0.045, 0.07) : found;
	found = i == 10 ? vec3(0.36, 0.20, 0.05) : found;
	found = i == 11 ? vec3(0.09, 0.17, 0.24) : found;
	found = i == 12 ? vec3(0.19, 0.13, 0.09) : found;
	found = i == 13 ? vec3(0.03, 0.03, 0.033) : found;
	return found;
}
vec3 people_legs(int i) {
	vec3 found = vec3(0.035, 0.05, 0.09);
	found = i == 1 ? vec3(0.06, 0.085, 0.14) : found;
	found = i == 2 ? vec3(0.018, 0.018, 0.022) : found;
	found = i == 3 ? vec3(0.07, 0.07, 0.075) : found;
	found = i == 4 ? vec3(0.19, 0.15, 0.10) : found;
	found = i == 5 ? vec3(0.022, 0.026, 0.04) : found;
	found = i == 6 ? vec3(0.11, 0.14, 0.19) : found;
	return found;
}
vec3 people_skins(int i) {
	vec3 found = vec3(0.52, 0.31, 0.21);
	found = i == 1 ? vec3(0.42, 0.23, 0.14) : found;
	found = i == 2 ? vec3(0.29, 0.15, 0.085) : found;
	found = i == 3 ? vec3(0.18, 0.085, 0.05) : found;
	found = i == 4 ? vec3(0.10, 0.048, 0.03) : found;
	found = i == 5 ? vec3(0.58, 0.37, 0.27) : found;
	return found;
}
vec3 people_hairs(int i) {
	vec3 found = vec3(0.012, 0.010, 0.009);
	found = i == 1 ? vec3(0.03, 0.018, 0.012) : found;
	found = i == 2 ? vec3(0.012, 0.010, 0.009) : found;
	found = i == 3 ? vec3(0.08, 0.045, 0.022) : found;
	found = i == 4 ? vec3(0.20, 0.19, 0.18) : found;
	return found;
}
vec3 people_canopies(int i) {
	vec3 found = vec3(0.015);
	found = i == 1 ? vec3(0.02, 0.025, 0.06) : found;
	found = i == 2 ? vec3(0.015) : found;
	found = i == 3 ? vec3(0.16, 0.02, 0.025) : found;
	found = i == 4 ? vec3(0.025, 0.06, 0.07) : found;
	found = i == 5 ? vec3(0.02) : found;
	return found;
}

float pick(float seed, float n) {
	return fract(sin(seed * 913.37 + n * 78.233) * 43758.5453);
}

vec3 people_suits(int i) {
	vec3 found = vec3(0.020, 0.028, 0.060);
	found = i == 1 ? vec3(0.035, 0.036, 0.040) : found;
	found = i == 2 ? vec3(0.012, 0.012, 0.014) : found;
	found = i == 3 ? vec3(0.10, 0.105, 0.115) : found;
	found = i == 4 ? vec3(0.24, 0.19, 0.13) : found;
	return found;
}
vec3 people_brights(int i) {
	vec3 found = vec3(0.50, 0.68, 0.05);
	found = i == 1 ? vec3(0.80, 0.20, 0.04) : found;
	found = i == 2 ? vec3(0.04, 0.42, 0.62) : found;
	found = i == 3 ? vec3(0.66, 0.04, 0.26) : found;
	found = i == 4 ? vec3(0.30, 0.08, 0.50) : found;
	found = i == 5 ? vec3(0.72, 0.52, 0.04) : found;
	return found;
}
vec3 people_nights(int i) {
	vec3 found = vec3(0.45, 0.015, 0.03);
	found = i == 1 ? vec3(0.012, 0.012, 0.014) : found;
	found = i == 2 ? vec3(0.42, 0.05, 0.24) : found;
	found = i == 3 ? vec3(0.03, 0.10, 0.28) : found;
	found = i == 4 ? vec3(0.50, 0.49, 0.46) : found;
	found = i == 5 ? vec3(0.02, 0.16, 0.12) : found;
	found = i == 6 ? vec3(0.26, 0.05, 0.32) : found;
	found = i == 7 ? vec3(0.42, 0.30, 0.05) : found;
	return found;
}

// Turns (y, z) about a joint; positive swings what hangs below it forward.
vec2 swing(vec2 p, vec2 joint, float angle) {
	vec2 q = p - joint;
	float c = cos(angle);
	float s = sin(angle);
	return joint + vec2(c * q.x - s * q.y, s * q.x + c * q.y);
}

float bump(float t, float middle, float width) {
	float d = abs(fract(t - middle + 0.5) - 0.5) / width;
	return exp(-d * d);
}

// The angles of hip and knee: the heel lands at 0, the foot leaves at 0.6.
vec2 leg_pose(float cycle, float stride, float run) {
	float hip = mix(0.13 + 0.40 * cos(TAU * cycle), 0.38 + 0.72 * cos(TAU * cycle), run);
	float knee = 0.08 + 0.24 * bump(cycle, 0.14, 0.085) + mix(1.02, 1.75, run) * bump(cycle, 0.73, 0.125);
	return vec2(hip * stride, mix(0.03, knee, stride));
}

// How far off the ground that leaves the foot.
float lifted(vec2 pose) {
	return HIP - ANKLE - (HIP - KNEE) * cos(pose.x) - (KNEE - ANKLE) * cos(pose.x - pose.y);
}

// Where the crank, the feet and the saddle of a bicycle are, as (y, z).
const vec2 CRANK = vec2(0.29, 0.03);
const float CRANK_M = 0.17;
const vec2 SADDLE = vec2(0.985, 0.20);
const float METRES_PER_TURN = 5.2;

// Hip and knee that put the ankle on a pedal.
vec2 pedal_pose(float turn, float stopped) {
	vec2 ankle = CRANK + CRANK_M * vec2(cos(turn), -sin(turn)) + vec2(0.11, 0.09);
	vec2 d = ankle - SADDLE;
	float a = HIP - KNEE;
	float b = KNEE - ANKLE;
	float reach = clamp(length(d), 0.3, a + b - 0.004);
	float knee = acos(clamp((reach * reach - a * a - b * b) / (2.0 * a * b), -1.0, 1.0));
	float hip = atan(-d.y, -d.x) + atan(b * sin(knee), a + b * cos(knee));
	return mix(vec2(hip, knee), vec2(0.10, 0.06), stopped);
}

void vertex() {
	int limb = int(COLOR.r * 32.0 + 0.5);
	int made = int(COLOR.g * 32.0 + 0.5);
	int option = int(COLOR.b * 32.0 + 0.5);
	int role = int(INSTANCE_CUSTOM.w * 16.0);
	float seed = fract(INSTANCE_CUSTOM.w * 16.0);
	float speed = INSTANCE_CUSTOM.y;
	int doing = int(INSTANCE_CUSTOM.z);
	float posed = smoothstep(0.0, 0.48, fract(INSTANCE_CUSTOM.z));
	job = float(role);
	luck = seed;
	bool office = role == 1;
	bool officer = role == 8;
	bool guard = role == 2 || officer;
	bool runner = role == 3;
	bool party = role == 4;
	bool courier = role == 5;
	bool sweeper = role == 6;
	at = VERTEX;
	stuff = float(made);
	limb_of = float(limb);

	bool woman = seed < 0.5;
	bool seated = doing == 5 || doing == 8;
	bool rides = doing == 7;
	bool umbrella = wet > 0.8 && pick(seed, 2.0) < 0.62 && !guard && !runner && !courier && !sweeper
			&& (doing == 0 || doing == 2 || doing == 4);
	bool drinks = (doing == 4 || doing == 5) && !umbrella && pick(seed, 18.0) < 0.7;
	float bags = pick(seed, 3.0);
	float hairs = pick(seed, 5.0);
	bool skirt = woman && !seated && !rides && pick(seed, 4.0) < (party ? 0.72 : (office ? 0.35 : 0.2))
			&& !guard && role != 3 && role != 5 && role != 6;
	bool plain = role == 0 || party || role == 7;
	bool backpack = courier || (plain && bags < 0.3);
	bool handbag = woman && (plain || office) && bags > 0.6;
	bool briefcase = office && !handbag && doing <= 3 && !umbrella;
	bool cap = sweeper || courier || officer || (guard && pick(seed, 23.0) < 0.45) || (!woman && plain && hairs > 0.8);
	bool curls = !cap && !guard && (hairs > 0.45 && hairs < (woman ? 0.66 : 0.55));
	bool bald = !woman && !cap && pick(seed, 24.0) < 0.13;
	bool long_hair = woman && !curls && !cap && hairs < 0.45;
	bool bun = woman && !curls && !cap && hairs > 0.86;
	bool tail = woman && !curls && !long_hair && !bun;
	bool blazer = office || (guard && !cap);
	bool shown = option == 0 || (option == 1 && backpack) || (option == 2 && long_hair)
			|| (option == 3 && umbrella) || (option == 4 && handbag && !seated && !rides) || (option == 5 && skirt)
			|| (option == 6 && drinks) || (option == 7 && doing == 6) || (option == 8 && bun)
			|| (option == 9 && curls && !bald) || (option == 10 && cap) || (option == 11 && briefcase)
			|| (option == 12 && courier && !seated) || (option == 13 && blazer) || (option == 14 && doing == 1 && posed > 0.4)
			|| (option == 15 && blazer) || (option == 16 && tail) || (option == 17 && !bald);

	// Clothes. A rainy night brings out coats, a dry one leaves arms bare.
	float shade = mix(0.75, 1.25, pick(seed, 6.0));
	cloth_top = people_tops(int(pick(seed, 7.0) * 13.99)) * shade;
	cloth_legs = people_legs(int(pick(seed, 8.0) * 6.99)) * mix(0.8, 1.2, pick(seed, 9.0));
	skin = people_skins(int(pick(seed, 10.0) * 5.99));
	// Grey hair is worn short here: long, it reads as a hood from the car.
	hair = people_hairs(int(pick(seed, 11.0) * (long_hair || curls ? 3.99 : 4.99)));
	cloth_bag = made == 6 ? people_canopies(int(pick(seed, 12.0) * 5.99)) : people_tops(int(pick(seed, 13.0) * 13.99)) * 0.7;
	pattern = pick(seed, 14.0);
	bool coat = pick(seed, 15.0) < 0.35 + 0.5 * wet;
	bool shorts = !woman && !coat && pick(seed, 16.0) < 0.28;
	if (office) {
		cloth_top = people_suits(int(pick(seed, 7.0) * (woman ? 4.99 : 3.99)));
		cloth_legs = woman && pick(seed, 8.0) < 0.5 ? people_suits(2) : cloth_top;
		coat = true;
		shorts = false;
	} else if (guard) {
		cloth_top = cap ? vec3(0.045, 0.060, 0.095) : vec3(0.012);
		cloth_legs = vec3(0.012, 0.012, 0.015);
		if (officer) {
			cloth_top = vec3(0.235, 0.285, 0.335);
			cloth_legs = vec3(0.030, 0.040, 0.060);
		}
		coat = !cap;
		shorts = false;
	} else if (runner) {
		cloth_top = people_brights(int(pick(seed, 7.0) * 5.99));
		cloth_legs = vec3(0.015, 0.016, 0.02);
		coat = false;
		shorts = true;
	} else if (party) {
		cloth_top = people_nights(int(pick(seed, 7.0) * 7.99));
		cloth_legs = skirt ? cloth_top : (pick(seed, 8.0) < 0.6 ? vec3(0.014, 0.014, 0.018) : cloth_legs);
		coat = !woman && pick(seed, 15.0) < 0.35;
		shorts = false;
	} else if (courier) {
		cloth_top = people_brights(pick(seed, 7.0) < 0.6 ? 1 : 3) * 0.8;
		cloth_bag = cloth_top;
		coat = true;
	} else if (sweeper) {
		cloth_top = vec3(0.80, 0.17, 0.015);
		cloth_legs = cloth_top;
		coat = true;
		shorts = false;
	}
	float arms = (runner && pick(seed, 25.0) < 0.5) || (party && woman) ? 1.5 : 1.19;
	bare = vec2(skirt ? 0.62 : (shorts ? 0.50 : -1.0), coat ? -1.0 : arms);

	vec3 p = VERTEX;
	vec3 n = NORMAL;
	if ((limb == 3 || limb == 4) && made == 1 && p.y < 1.19 && bare.y > 0.0) {
		// An arm is thinner than its sleeve.
		vec2 bone = vec2(sign(p.x) * 0.208, 0.002);
		p.xz = bone + (p.xz - bone) * mix(0.74, 0.82, smoothstep(0.90, 1.08, p.y));
	}
	if (skirt && made == 1 && limb == 0 && option == 0) {
		// The blouse goes inside.
		p.xz *= mix(0.84, 1.0, smoothstep(0.955, 0.99, p.y));
	}
	// Build: from thin to fat, most in between, with broad guards.
	float weight = mix(-0.42, 1.0, pow(pick(seed, 20.0), 2.1));
	weight = runner ? min(weight, -0.12) : (guard ? max(weight, 0.28) : weight);
	bool body = made != 6 && made != 7 && made != 10 && made != 11 && option != 7 && option != 6 && option != 12;
	if (body && limb == 0) {
		float up = smoothstep(1.12, 1.36, p.y) * (1.0 - smoothstep(1.43, 1.48, p.y));
		float hips = smoothstep(0.62, 0.9, p.y) * (1.0 - smoothstep(0.95, 1.12, p.y));
		float middle = bump(p.y * 0.5, 0.525, 0.085);
		float width = 1.0 + up * (woman ? -0.10 : (guard ? 0.15 : 0.06)) + hips * (woman ? 0.07 : -0.03);
		width += weight * (0.17 + 0.17 * middle);
		float neck = smoothstep(1.44, 1.49, p.y);
		p.x *= mix(width, 1.0 + 0.12 * weight, neck);
		// Bellies go forward, and so does a chest.
		float front = step(p.z, 0.0);
		p.z *= 1.0 + weight * mix(0.20, 0.30, middle) * (1.0 - neck);
		p.z -= front * middle * max(weight, 0.0) * 0.085;
		p.z -= front * float(woman) * bump(p.y * 0.5, 0.638, 0.030) * 0.026 * (1.0 - smoothstep(0.10, 0.17, abs(p.x)));
	} else if (body && (limb == 1 || limb == 2)) {
		float middle = limb == 1 ? -0.092 : 0.092;
		float thick = 1.0 + weight * 0.30 * smoothstep(0.05, 0.6, p.y);
		p.x = middle * (1.0 + 0.14 * max(weight, 0.0)) + (p.x - middle) * thick;
		p.z *= made == 3 ? 1.0 : thick;
	} else if (body && (limb == 3 || limb == 4)) {
		float middle = limb == 3 ? -0.21 : 0.21;
		float out_by = weight * 0.030 + (guard ? 0.024 : (woman ? -0.016 : 0.010));
		p.x = middle + sign(middle) * out_by + (p.x - middle) * (1.0 + weight * 0.28 - (woman ? 0.1 : 0.0));
		p.z *= 1.0 + weight * 0.24;
	} else if (body && limb == 5) {
		p.x *= 1.0 + weight * 0.10 * (1.0 - smoothstep(1.60, 1.70, p.y)) - (woman ? 0.03 : 0.0);
	}

	float t = INSTANCE_CUSTOM.x;
	float stride = clamp(speed / 1.25, 0.0, 1.0);
	float run = smoothstep(2.2, 4.8, speed);
	if (doing > 3) {
		// Little by little, or the legs would snap into place.
		stride *= 1.0 - posed;
		run *= 1.0 - posed;
	}
	float stopped = rides ? 1.0 - smoothstep(0.2, 1.0, speed) : 0.0;
	// Whose turn it is to talk, and to drink.
	float says = smoothstep(0.1, 0.8, sin(TIME * 0.4 + seed * 50.0));
	float round_s = fract(TIME * 0.05 + seed * 7.0);
	float sips = smoothstep(0.84, 0.88, round_s) * (1.0 - smoothstep(0.95, 0.99, round_s));
	bool right_side = limb == 2 || limb == 4;
	float cycle = t + (right_side ? 0.5 : 0.0);
	float bob = 0.0;
	vec2 yz = p.yz;
	vec2 up_way = n.yz;

	if (limb == 1 || limb == 2) {
		vec2 stand = leg_pose(cycle, stride, run);
		vec2 pose = stand;
		if (doing == 5) {
			pose = vec2(1.40, 1.30) + (pick(seed, 19.0 + float(limb)) - 0.5) * vec2(0.12, 0.7);
		} else if (doing == 8) {
			pose = vec2(2.32, 1.98) + (pick(seed, 19.0 + float(limb)) - 0.5) * vec2(0.0, 0.3);
		} else if (rides) {
			float turn = TAU * (t / METRES_PER_TURN + (right_side ? 0.5 : 0.0));
			pose = pedal_pose(turn, right_side ? 0.0 : stopped);
		}
		pose = mix(stand, pose, posed);
		float hip = pose.x;
		float knee = pose.y;
		if (p.y < bare.x) {
			// No cloth around it.
			float middle = limb == 1 ? -0.092 : 0.092;
			yz.y *= made == 3 ? 1.0 : 0.84;
			p.x = middle + (p.x - middle) * (made == 3 ? 1.0 : 0.82);
		}
		float ankle = (0.16 * bump(cycle, 0.0, 0.07) - 0.42 * bump(cycle, 0.61, 0.07)) * stride;
		if (skirt) {
			hip *= 0.72;
		}
		float foot = made == 3 ? 1.0 : 1.0 - smoothstep(ANKLE, ANKLE + 0.05, p.y);
		yz = swing(yz, vec2(ANKLE, 0.0), ankle * foot);
		up_way = swing(up_way, vec2(0.0), ankle * foot);
		float below = 1.0 - smoothstep(KNEE - 0.055, KNEE + 0.055, p.y);
		yz = swing(yz, vec2(KNEE, 0.0), -knee * below);
		up_way = swing(up_way, vec2(0.0), -knee * below);
		float thigh = 1.0 - smoothstep(HIP - 0.14, HIP + 0.03, p.y);
		yz = swing(yz, vec2(HIP, 0.0), hip * thigh);
		up_way = swing(up_way, vec2(0.0), hip * thigh);
	} else if (limb == 3 || limb == 4) {
		float opposite = cos(TAU * (cycle + 0.5) + 0.25);
		float shoulder = (mix(0.05, 0.12, run) + mix(0.34, 0.85, run) * opposite) * stride;
		float elbow = mix(0.12, mix(0.26 + 0.16 * opposite, 1.75, run), stride);
		if (briefcase && !right_side) {
			shoulder *= 0.4;
			elbow = 0.06;
		} else if (role == 7 && !right_side) {
			shoulder = 0.24;
			elbow = 0.42;
		}
		vec2 easy = vec2(shoulder, elbow);
		float out_way = 0.0;
		if (doing == 4 || doing == 5) {
			float table = doing == 5 ? 0.22 : 0.0;
			if (drinks && right_side) {
				shoulder = 0.30 + table + 0.42 * sips;
				elbow = 1.55 + 0.62 * sips;
				out_way = -0.06 * sips;
			} else {
				// One hand talks, the other rests.
				float hand = right_side != drinks ? says : 0.0;
				shoulder = 0.04 + table + hand * (0.24 + 0.10 * sin(TIME * 3.1 + seed * 20.0));
				elbow = 0.18 + 3.0 * table + hand * (1.35 - 1.6 * table + 0.30 * sin(TIME * 4.3 + seed * 30.0));
				out_way = (right_side ? -0.16 : 0.16) * hand;
			}
		} else if (doing == 6) {
			shoulder = right_side ? 0.26 : 0.66;
			elbow = right_side ? 1.28 + 0.10 * sin(TIME * 12.0) : 1.30 + 0.05 * sin(TIME * 1.7);
			out_way = -0.36;
		} else if (doing == 8) {
			shoulder = 1.05;
			elbow = 0.42;
			out_way = right_side ? -0.12 : 0.12;
		} else if (rides) {
			shoulder = 1.24;
			elbow = 0.20;
			out_way = right_side ? 0.07 : -0.07;
		}
		if (doing == 1 && right_side) {
			shoulder = 0.42;
			elbow = 1.95;
		} else if (doing == 3) {
			// Hands up: that was close.
			shoulder = mix(1.55, shoulder, run) + 0.05 * sin(TIME * 9.0 + seed * 40.0);
			elbow = mix(1.35, elbow, run);
		} else if (doing == 9) {
			// A fist in the air for the driver.
			shoulder = right_side ? 2.35 + 0.16 * sin(TIME * 13.0) : -0.35;
			elbow = right_side ? 0.75 + 0.40 * sin(TIME * 13.0 + 0.6) : 1.35;
			out_way = right_side ? 0.0 : -0.10;
		} else if (doing == 2 && guard) {
			// Hands crossed in front.
			shoulder = 0.20;
			elbow = 0.55;
			out_way = right_side ? -0.26 : 0.26;
		} else if (doing == 2 && bags > 0.5) {
			shoulder = 0.10;
			elbow = 0.30;
		}
		shoulder = mix(easy.x, shoulder, posed);
		elbow = mix(easy.y, elbow, posed);
		out_way *= posed;
		if (umbrella && right_side) {
			shoulder = 0.24;
			elbow = 1.62;
			out_way = -0.10;
		}
		float below = 1.0 - smoothstep(ELBOW - 0.045, ELBOW + 0.045, p.y);
		yz = swing(yz, vec2(ELBOW, 0.004), elbow * below);
		up_way = swing(up_way, vec2(0.0), elbow * below);
		float arm = 1.0 - smoothstep(SHOULDER - 0.07, SHOULDER + 0.045, p.y);
		p.x += out_way * below * 0.5;
		yz = swing(yz, vec2(SHOULDER, 0.006), shoulder * arm);
		up_way = swing(up_way, vec2(0.0), shoulder * arm);
	} else if (limb == 5) {
		float nod = doing == 1 ? -0.42 : (rides ? 0.40 : (doing == 6 ? -0.22 : -0.03));
		nod *= posed;
		if (doing == 4 || doing == 5) {
			nod += 0.05 * says * sin(TIME * 5.0 + seed * 9.0) + 0.22 * sips;
			float look = 0.35 * sin(TIME * 0.23 + seed * 80.0);
			p.xz = mat2(vec2(cos(look), sin(look)), vec2(-sin(look), cos(look))) * p.xz;
			yz.x = p.y;
			yz.y = p.z;
		}
		yz = swing(yz, vec2(1.50, 0.01), nod);
		up_way = swing(up_way, vec2(0.0), nod);
	}
	p.yz = yz;
	n.yz = up_way;
	if (limb == 0 || limb >= 3) {
		// Shoulders turn against the hips and the body leans into a run.
		float turn = 0.09 * cos(TAU * t + PI) * stride * smoothstep(0.95, 1.35, at.y);
		p.xz = mat2(vec2(cos(turn), sin(turn)), vec2(-sin(turn), cos(turn))) * p.xz;
		float lean = -(0.03 * stride + 0.17 * run);
		lean = mix(lean, rides ? -0.55 : (doing == 8 ? -0.24 : (doing == 5 ? -0.10 : lean)), posed);
		p.yz = swing(p.yz, vec2(HIP, 0.0), lean * (limb >= 3 ? 1.0 : smoothstep(HIP - 0.05, HIP + 0.15, at.y)));
	}
	// The foot that carries stays on the ground; a run has a moment without.
	bob = 0.05 * run * stride * abs(sin(TAU * t)) - min(lifted(leg_pose(t, stride, run)), lifted(leg_pose(t + 0.5, stride, run)));
	// Whoever stands shifts the weight from one leg to the other.
	p.x += (1.0 - stride) * 0.012 * sin(TIME * 0.7 + seed * 60.0) * smoothstep(0.1, 0.9, at.y) * float(!seated && !rides);
	if (doing == 5) {
		bob = mix(bob, 0.54 - HIP, posed);
	} else if (doing == 8) {
		bob = mix(bob, 0.15 - HIP, posed);
	} else if (rides) {
		bob = SADDLE.x - HIP - 0.05 * stopped;
		p.z += SADDLE.y - 0.12 * stopped;
	}
	p.y += bob;
	VERTEX = shown ? p : vec3(0.0, 0.9, 0.0);
	NORMAL = normalize(n);
}

float cover(float d) {
	return clamp(0.5 - d / max(fwidth(d), 1e-4), 0.0, 1.0);
}

float eye(vec2 p, vec2 size) {
	return cover((length(p / size) - 1.0) * size.y);
}

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
	return mix(
		mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
		mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x),
		f.y
	);
}

// How far the cloth stands out where it hangs, bends and gathers, in metres.
float folds(int limb, bool legs, vec2 round_it) {
	float slant = round_it.x * 1.5 + at.y * 9.0;
	if (legs) {
		// Behind the knees, over the shoes and from the hips down.
		float knee = bump(at.y * 0.5, 0.25, 0.045);
		float hem = bump(at.y * 0.5, 0.065, 0.035);
		float hip = bump(at.y * 0.5, 0.41, 0.045);
		return 0.007 * knee * noise(vec2(round_it.x * 1.3 + luck * 40.0, at.y * 46.0))
				+ 0.009 * hem * noise(vec2(round_it.x * 1.1 + 9.0, at.y * 40.0))
				+ 0.006 * hip * noise(vec2(slant * 1.3, at.y * 17.0))
				+ 0.004 * noise(vec2(round_it.x * 2.2, at.y * 5.0));
	}
	if (limb == 3 || limb == 4) {
		float elbow = bump(at.y * 0.5, 0.56, 0.045);
		float cuff = bump(at.y * 0.5, 0.46, 0.03);
		float pit = bump(at.y * 0.5, 0.66, 0.035);
		// Around the top of the shoulder the turn means nothing.
		return smoothstep(1.41, 1.35, at.y) * (0.007 * (elbow + cuff) * noise(vec2(round_it.x * 1.2 + luck * 30.0, at.y * 52.0))
				+ 0.007 * pit * noise(vec2(slant * 1.6, at.y * 20.0)) + 0.003 * noise(vec2(round_it.x * 2.0, at.y * 7.0)));
	}
	// Down from the chest and gathered at the waist.
	float hang = smoothstep(1.32, 1.05, at.y);
	float waist = bump(at.y * 0.5, 0.475, 0.04);
	return 0.010 * hang * noise(vec2(round_it.x * 2.6 + luck * 20.0, at.y * 5.0))
			+ 0.008 * waist * noise(vec2(round_it.x * 1.4, at.y * 38.0))
			+ 0.006 * smoothstep(0.09, 0.17, abs(at.x)) * noise(vec2(slant * 1.4, at.y * 22.0));
}

// The share of the sky that arms, legs, chin and hems leave to what is beside them.
float open_sky(int limb, int made) {
	float out_x = abs(at.x);
	if (limb == 0) {
		float pit = smoothstep(0.09, 0.17, out_x) * bump(at.y * 0.5, 0.60, 0.11);
		float chin = made == 0 ? 0.45 * smoothstep(1.45, 1.52, at.y) * step(at.z, 0.02) : 0.0;
		float hem = made == 2 ? 0.5 * smoothstep(0.78, 0.85, at.y) : 0.0;
		float crotch = made == 2 ? 0.4 * smoothstep(0.86, 0.78, at.y) : 0.0;
		return 1.0 - max(max(0.42 * pit, chin), max(hem, crotch));
	}
	if (limb == 1 || limb == 2) {
		float inner = smoothstep(0.085, 0.02, out_x) * smoothstep(0.45, 0.85, at.y);
		return 1.0 - max(0.5 * inner, 0.35 * smoothstep(0.82, 0.88, at.y));
	}
	if (limb == 3 || limb == 4) {
		return 1.0 - 0.42 * smoothstep(0.215, 0.165, out_x) * smoothstep(0.95, 1.15, at.y);
	}
	return 1.0 - 0.38 * smoothstep(1.555, 1.51, at.y);
}

// Leans the surface by a height, as in Mikkelsen's bump mapping without tangents.
vec3 lean(vec3 n, vec3 eye_at, float height) {
	vec3 across = dFdx(eye_at);
	vec3 down = dFdy(eye_at);
	vec3 r1 = cross(down, n);
	vec3 r2 = cross(n, across);
	float size = dot(across, r1);
	return normalize(abs(size) * n - sign(size) * (dFdx(height) * r1 + dFdy(height) * r2));
}

void fragment() {
	int made = int(stuff + 0.5);
	int limb = int(limb_of + 0.5);
	int role = int(job + 0.5);
	bool woman = luck < 0.5;
	bool office = role == 1;
	bool officer = role == 8;
	bool guard = role == 2 || officer;
	vec3 color = skin;
	float rough = 0.55;
	bool bare_skin = made == 0;
	bool cloth = made == 1 || made == 2;
	// Folds and hair count only where a pixel is smaller than they are.
	float near = 1.0 - smoothstep(0.004, 0.012, fwidth(at.y) + fwidth(at.x));
	float middle = limb == 1 || limb == 3 ? -1.0 : (limb == 2 || limb == 4 ? 1.0 : 0.0);
	middle *= limb == 1 || limb == 2 ? 0.092 : 0.208;
	vec2 round_it = vec2(atan(at.x - middle, -at.z), at.y);
	float height = 0.0;
	if (made == 1) {
		bool sleeve = limb == 3 || limb == 4;
		color = cloth_top;
		rough = 0.86;
		// How far down the neck of the shirt goes: some deep, most not.
		float neck = woman && role != 3 && !office && !guard ? mix(1.335, 1.45, smoothstep(0.1, 0.8, fract(luck * 31.0))) : 1.447;
		float line = at.y - neck - abs(at.x) * mix(0.0, 1.05, smoothstep(1.44, 1.36, neck)) - 6.0 * at.x * at.x - 0.10 * smoothstep(-0.06, 0.05, at.z);
		if (sleeve && at.y < bare.y) {
			color = skin;
			bare_skin = true;
		} else if (limb == 0 && line > 0.0 && !office && !guard && role != 6 && role != 5) {
			color = skin;
			bare_skin = true;
		} else if (office || (guard && bare.y < 0.0)) {
			// Shirt and tie between the lapels.
			if (limb == 0 && at.z < 0.0) {
				float deep = smoothstep(1.10, 1.47, at.y);
				float gap = abs(at.x) - 0.082 * deep;
				float lapel = abs(abs(at.x) - 0.082 * deep - 0.020) - 0.0016;
				vec3 shirt = office && pattern < 0.3 ? vec3(0.30, 0.38, 0.52) : vec3(0.56, 0.56, 0.55);
				color = mix(color, color * 0.35, cover(lapel) * step(1.10, at.y));
				color = mix(color, shirt, cover(gap) * step(1.10, at.y));
				float tie = abs(at.x) - mix(0.017, 0.010, smoothstep(1.15, 1.46, at.y));
				vec3 silk = guard ? vec3(0.012) : people_nights(int(fract(luck * 77.0) * 7.99)) * 0.8;
				color = mix(color, silk, cover(tie) * step(1.10, at.y) * float(!woman));
				color = mix(color, vec3(0.01), cover(length(at.xy - vec2(0.0, 1.03)) - 0.007));
			}
		} else if (guard) {
			// Uniform: a badge, a belt and a pale strip on the back.
			color = mix(color, vec3(0.45, 0.36, 0.08), cover(length(at.xy - vec2(-0.085, 1.30)) - 0.017) * step(at.z, 0.0) * float(limb == 0));
			color = mix(color, vec3(0.50, 0.42, 0.06), step(abs(at.x), 0.12) * step(abs(at.y - 1.29), 0.026) * step(0.0, at.z) * float(limb == 0));
			if (officer && limb == 0) {
				// The dark vest over the shirt, with a strip that shines.
				float vest = step(abs(at.x), 0.165) * step(at.y, 1.42) * step(0.96, at.y);
				vec3 cloth = mix(vec3(0.016, 0.020, 0.030), vec3(0.62, 0.66, 0.68), step(abs(at.y - 1.12), 0.016));
				float name = step(abs(at.x), 0.10) * step(abs(at.y - 1.30), 0.024) * step(0.0, at.z);
				float badge = cover(length(at.xy - vec2(-0.085, 1.31)) - 0.019) * step(at.z, 0.0);
				color = mix(color, mix(mix(cloth, vec3(0.72), name), vec3(0.55, 0.45, 0.12), badge), vest);
			}
			color = mix(color, vec3(0.01), step(at.y, 0.905) * float(limb == 0));
		} else if (role == 6) {
			// Strips that shine in the headlights.
			color = mix(color, vec3(0.62, 0.64, 0.60), step(abs(at.y - 1.17), 0.022) * float(limb == 0));
		} else if (role == 4 && !woman && pattern < 0.45) {
			// The good shirt, with flowers.
			vec2 petals = fract(vec2(atan(at.x, at.z) * 2.6, at.y * 9.0)) - 0.5;
			color = mix(color, color * 0.3 + vec3(0.30, 0.22, 0.10), cover((length(petals) - 0.27) * 0.11));
		} else if (pattern < 0.13) {
			// Stripes.
			color = mix(color, color * 0.25 + vec3(0.25), cover(abs(fract(at.y / 0.062) - 0.5) * 0.062 - 0.012));
		} else if (pattern < 0.40 && limb == 0 && at.z < 0.0) {
			// An open jacket over a light shirt.
			float gap = abs(at.x) - mix(0.022, 0.075, smoothstep(0.95, 1.45, at.y));
			color = mix(color, vec3(0.38, 0.37, 0.35), cover(gap) * step(at.y, 1.47));
		} else if (pattern > 0.86 && limb == 0 && at.z < 0.0) {
			// A print on the chest.
			color = mix(color, vec3(0.45, 0.44, 0.42) - color, cover(length((at.xy - vec2(0.0, 1.27)) / vec2(1.3, 1.0)) - 0.055));
		}
		if (!bare_skin) {
			// The seams of the hems, a little darker.
			float seam = sleeve ? abs(at.y - bare.y - 0.022) : abs(at.y - 0.872);
			color *= 1.0 - 0.25 * near * cover(seam - 0.0012);
			seam = limb == 0 && !office && !guard ? abs(line + 0.016) : 1.0;
			color *= 1.0 - 0.3 * near * cover(seam - 0.0012);
		}
	} else if (made == 2) {
		bool leg = limb == 1 || limb == 2;
		color = cloth_legs;
		rough = 0.9;
		if (leg && at.y < bare.x) {
			color = skin;
			bare_skin = true;
		} else if (leg) {
			// Jeans fade on the thigh and along the seams.
			float jeans = float(!office && !guard && role != 6 && cloth_legs.b > cloth_legs.r * 1.5);
			float worn = bump(at.y * 0.5, 0.36, 0.07) * smoothstep(0.0, -0.08, at.z);
			color *= 0.9 + 0.2 * smoothstep(0.35, 0.7, at.y) + 0.55 * jeans * worn;
			float seam = abs(abs(round_it.x) - 1.57) - 0.018;
			color *= 1.0 - near * 0.28 * cover(seam * 0.08);
			color *= 1.0 + near * jeans * 0.22 * (noise(vec2(round_it.x * 90.0, at.y * 260.0)) - 0.5);
			color = mix(color, vec3(0.62, 0.64, 0.60), step(abs(at.y - 0.33), 0.020) * float(role == 6));
		}
	} else if (made == 3) {
		bool leather = pattern >= 0.45 || office || guard || role == 6;
		color = leather ? vec3(0.025, 0.022, 0.02) : vec3(0.42, 0.41, 0.39);
		color = role == 3 ? cloth_top : color;
		color = mix(color, vec3(0.5), step(at.y, 0.016) * step(pattern, 0.45));
		rough = 0.6;
	} else if (made == 4) {
		// Strands, or curls: rough enough never to shine like a helmet.
		vec3 curl = sin(at * 210.0) * sin(at.yzx * 170.0 + 2.0);
		float turn = atan(at.x, at.z + 0.01);
		float strands = noise(vec2(turn * 34.0 + at.y * 9.0, at.y * 14.0)) + noise(vec2(turn * 71.0, at.y * 22.0 + 5.0)) - 1.0;
		float curly = step(0.095, length(at.xz)) * step(1.55, at.y);
		color = hair * (1.0 + mix(0.9 * strands, 0.28 * (curl.x + curl.y), curly) * mix(0.4, 1.0, near));
		height = mix(0.0, 0.0012 * (curl.x + curl.y), curly) * near;
		rough = mix(0.62, 0.9, curly);
	} else if (made == 5) {
		color = cloth_bag;
		rough = 0.8;
	} else if (made == 6) {
		color = cloth_bag;
		rough = mix(0.6, 0.22, wet);
	} else if (made == 7) {
		color = vec3(0.35);
		rough = 0.35;
	} else if (made == 8) {
		// Brown glass in a hand, or the wood of the guitar round its mouth.
		color = vec3(0.075, 0.030, 0.010);
		rough = 0.18;
		if (limb == 0) {
			color = mix(vec3(0.34, 0.17, 0.055), vec3(0.05, 0.025, 0.015), step(at.x, -0.12));
			color = mix(color, vec3(0.01), cover(length(at.xy - vec2(0.035, 1.013)) - 0.048) * step(at.z, -0.2));
			rough = 0.3;
		}
	} else if (made == 9) {
		color = guard ? vec3(0.02, 0.028, 0.045) : (role >= 5 && role < 7 ? cloth_top * 0.85 : cloth_bag);
		rough = 0.85;
	} else if (made == 10) {
		color = pattern < 0.5 ? vec3(0.055, 0.025, 0.012) : vec3(0.015);
		rough = 0.42;
	} else if (made == 11) {
		color = vec3(0.01);
		rough = 0.2;
		EMISSION = vec3(0.35, 0.50, 0.75) * step(0.0, at.z + 0.0562) * 0.9;
	} else if (made == 12) {
		color = office && pattern < 0.3 ? vec3(0.30, 0.38, 0.52) : vec3(0.56, 0.56, 0.55);
		rough = 0.8;
	}
	if (made == 0 && limb == 5) {
		// Cropped hair begins on the skin: a line over the forehead, down before the
		// ears and low at the neck.
		float line = mix(1.676, 1.590, smoothstep(-0.055, -0.015, at.z)) - 0.03 * smoothstep(0.0, 0.05, at.z);
		line += 0.004 * noise(at.xz * 260.0);
		bool shaved = !woman && pick(luck, 24.0) < 0.13;
		float ear = step(0.0725, abs(at.x)) * step(at.y, 1.645);
		color = mix(color, mix(color, hair, 0.82), smoothstep(-0.004, 0.012, at.y - line) * (1.0 - ear) * float(!shaved));
	}
	if (made == 0 && limb == 5 && at.z < -0.03) {
		vec2 face = vec2(abs(at.x), at.y);
		// Blood shows in the cheeks and on the nose.
		color *= mix(vec3(1.0), vec3(1.14, 0.90, 0.88), exp(-dot(face - vec2(0.040, 1.596), face - vec2(0.040, 1.596)) * 2600.0));
		color *= mix(vec3(1.0), vec3(1.12, 0.90, 0.88), exp(-dot(face - vec2(0.0, 1.592), face - vec2(0.0, 1.592)) * 5200.0));
		color = mix(color, color * 0.66, eye(face - vec2(0.030, 1.632), vec2(0.021, 0.013)) * 0.6);
		vec2 lid = face - vec2(0.030, 1.628);
		color = mix(color, vec3(0.25, 0.23, 0.22), eye(lid, vec2(0.0125, 0.0050)));
		color = mix(color, vec3(0.045, 0.022, 0.012), eye(lid, vec2(0.0056, 0.0056)) * step(abs(lid.y), 0.0050));
		color = mix(color, vec3(0.004), eye(lid, vec2(0.0026, 0.0026)));
		// The upper lid is a dark line, more so with make-up.
		float lash = abs(length(lid / vec2(0.0135, 0.0060)) - 1.0) * 0.006 - (woman ? 0.0013 : 0.0007);
		color = mix(color, vec3(0.010, 0.007, 0.006), cover(lash) * step(0.0, lid.y) * 0.9);
		color = mix(color, hair, eye(face - vec2(0.031, 1.6485), vec2(0.019, 0.0036)) * 0.85);
		vec3 lips = woman ? mix(color * vec3(0.8, 0.40, 0.38), vec3(0.36, 0.02, 0.03), step(0.55, pattern)) : color * vec3(0.72, 0.42, 0.40);
		color = mix(color, lips, eye(face - vec2(0.0, 1.553), vec2(0.023, 0.0070 - 0.0016 * exp(-face.x * face.x * 60000.0))));
		color = mix(color, color * 0.35, cover(abs(face.y - 1.5535 - face.x * 0.04) - 0.0008) * step(face.x, 0.021));
		float beard = float(!woman && fract(luck * 39.0) < 0.36);
		float jaw = smoothstep(1.592, 1.578, at.y + 0.35 * max(0.0, 0.045 - face.x)) * (1.0 - eye(face - vec2(0.0, 1.553), vec2(0.026, 0.008)));
		color = mix(color, hair * 1.3, jaw * beard * 0.88);
		// Glasses for some, dark ones for those who guard.
		float frame = abs(length((face - vec2(0.031, 1.627)) / vec2(1.15, 1.0)) - 0.0195) - 0.0022;
		bool wears = guard ? pattern > 0.4 : fract(luck * 53.0) < (office ? 0.38 : 0.14);
		color = mix(color, vec3(0.012), cover(frame) * float(wears));
		color = mix(color, vec3(0.008), cover(length((face - vec2(0.031, 1.627)) / vec2(1.15, 1.0)) - 0.0195) * float(wears && guard));
	}
	vec3 normal = NORMAL;
	if (cloth && !bare_skin) {
		// Suits are pressed, and what a guard wears is thick.
		float stiff = office || guard ? 1.0 : 2.2;
		height += stiff * folds(limb, made == 2, round_it);
	}
	normal = lean(normal, VERTEX, height * mix(0.35, 1.0, near));
	color *= open_sky(limb, made);
	if (bare_skin) {
		// Light goes a little way into skin and comes out red.
		BACKLIGHT = color * vec3(0.20, 0.07, 0.045);
		rough = 0.48;
	}
	NORMAL = normal;
	// Drops darken cloth and give it a dull shine.
	float soaked = wet * float(made == 1 || made == 2 || made == 5) * 0.35;
	ALBEDO = color * (1.0 - soaked * 0.5);
	ROUGHNESS = mix(rough, 0.5, soaked);
	SPECULAR = cloth && !bare_skin ? 0.22 : 0.4;
	if (made == 6) {
		// Street light comes through the cloth.
		BACKLIGHT = color * 0.3;
	}
}
