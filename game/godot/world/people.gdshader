// Everybody on the sidewalks, drawn with the one body of people_mesh.gd: this
// picks what each person wears, hides the rest and moves the limbs.
//
// INSTANCE_CUSTOM: steps taken in cycles, speed in m/s, what they do (0 walks,
// 1 stands with a phone, 2 waits, 3 flees) and a random share.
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

const float HIP = 0.91;
const float KNEE = 0.49;
const float ANKLE = 0.085;
const float SHOULDER = 1.395;
const float ELBOW = 1.125;

const vec3 TOPS[14] = {
	vec3(0.035, 0.04, 0.055), vec3(0.02, 0.02, 0.022), vec3(0.42, 0.42, 0.40), vec3(0.13, 0.14, 0.15),
	vec3(0.05, 0.085, 0.17), vec3(0.27, 0.05, 0.045), vec3(0.30, 0.25, 0.18), vec3(0.055, 0.10, 0.075),
	vec3(0.55, 0.54, 0.50), vec3(0.11, 0.045, 0.07), vec3(0.36, 0.20, 0.05), vec3(0.09, 0.17, 0.24),
	vec3(0.19, 0.13, 0.09), vec3(0.03, 0.03, 0.033)
};
const vec3 LEGS[7] = {
	vec3(0.035, 0.05, 0.09), vec3(0.06, 0.085, 0.14), vec3(0.018, 0.018, 0.022), vec3(0.07, 0.07, 0.075),
	vec3(0.19, 0.15, 0.10), vec3(0.022, 0.026, 0.04), vec3(0.11, 0.14, 0.19)
};
const vec3 SKINS[6] = {
	vec3(0.52, 0.31, 0.21), vec3(0.42, 0.23, 0.14), vec3(0.29, 0.15, 0.085), vec3(0.18, 0.085, 0.05),
	vec3(0.10, 0.048, 0.03), vec3(0.58, 0.37, 0.27)
};
const vec3 HAIRS[5] = {
	vec3(0.012, 0.010, 0.009), vec3(0.03, 0.018, 0.012), vec3(0.012, 0.010, 0.009), vec3(0.08, 0.045, 0.022),
	vec3(0.20, 0.19, 0.18)
};
const vec3 CANOPIES[6] = {
	vec3(0.015), vec3(0.02, 0.025, 0.06), vec3(0.015), vec3(0.16, 0.02, 0.025), vec3(0.025, 0.06, 0.07),
	vec3(0.02)
};

