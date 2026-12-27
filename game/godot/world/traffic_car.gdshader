// Every car of the traffic, moving or parked. The mesh of traffic_cars.gd only
// has the outer shape; everything else is drawn here from the place on the car
// in metres: glass, seams, lamps, grille, plates, wheel arches and wheels.
//
// Instance colour: paint. INSTANCE_CUSTOM: metres driven, steering angle,
// lamps as bits (1 lit, 2 braking, 4 blinking right, 8 left) with a random share
// of 12 bits above them, and the dents: eight patches of three bits, clockwise
// from the front left corner (dc_traffic::Wreck).
shader_type spatial;

#include "res://world/traffic_car.gdshaderinc"

varying vec3 mark;
// Two ways of the car, as the eye sees them.
varying flat vec3 up;
varying flat vec3 rearward;
varying flat float part;

void vertex() {
	part = COLOR.a;
	paint = COLOR.rgb;
	int bits = int(INSTANCE_CUSTOM.z + 0.5);
	chance = float(bits >> 4) / 4096.0;
	int code = int(INSTANCE_CUSTOM.w + 0.5);
	corners = vec4(patch_at(code, 0), patch_at(code, 2), patch_at(code, 6), patch_at(code, 4));
	nose = patch_at(code, 1);
	hurt = 0.0;
	driven = step(0.01, INSTANCE_CUSTOM.x);
	lamps = vec4(float(bits & 1), float((bits >> 1) & 1), float((bits >> 2) & 1), float((bits >> 3) & 1));
	mark = vec3(UV.x, UV2);
	at = VERTEX;
	way = NORMAL;
	vec3 to_eye = normalize(CAMERA_POSITION_WORLD - (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz);
	facing = max(-dot(to_eye, normalize(MODEL_MATRIX[2].xyz)), 0.0);
	eye = (CAMERA_POSITION_WORLD - MODEL_MATRIX[3].xyz) * mat3(MODEL_MATRIX);
	up = MODELVIEW_NORMAL_MATRIX * vec3(0.0, 1.0, 0.0);
	rearward = MODELVIEW_NORMAL_MATRIX * vec3(0.0, 0.0, 1.0);
	if (part > 0.5 && part < 0.7) {
		// A wheel: mark is its radius, where its axle is and whether it steers.
		float rolled = INSTANCE_CUSTOM.x / max(mark.x, 0.1);
		vec2 spoke = vec2(VERTEX.y - mark.x, VERTEX.z - mark.y);
		at = vec3(VERTEX.x, spoke);
		at.yz = mat2(vec2(cos(rolled), sin(rolled)), vec2(-sin(rolled), cos(rolled))) * at.yz;
		float turn = INSTANCE_CUSTOM.y * mark.z;
		float middle = sign(VERTEX.x) * (half_width - 0.12);
		vec2 flat_place = vec2(VERTEX.x - middle, VERTEX.z - mark.y);
		mat2 steer = mat2(vec2(cos(turn), -sin(turn)), vec2(sin(turn), cos(turn)));
		VERTEX.xz = steer * flat_place + vec2(middle, mark.y);
		NORMAL.xz = steer * NORMAL.xz;
	} else if (code > 0) {
		VERTEX = crush(VERTEX, code, hurt);
	}
}

void fragment() {
	bool bus = style == BUS;
	vec3 n = normalize(way);
	float side = abs(at.x);
	vec3 color = paint;
	float rough = 0.3;
	float metal = 0.12;
	vec3 glow = vec3(0.0);
	// A lamp goes with its corner.
	vec4 alive = 1.0 - step(0.4, corners);
	float broken = 0.0;
	float luck = fract(chance * 31.0);
	float away = distance(eye, at);
	// The way the sheet leans here: up and to the back.
	vec2 bend = vec2(0.0);
	float open_air = 1.0;

	if (part > 0.5 && part < 0.7) {
		float r = length(at.yz) / mark.x;
		float rim = cover(r - 0.67);
		float turn = atan(at.y, at.z) / 6.2832;
		float hole;
		vec3 alloy = vec3(0.36, 0.37, 0.38);
		if (bus || luck < 0.3) {
			// Steel with a cap over it, slots near the edge.
			float slots = bus ? 10.0 : 12.0;
			float gap = (abs(fract(turn * slots) - 0.5) - 0.2) * 6.2832 * r / slots;
			hole = cover(max(gap, abs(r - 0.54) - 0.05) * mark.x);
			alloy *= 0.8;
		} else if (luck < 0.45) {
			// Bare steel, painted black, with small round holes.
			vec2 q = vec2((fract(turn * 9.0) - 0.5) * 6.2832 * r / 9.0, r - 0.48);
			hole = cover((length(q) - 0.055) * mark.x);
			alloy = mix(vec3(0.045), vec3(0.3), cover((r - 0.17) * mark.x));
		} else {
			float spokes = luck < 0.7 ? 5.0 : (luck < 0.85 ? 7.0 : 10.0);
			// Spokes that grow thinner towards the rim, on a hub.
			float across = (0.5 - abs(fract(turn * spokes) - 0.5)) * 6.2832 * r / spokes;
			float wide = mix(0.085, 0.045, r / 0.6) * (spokes > 6.0 ? 0.85 : 1.2);
			hole = cover(max(max(wide - across, 0.23 - r), r - 0.585) * mark.x);
			alloy *= 1.0 - 0.35 * smoothstep(wide * 0.5, wide, across);
		}
		// Nuts around the hub, and the disc of the brake behind the holes.
		vec2 nut = vec2((fract(turn * 4.0) - 0.5) * 6.2832 * r / 4.0, r - 0.14);
		alloy *= 1.0 - 0.6 * cover((length(nut) - 0.022) * mark.x);
		vec3 deep = vec3(0.012) + vec3(0.07) * step(0.2, r) * step(r, 0.46);
		float groove = step(0.985, r) * step(0.5, fract(abs(at.x) * 38.0)) + 0.6 * cover(abs(r - 0.86) - 0.006);
		vec3 rubber = vec3(0.020) * (1.0 - 0.6 * min(groove, 1.0));
		color = mix(rubber, mix(alloy, deep, hole), rim);
		// Brake dust and the street.
		color = mix(color, vec3(0.05, 0.045, 0.04), 0.35 * chance + 0.15);
		rough = mix(0.86, mix(0.32, 0.8, hole), rim);
		metal = 0.7 * rim * (1.0 - hole);
		open_air = 0.75;
	} else if (part < 0.15) {
		// The bar on the roof of a patrol: on its rounds one side and then the
		// other lights up slowly. In a hurry it is another car (police/).
		float turn = sin(TIME * 3.4 + chance * 6.2832);
		float level = smoothstep(-0.2, 0.8, at.x < 0.0 ? turn : -turn);
		vec3 lens = at.x < 0.0 ? vec3(1.0, 0.006, 0.03) : vec3(0.008, 0.14, 1.0);
		float rib = cover(min(abs(side - 0.11), abs(side - 0.40)) - 0.008) + cover(side - 0.10);
		color = mix(lens * 0.35, vec3(0.02), min(rib, 1.0));
		glow = lens * (1.0 - min(rib, 1.0)) * (0.15 + 3.4 * level) * mix(0.6, 1.0, night);
		rough = 0.18;
	} else if (part < 0.3) {
		// The box on the roof of a taxi.
		vec2 uv = vec2(mark.z * (n.z > 0.0 ? 1.0 : -1.0), mark.y);
		float letters = 0.0;
		if (abs(n.z) > 0.5) {
			vec2 place = vec2(-uv.x, uv.y) * vec2(0.17, 0.42) + 0.5;
			letters = texture(signs, vec2(place.x, (7.0 + 1.0 - place.y) / 8.0)).r;
		}
		color = mix(vec3(0.75, 0.74, 0.68), vec3(0.03), letters);
		glow = color * vec3(1.0, 0.9, 0.68) * 1.5 * night * lamps.x;
		rough = 0.5;
	} else if (part < 0.5) {
		color = vec3(0.012);
		rough = 0.8;
	} else if (part < 0.8) {
		// A mirror: the shell and the glass facing back.
		float pane = smoothstep(0.85, 0.95, n.z);
		bool black = bus || style == PATROL || chance > 0.45;
		color = mix(black ? vec3(0.02) : paint, vec3(0.5), pane);
		rough = mix(black ? 0.6 : 0.2, 0.05, pane);
		metal = pane;
	} else {
		bool cap = part < 0.95;
		// Wheel arches: cut out of the sides, with a dark lip around them.
		float to_wheel = min(length(at.yz - vec2(arch.x, ends.z).xy * vec2(1.0, 1.0)), length(at.yz - vec2(arch.x, ends.w)));
		if (!cap && side > half_width * 0.7 && to_wheel < arch.y) {
			discard;
		}
		float is_side = smoothstep(0.35, 0.5, abs(n.x));
		float ahead = smoothstep(0.25, 0.5, -n.z) * step(at.z, ends.x + 0.6);
		float behind = smoothstep(0.25, 0.5, n.z) * step(ends.y - 0.6, at.z);
		if (cap) {
			is_side = 0.0;
			ahead = at.z < 0.0 ? 1.0 : 0.0;
			behind = 1.0 - ahead;
		}
		vec3 plastic = vec3(0.022);
		if (style == PATROL) {
			color = patrol_paint(at, n, stencil);
		}
		// Metallic or plain, waxed or left out in the sun.
		float metallic = step(0.35, luck) * step(max(paint.r, max(paint.g, paint.b)), 0.5) * (bus || style == PATROL || style == -1 ? 0.0 : 1.0);
		metal = 0.45 * metallic;
		rough = mix(0.16, 0.42, chance * chance) + 0.08 * metallic;
		// The shoulder pressed into the sheet, under the glass.
		if (!bus) {
			bend.x += is_side * lean(mark.y + 0.115, 0.016) * 0.35 * step(mark.x, 0.0);
			bend.x -= is_side * lean(at.y - 0.36, 0.03) * 0.12;
		}
		// Older ones have bare bumpers, a sill and a strip along the doors.
		// The patrol is the newest thing on the street, and a minivan.
		bool minivan = style == PATROL;
		float bare = minivan ? 0.0 : step(0.45, chance);
		float low = bus ? 0.62 : mix(0.30, 0.508, bare * max(ahead, behind));
		float trim = cover(at.y - low);
		if (!bus) {
			float strip = bare * is_side * cover(abs(at.z) - (-ends.x - 0.25));
			trim = max(trim, strip * cover(abs(at.y - 0.565) - 0.028));
			bend.x += strip * lean(at.y - 0.565, 0.03) * 0.5;
			// The gap over the bumper.
			color *= 1.0 - 0.75 * max(ahead, behind) * hair(abs(at.y - 0.511), 0.004);
		}
		float seams = 0.0;
		float windows = 0.0;
		vec3 behind_glass = vec3(0.0);

		if (bus) {
			// White above, the colour of the area below and sweeping up behind.
			float sweep = at.y - 1.18 - 1.9 * smoothstep(2.0, 5.6, at.z);
			color = mix(vec3(0.6, 0.6, 0.58), paint, cover(sweep));
			color = mix(color, vec3(0.6), is_side * cover(abs(sweep + 0.12) - 0.02));
			float pane = abs(mod(at.z + 5.3, 1.38) - 0.69) - 0.65;
			float row = max(pane, abs(at.y - 1.93) - 0.5);
			row = max(row, abs(at.z - 0.15) - 5.45);
			windows = is_side * cover(row);
			// Two doors on the side of the kerb.
			if (at.x > 0.0) {
				float where = min(abs(at.z + 4.55), abs(at.z - 0.55));
				float door = max(where - 0.56, abs(at.y - 1.42) - 1.02);
				float leaf = max(abs(abs(where) - 0.28) - 0.25, abs(at.y - 1.42) - 0.95);
				windows = mix(windows, is_side * cover(leaf), cover(door));
				color = mix(color, plastic, is_side * cover(door));
			}
			behind_glass = aboard(at.zy);
			float screen = cap ? cover(slab(vec2(at.x, at.y - 1.8), vec2(1.03, 0.68), 0.1)) : 0.0;
			if (at.z < 0.0 && screen > 0.0) {
				windows = max(windows, screen);
				// The driver sits on the left, in the dark.
				float driver = min(length((at.xy - vec2(-0.62, 1.72)) / vec2(0.8, 1.0)) - 0.13, slab(at.xy - vec2(-0.62, 1.36), vec2(0.26, 0.24), 0.1));
				behind_glass = vec3(1.0, 0.94, 0.82) * 0.34 * (1.0 - 0.9 * cover(driver));
			} else if (cap) {
				float back = cover(slab(vec2(at.x, at.y - 1.95), vec2(0.86, 0.38), 0.08));
				windows = max(windows, back);
				behind_glass = vec3(1.0, 0.94, 0.82) * 0.5;
			}
			// Where it goes, in amber.
			float board = (cap && at.z < 0.0) ? cover(slab(vec2(at.x, at.y - 2.72), vec2(0.86, 0.13), 0.02)) : 0.0;
			if (board > 0.0) {
				vec2 uv = vec2(-at.x / 1.66 + 0.5, 0.5 - (at.y - 2.72) / 0.25);
				float row_at = floor(chance * 7.0);
				float letters = texture(signs, vec2(uv.x, (row_at + clamp(uv.y, 0.02, 0.98)) / 8.0)).r;
				color = mix(color, vec3(0.008), board);
				glow += vec3(1.0, 0.46, 0.05) * letters * board * mix(1.2, 3.2, night);
				windows *= 1.0 - board;
			}
		} else {
			float g = mark.y;
			float tall = mark.z;
			// Side glass, inside a frame of the same width all around.
			float d = max(0.035 - g, g - (tall - 0.075));
			d = max(d, max(posts.z - at.z, at.z - posts.w));
			d = max(d, 0.035 - abs(at.z - posts.x));
			d = max(d, 0.04 - abs(at.z - posts.y));
			float beside = (!cap && mark.x > 0.02 && mark.x < 1.04) ? 1.0 : 0.0;
			windows = beside * cover(d);
			float rubber = beside * cover(d - 0.022);
			// Windscreen and rear glass.
			float across = side - half_width * (style == 2 ? 0.78 : 0.655);
			if (mark.x > 1.0 || cap) {
				bool front = at.z < 0.5 * (cabin.y + cabin.z);
				vec2 high = front ? glass.xy : glass.zw;
				float slope = front ? max(cabin.x - at.z, at.z - cabin.y - 0.03) : max(cabin.z - 0.03 - at.z, at.z - cabin.w - 0.02);
				float pane = max(max(high.x - at.y, at.y - high.y), max(across, slope));
				windows = max(windows, cover(pane));
				rubber = max(rubber, cover(pane - 0.02));
				if (front && style != 2) {
					// Wipers at rest.
					float reach = at.x + (at.x < 0.02 ? 0.52 : -0.06);
					float arm = abs(at.y - high.x - 0.012 - 0.085 * reach) - 0.005;
					float wiper = cover(max(arm, abs(reach - 0.25) - 0.25));
					windows *= 1.0 - wiper;
					rubber = max(rubber, min(wiper * 8.0, 1.0));
				}
			}
			color = mix(color, plastic, rubber);
			// Bed of the pickup, seen from above.
			if (style == 3 && !cap && mark.x > 0.0 && at.z > 0.84) {
				float bed = slab(vec2(at.x, at.z - 1.52), vec2(half_width - 0.09, 0.64), 0.03);
				color = mix(color, vec3(0.018) + 0.02 * step(0.5, fract(at.x * 7.0)), cover(bed));
			}
			// Doors, bonnet and boot.
			float body_side = is_side * step(0.24, at.y) * step(mark.x, 0.0);
			float door = min(abs(at.z - posts.z + 0.02), abs(at.z - posts.x));
			if (style != 3 && style != 2) {
				door = min(door, abs(at.z - posts.y + 0.05 + 0.25 * smoothstep(0.75, 0.3, at.y)));
			}
			seams = body_side * hair(door, 0.004);
			float first = at.z - posts.z + 0.02;
			float second = at.z - posts.x;
			bend.y -= body_side * lean(abs(first) < abs(second) ? first : second, 0.009) * 0.5;
			float grip = at.y - (minivan ? 0.94 : 0.80);
			float handle = min(slab(vec2(at.z - posts.x + 0.16, grip), vec2(0.075, 0.016), 0.01), slab(vec2(at.z - posts.y + 0.22, grip), vec2(0.075, 0.016), 0.01));
			// A dark cup with the handle over it.
			color *= 1.0 - 0.6 * body_side * cover(handle - 0.012);
			trim = max(trim, body_side * cover(handle) * bare);
			// Where the petrol goes in.
			if (style != PATROL && style != 2) {
				float flap = abs(slab(vec2(at.z - ends.w + 0.02, mark.y + 0.17), vec2(0.075, 0.07), 0.02));
				seams = max(seams, body_side * hair(flap, 0.003) * step(0.0, at.x) * step(arch.y + 0.02, to_wheel));
			}
			float lid = abs(at.y - (at.z < 0.0 ? (minivan ? 0.935 : 0.63) : 0.60));
			seams = max(seams, max(ahead, behind) * hair(lid, 0.004) * step(side, half_width * 0.84));
			seams = max(seams, step(1.0, mark.x) * hair(abs(side - half_width * 0.78), 0.004) * step(at.z, cabin.x) * step(ends.x + 0.1, at.z));
		}
		color = mix(color, plastic, trim);
		rough = mix(rough, 0.72, trim);
		color *= 1.0 - 0.8 * seams;
		color = mix(color, vec3(0.014), is_side * cover(to_wheel - arch.y - 0.02 * bare - 0.002));
		open_air = mix(0.35, 1.0, smoothstep(0.16, 0.5, at.y)) * (1.0 - 0.5 * is_side * smoothstep(0.07, 0.0, to_wheel - arch.y));

		// Grille, plate and lamps.
		vec2 face = vec2(side, at.y);
		if (!cap && at.z < ends.x + 0.45 || cap && at.z < 0.0) {
			float grille = slab(vec2(at.x, at.y - head.y), vec2(head.x - head.z - 0.03, head.w * 0.85), 0.012);
			if (!bus && style != 2) {
				// Bars, a mesh or one thin slot, with a badge in the middle.
				float bars = smoothstep(0.2, 0.5, abs(fract(at.y * 42.0) - 0.5));
				if (luck < 0.35) {
					bars = max(bars, smoothstep(0.3, 0.5, abs(fract(at.x * 26.0) - 0.5)));
				} else if (luck > 0.75) {
					grille = max(grille, abs(at.y - head.y) - head.w * 0.45);
				}
				float name_at = head.y;
				float air_at = 0.325;
				float fog_at = 0.33;
				if (minivan) {
					// Two mouths rimmed in chrome, with the badge between them.
					float narrow = mix(0.22, 0.44, smoothstep(0.55, 0.74, at.y));
					grille = min(slab(vec2(at.x, at.y - 0.862), vec2(0.45, 0.036), 0.034), max(side - narrow, abs(at.y - 0.66) - 0.095));
					bars = smoothstep(0.2, 0.5, abs(fract(at.y * 34.0) - 0.5));
					float chrome = cover(abs(grille - 0.010) - 0.008);
					color = mix(color, vec3(0.6), chrome);
					metal = mix(metal, 0.9, chrome);
					rough = mix(rough, 0.2, chrome);
					name_at = 0.79;
					air_at = 0.35;
					fog_at = 0.52;
				}
				float hole = cover(grille);
				color = mix(color, vec3(0.01) + vec3(0.05) * bars, hole);
				rough = mix(rough, 0.5, hole);
				metal *= 1.0 - hole;
				float ring = abs(length(vec2(at.x, at.y - name_at) / vec2(1.35, 1.0)) - 0.03) - 0.006;
				float badge = cover(ring);
				color = mix(color, vec3(0.55), badge);
				metal = mix(metal, 0.9, badge);
				rough = mix(rough, 0.2, badge);
				// Air for the radiator, low in the bumper.
				float mouth = cover(slab(vec2(at.x, at.y - air_at), vec2(half_width * 0.52, 0.032), 0.02));
				color = mix(color, vec3(0.006), mouth);
				float fog = cover(slab(vec2(side - half_width * 0.68, at.y - fog_at), vec2(0.06, 0.032), 0.015)) * step(0.6, luck);
				color = mix(color, vec3(0.3), fog);
				rough = mix(rough, 0.12, fog);
			}
			// Swept up along the fender.
			face.y -= minivan ? 0.30 * (face.x - head.x) : 0.0;
			float lens = slab(face - head.xy, head.zw, style == 2 || minivan ? head.w * 0.9 : 0.02);
			float on = cover(lens);
			float core = exp(-dot((face - head.xy) / head.zw, (face - head.xy) / head.zw) * 1.6);
			// A bowl of mirror behind the glass, ribbed on the older ones.
			vec2 in_lamp = (face - head.xy) / head.w;
			float bowl = length(vec2(abs(in_lamp.x) - (head.z > head.w * 1.8 ? head.z / head.w * 0.5 : 0.0), in_lamp.y));
			float shine = mix(0.12, 0.62, smoothstep(1.05, 0.75, bowl)) * (0.45 + 0.55 * smoothstep(0.15, 0.6, bowl));
			shine += 0.7 * smoothstep(0.24, 0.14, bowl);
			shine *= 1.0 - 0.35 * bare * step(0.5, fract(face.x * 95.0));
			color = mix(color, vec3(0.008), cover(lens - 0.007));
			color = mix(color, vec3(0.92, 0.96, 1.0) * shine, on);
			rough = mix(rough, 0.08, on);
			metal = mix(metal, 0.55, on);
			broken = max(on, 0.0) * (1.0 - (at.x < 0.0 ? alive.x : alive.y));
			// Bright from ahead, dim from beside: the beam points forward.
			broken = max(on, 0.0) * (1.0 - (at.x < 0.0 ? alive.x : alive.y));
			glow += vec3(1.0, 0.86, 0.66) * on * lamps.x * (at.x < 0.0 ? alive.x : alive.y) * (0.35 + core * mix(1.0, 13.0, facing * facing * facing)) * mix(0.5, 1.0, night);
			float amber = cover(slab(face - vec2(head.x + head.z + 0.05, head.y), vec2(0.036, head.w), 0.015));
			color = mix(color, vec3(0.5, 0.16, 0.01), amber);
			glow += vec3(1.0, 0.32, 0.02) * amber * 4.0 * (at.x > 0.0 ? lamps.z * alive.y : lamps.w * alive.x);
			vec2 on_plate = vec2(-at.x, at.y - (bus ? 0.55 : (minivan ? 0.46 : 0.43)));
			float plate = cover(slab(on_plate, vec2(0.2, 0.062), 0.008));
			color = mix(color, plate_color(on_plate), plate);
			rough = mix(rough, 0.5, plate);
			metal *= 1.0 - plate;
		} else if (!cap && at.z > ends.y - 0.4 || cap) {
			float lens = cover(slab(face - tail.xy, tail.zw, 0.02));
			vec2 q = (face - tail.xy) / tail.zw;
			// Red, with the turn signal and the white of reverse in one end.
			float strip = tail.z > tail.w ? -q.x : -q.y;
			float third = minivan ? step(abs(q.y + 0.1), 0.24) : step(0.38, strip);
			float outer = step(0.0, tail.z > tail.w ? q.y : q.x);
			vec3 red = vec3(0.5, 0.012, 0.008);
			vec3 tint = mix(red, mix(vec3(0.5), vec3(0.5, 0.16, 0.01), outer), third);
			// Ribs in the plastic and the round of a bulb behind each part.
			float ribs = 0.75 + 0.25 * smoothstep(0.1, 0.4, abs(fract(at.y * 60.0) - 0.5));
			float bulb = 0.55 + 0.6 * exp(-dot(q - vec2(0.0, -0.1), q - vec2(0.0, -0.1)) * 2.2);
			color = mix(color, vec3(0.008), cover(slab(face - tail.xy, tail.zw + 0.007, 0.024)));
			color = mix(color, tint * ribs * bulb * 0.62, lens);
			rough = mix(rough, 0.1, lens);
			metal *= 1.0 - lens;
			float works = at.x < 0.0 ? alive.z : alive.w;
			broken = lens * (1.0 - works);
			glow += vec3(1.0, 0.03, 0.012) * lens * (1.0 - third) * (0.55 * lamps.x * night + 4.6 * lamps.y) * works;
			glow += vec3(1.0, 0.32, 0.02) * lens * third * outer * 4.0 * (at.x > 0.0 ? lamps.z : lamps.w) * works;
			float high = cover(slab(vec2(at.x, at.y - glass.z - 0.03), vec2(0.13, 0.012), 0.004));
			glow += vec3(1.0, 0.03, 0.012) * high * 4.0 * lamps.y * step(chance, 0.6) * (bus ? 0.0 : 1.0);
			vec2 on_plate = vec2(at.x, at.y - (bus ? 0.8 : (style == 3 || minivan ? 0.43 : 0.70)));
			float plate = cover(slab(on_plate, vec2(0.2, 0.062), 0.008));
			// Set into the lid.
			if (!bus && style != 3 && !minivan) {
				color *= 1.0 - 0.45 * cover(slab(on_plate, vec2(0.27, 0.085), 0.02));
			}
			color = mix(color, plate_color(on_plate), plate);
			rough = mix(rough, 0.5, plate);
			metal *= 1.0 - plate;
			// The exhaust, under the bumper on one side.
			if (!bus) {
				float pipe = length(vec2(at.x - half_width * 0.55, at.y - 0.27)) - 0.026;
				color = mix(color, vec3(0.25), cover(pipe));
				color = mix(color, vec3(0.004), cover(pipe + 0.008));
			}
			glow += vec3(1.0, 0.9, 0.75) * plate * 0.06 * lamps.x * night;
		}
		vec3 pane_color = vec3(0.008, 0.010, 0.012);
		color = mix(color, pane_color, windows);
		rough = mix(rough, 0.04, windows);
		metal *= 1.0 - windows;
		bend *= 1.0 - windows;
		glow = mix(glow, behind_glass * (bus ? 0.62 : 0.0) * mix(0.12, 1.0, night), windows);
		// By day one sees through; dark film is the fashion.
		float clear = smoothstep(30.0, 20.0, away);
		if (!bus && windows > 0.0 && clear > 0.0) {
			float film = mark.x > 1.0 && at.z < 0.5 * (cabin.y + cabin.z) ? 0.8 : (luck < 0.4 ? 0.7 : (luck < 0.75 ? 0.4 : 0.14));
			vec3 inside = cabin_view(at, normalize(at - eye));
			glow += inside * film * windows * clear * mix(0.62, 0.02, night);
		}
		// Road dirt climbs up the sides.
		float dirt = (1.0 - smoothstep(0.2, 0.75, at.y)) * (0.25 + 0.45 * chance) * (1.0 - windows);
		color = mix(color, vec3(0.045, 0.04, 0.034), dirt * 0.7);
		rough = mix(rough, 0.75, dirt * (1.0 - 0.6 * wet));
		color = mix(color, vec3(0.02), broken * 0.85);
		rough = mix(rough, 0.7, broken);
		if (hurt > 0.02) {
			// Paint scraped off in streaks along the car, more on the edges.
			vec2 grain = (side > half_width * 0.6 && !cap ? at.zy : at.xy) + chance * 9.0;
			float gone = scraped(grain) * (1.0 - windows) * (1.0 - trim);
			color = mix(color, vec3(0.2, 0.195, 0.19), gone * 0.65);
			rough = mix(rough, 0.45, gone);
			metal = mix(metal, 0.5, gone);
			color *= 1.0 - 0.35 * hurt * (1.0 - windows);
			// Folded sheet has flat faces.
			vec3 facet = normalize(cross(dFdx(VERTEX), dFdy(VERTEX)));
			facet *= dot(facet, VIEW) < 0.0 ? -1.0 : 1.0;
			NORMAL = normalize(mix(NORMAL, facet, min(hurt * 1.6, 0.9) * (1.0 - windows)));
		}
		// The windscreen crazes when the nose is gone, side glass with its door.
		float hit = max(hurt, at.z < 0.5 * (cabin.y + cabin.z) && mark.x > 1.0 ? nose * 0.9 : 0.0);
		if (!bus && windows > 0.0 && hit > 0.35) {
			vec2 crazed = craze(mark.x > 1.0 || cap ? at.xy : at.zy, hit) * windows;
			color = mix(color, vec3(0.34, 0.37, 0.39), crazed.x * 0.5 + 0.06 * crazed.y);
			rough = mix(rough, 0.5, crazed.x);
		}
	}
	if (bend != vec2(0.0)) {
		// Too thin to show from far apart.
		float crisp = smoothstep(45.0, 15.0, away);
		NORMAL = normalize(NORMAL + (up * bend.x + rearward * bend.y) * crisp);
	}
	AO = open_air;
	AO_LIGHT_AFFECT = 0.25;
	ALBEDO = color;
	ROUGHNESS = rough;
	METALLIC = metal;
	EMISSION = glow;
}