float pick(float seed, float n) {
	return fract(sin(seed * 913.37 + n * 78.233) * 43758.5453);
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

void vertex() {
	int limb = int(COLOR.r * 8.0 + 0.5);
	int made = int(COLOR.g * 8.0 + 0.5);
	int option = int(COLOR.b * 8.0 + 0.5);
	float seed = INSTANCE_CUSTOM.w;
	float speed = INSTANCE_CUSTOM.y;
	int doing = int(INSTANCE_CUSTOM.z + 0.5);
	at = VERTEX;
	stuff = float(made);
	limb_of = float(limb);

	bool woman = pick(seed, 1.0) < 0.5;
	bool umbrella = wet > 0.8 && pick(seed, 2.0) < 0.62 && doing != 3 && doing != 1;
	float bags = pick(seed, 3.0);
	bool skirt = woman && pick(seed, 4.0) < 0.22;
	bool backpack = bags < 0.34;
	bool handbag = woman && bags > 0.62;
	bool long_hair = woman ? pick(seed, 5.0) < 0.72 : pick(seed, 5.0) < 0.06;
	bool shown = option == 0 || (option == 1 && backpack) || (option == 2 && long_hair)
			|| (option == 3 && umbrella) || (option == 4 && handbag) || (option == 5 && skirt);

	// Clothes. A rainy night brings out coats, a dry one leaves arms bare.
	float shade = mix(0.75, 1.25, pick(seed, 6.0));
	cloth_top = TOPS[int(pick(seed, 7.0) * 13.99)] * shade;
	cloth_legs = LEGS[int(pick(seed, 8.0) * 6.99)] * mix(0.8, 1.2, pick(seed, 9.0));
	skin = SKINS[int(pick(seed, 10.0) * 5.99)];
	// Grey hair is worn short here: long, it reads as a hood from the car.
	hair = HAIRS[int(pick(seed, 11.0) * (long_hair ? 3.99 : 4.99))];
	cloth_bag = made == 6 ? CANOPIES[int(pick(seed, 12.0) * 5.99)] : TOPS[int(pick(seed, 13.0) * 13.99)] * 0.7;
	pattern = pick(seed, 14.0);
	bool coat = pick(seed, 15.0) < 0.35 + 0.5 * wet;
	bool shorts = !woman && !coat && pick(seed, 16.0) < 0.28;
	bare = vec2(skirt ? 0.62 : (shorts ? 0.50 : -1.0), coat ? -1.0 : 1.19);

	vec3 p = VERTEX;
	vec3 n = NORMAL;
	// Build: shoulders, hips and belly.
	if (limb != 5 && made != 6 && made != 7) {
		float up = smoothstep(1.12, 1.36, p.y);
		float hips = smoothstep(0.62, 0.9, p.y) * (1.0 - smoothstep(0.95, 1.12, p.y));
		float width = mix(1.0, woman ? 0.89 : 1.05, up) * mix(1.0, woman ? 1.05 : 0.97, hips);
		p.x *= width;
		float belly = pick(seed, 17.0) * pick(seed, 17.0);
		if (limb == 0 && option != 1 && option != 4) {
			float middle = bump(p.y * 0.5, 0.545, 0.075);
			p.z -= step(p.z, 0.0) * middle * belly * 0.11;
			p.x *= 1.0 + middle * belly * 0.22;
		}
	}

	float t = INSTANCE_CUSTOM.x;
	float stride = clamp(speed / 1.25, 0.0, 1.0);
	float run = smoothstep(2.2, 4.8, speed);
	if (doing == 3 && speed < 1.0) {
		stride = 0.0;
	}
	bool right_side = limb == 2 || limb == 4;
	float cycle = t + (right_side ? 0.5 : 0.0);
	float bob = 0.0;
	vec2 yz = p.yz;
	vec2 up_way = n.yz;

	if (limb == 1 || limb == 2) {
		vec2 pose = leg_pose(cycle, stride, run);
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
		float out_way = 0.0;
		if (doing == 1 && right_side) {
			shoulder = 0.42;
			elbow = 1.95;
		} else if (doing == 3) {
			// Hands up: that was close.
			shoulder = mix(1.55, shoulder, run) + 0.05 * sin(TIME * 9.0 + seed * 40.0);
			elbow = mix(1.35, elbow, run);
		} else if (doing == 2 && bags > 0.5) {
			shoulder = 0.10;
			elbow = 0.30;
		}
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
		float nod = doing == 1 ? -0.42 : -0.03;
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
		p.yz = swing(p.yz, vec2(HIP, 0.0), lean * smoothstep(HIP - 0.05, HIP + 0.15, at.y));
	}
	// The foot that carries stays on the ground; a run has a moment without.
	bob = 0.05 * run * stride * abs(sin(TAU * t)) - min(lifted(leg_pose(t, stride, run)), lifted(leg_pose(t + 0.5, stride, run)));
	// Whoever stands shifts the weight from one leg to the other.
	p.x += (1.0 - stride) * 0.012 * sin(TIME * 0.7 + seed * 60.0) * smoothstep(0.1, 0.9, at.y);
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

void fragment() {
	int made = int(stuff + 0.5);
	int limb = int(limb_of + 0.5);
	vec3 color = skin;
	float rough = 0.55;
	if (made == 1) {
		bool sleeve = limb == 3 || limb == 4;
		color = cloth_top;
		rough = 0.86;
		if (sleeve && at.y < bare.y) {
			color = skin;
			rough = 0.55;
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
		// Folds under the arms and at the waist.
		color *= 0.84 + 0.16 * smoothstep(0.86, 1.02, at.y);
	} else if (made == 2) {
		bool leg = limb == 1 || limb == 2;
		color = cloth_legs;
		rough = 0.9;
		if (leg && at.y < bare.x) {
			color = skin;
			rough = 0.55;
		} else if (leg) {
			color *= 0.9 + 0.2 * smoothstep(0.35, 0.7, at.y);
		}
	} else if (made == 3) {
		color = pattern < 0.45 ? vec3(0.42, 0.41, 0.39) : vec3(0.025, 0.022, 0.02);
		color = mix(color, vec3(0.5), step(at.y, 0.016) * step(pattern, 0.45));
		rough = 0.6;
	} else if (made == 4) {
		color = hair;
		rough = 0.5;
	} else if (made == 5) {
		color = cloth_bag;
		rough = 0.8;
	} else if (made == 6) {
		color = cloth_bag;
		rough = mix(0.6, 0.22, wet);
	} else if (made == 7) {
		color = vec3(0.35);
		rough = 0.35;
	} else if (limb == 5 && at.z < -0.03) {
		vec2 face = vec2(abs(at.x), at.y);
		color = mix(color, color * 0.62, eye(face - vec2(0.030, 1.632), vec2(0.021, 0.013)) * 0.7);
		color = mix(color, vec3(0.27, 0.25, 0.24), eye(face - vec2(0.030, 1.628), vec2(0.0125, 0.0055)));
		color = mix(color, vec3(0.012), eye(face - vec2(0.030, 1.628), vec2(0.0052, 0.0055)));
		color = mix(color, hair, eye(face - vec2(0.031, 1.6485), vec2(0.019, 0.0036)) * 0.85);
		color = mix(color, color * vec3(0.72, 0.42, 0.40), eye(face - vec2(0.0, 1.553), vec2(0.023, 0.0055)));
	}
	// Drops darken cloth and give it a dull shine.
	float soaked = wet * float(made == 1 || made == 2 || made == 5) * 0.35;
	ALBEDO = color * (1.0 - soaked * 0.5);
	ROUGHNESS = mix(rough, 0.5, soaked);
	SPECULAR = 0.4;
	if (made == 6) {
		// Street light comes through the cloth.
		BACKLIGHT = color * 0.3;
	}
}
