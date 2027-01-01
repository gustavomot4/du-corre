// What is seen through the front of a shop: a ray into a box with things in it. The
// rooms have the numbers of dc_world::shops::Room, and each trade in
// game/data/shops.toml says which one it uses. Everything is told at a glance from
// a car: the colour of the goods, what hangs, what stands in the middle.
const int GOODS = 0;
const int EATERY = 1;
const int MIRRORS = 2;
const int DESK = 3;
const int BOOKS = 4;
const int NICHES = 5;
const int WASHERS = 6;
const int PICTURES = 7;
const int BAKERY = 8;
const int PIZZA = 9;
const int MARKET = 10;
const int GREENGROCER = 11;
const int BUTCHER = 12;
const int PHARMACY = 13;
const int CHURCH_HALL = 14;
const int WORKSHOP = 15;
const int SOUND = 16;
const int LANTERNS = 17;
const int CLOTHES = 18;
const int CHAIN = 19;
const int BAR = 20;
const int CURTAIN = 21;

/// How far into the room its counter stands, 0 for none, and how tall it is.
float shop_rooms_counter_at(int i) {
	float found = 0.0;
	found = i == 1 ? 3.5 : found;
	found = i == 2 ? 0.0 : found;
	found = i == 3 ? 2.6 : found;
	found = i == 4 ? 0.0 : found;
	found = i == 5 ? 2.7 : found;
	found = i == 6 ? 0.0 : found;
	found = i == 7 ? 0.0 : found;
	found = i == 8 ? 2.4 : found;
	found = i == 9 ? 3.6 : found;
	found = i == 10 ? 1.7 : found;
	found = i == 11 ? 1.0 : found;
	found = i == 12 ? 2.1 : found;
	found = i == 13 ? 2.9 : found;
	found = i == 14 ? 0.0 : found;
	found = i == 15 ? 0.0 : found;
	found = i == 16 ? 2.8 : found;
	found = i == 17 ? 3.4 : found;
	found = i == 18 ? 0.0 : found;
	found = i == 19 ? 2.9 : found;
	found = i == 20 ? 0.0 : found;
	found = i == 21 ? 0.0 : found;
	return found;
}
float shop_rooms_counter_up(int i) {
	float found = 0.0;
	found = i == 1 ? 1.05 : found;
	found = i == 2 ? 0.0 : found;
	found = i == 3 ? 1.05 : found;
	found = i == 4 ? 0.0 : found;
	found = i == 5 ? 1.0 : found;
	found = i == 6 ? 0.0 : found;
	found = i == 7 ? 0.0 : found;
	found = i == 8 ? 1.25 : found;
	found = i == 9 ? 1.05 : found;
	found = i == 10 ? 1.45 : found;
	found = i == 11 ? 0.95 : found;
	found = i == 12 ? 1.25 : found;
	found = i == 13 ? 1.1 : found;
	found = i == 14 ? 0.0 : found;
	found = i == 15 ? 0.0 : found;
	found = i == 16 ? 1.0 : found;
	found = i == 17 ? 1.05 : found;
	found = i == 18 ? 0.0 : found;
	found = i == 19 ? 1.1 : found;
	found = i == 20 ? 0.0 : found;
	found = i == 21 ? 0.0 : found;
	return found;
}

vec3 neon_tone_tubes(int i) {
	vec3 found = vec3(1.0, 0.06, 0.42);
	found = i == 1 ? vec3(0.05, 0.75, 1.0) : found;
	found = i == 2 ? vec3(1.0, 0.42, 0.04) : found;
	found = i == 3 ? vec3(0.55, 0.12, 1.0) : found;
	found = i == 4 ? vec3(1.0, 0.05, 0.05) : found;
	found = i == 5 ? vec3(0.10, 1.0, 0.35) : found;
	return found;
}

// The colours of neon tubes.
vec3 neon_tone(float luck) {
	return neon_tone_tubes(int(luck * 5.99));
}

// A picture on its own: a plain ground with two or three shapes over it.
vec3 picture(vec2 q, float luck) {
	vec3 ground = 0.20 + 0.15 * cos(6.283 * (luck * 5.3 + vec3(0.0, 0.07, 0.16)));
	vec3 other = 0.22 + 0.17 * cos(6.283 * (luck * 9.1 + 0.4 + vec3(0.0, 0.18, 0.40)));
	vec2 middle = vec2(0.3 + 0.4 * fract(luck * 17.0), 0.35 + 0.3 * fract(luck * 29.0));
	float shape = step(length((q - middle) * vec2(1.0, 1.3)), 0.18 + 0.14 * fract(luck * 41.0));
	shape = max(shape, step(q.y, 0.2 + 0.25 * fract(luck * 53.0)) * 0.7);
	return mix(ground, other, shape) * (0.75 + 0.5 * noise(q * 9.0 + luck * 70.0));
}

// Strong colours of packs, cloth and paper.
vec3 pack_tone(float t) {
	return 0.36 + 0.30 * cos(6.283 * (t + vec3(0.0, 0.33, 0.67)));
}

// Distance to someone standing, `q` from the top of the shoulders: head, neck,
// shoulders that fall away, and the rest straight down. Negative inside.
float person(vec2 q) {
	float head = length(q * vec2(1.15, 0.9)) - 0.10;
	float wide = 0.05 + 0.16 * smoothstep(-0.13, -0.30, q.y) - 0.03 * smoothstep(-0.45, -0.75, q.y);
	return min(head, max(abs(q.x) - wide, q.y + 0.08));
}

// Rows of things on boards, each `item` metres, `full` of 1.
vec4 rows(vec2 q, vec2 item, float full, float luck) {
	vec2 at_item = q / item;
	vec2 id = floor(at_item);
	float tone = hash(id + luck * 13.0);
	float tall = full * (0.6 + 0.4 * hash(id + 3.0));
	float there = step(0.10, fract(at_item.x)) * step(fract(at_item.y), tall) * step(0.08, fract(at_item.y));
	return vec4(tone, hash(id + luck * 29.0), there, step(fract(at_item.y), 0.08));
}

// Goods behind the glass of a counter, or lying on it.
vec3 on_counter(int room, vec2 h, float up, float luck, vec3 board, vec3 ink) {
	float glassy = step(0.42, h.y) * step(h.y, up - 0.10);
	vec3 front = vec3(0.34, 0.20, 0.10);
	vec3 thing = front;
	if (room == BAKERY) {
		// Loaves, cream and chocolate under warm light.
		vec2 cell = h / vec2(0.20, 0.27);
		float t = hash(floor(cell) + luck);
		vec2 m = fract(cell) - vec2(0.5, 0.35);
		vec3 bread = mix(vec3(0.78, 0.42, 0.13), mix(vec3(0.90, 0.74, 0.50), vec3(0.24, 0.09, 0.04), step(0.75, t)), step(0.5, t));
		thing = mix(vec3(0.50, 0.38, 0.22), bread * 1.5, step(length(m * vec2(1.0, 1.4)), 0.40));
		front = vec3(0.42, 0.24, 0.12);
	} else if (room == BUTCHER) {
		vec2 cell = h / vec2(0.30, 0.36);
		vec2 m = fract(cell) - 0.45;
		float fat = step(0.55, noise(h * vec2(14.0, 26.0) + luck * 9.0));
		thing = mix(vec3(0.80, 0.80, 0.78), mix(vec3(0.62, 0.05, 0.05), vec3(0.85, 0.45, 0.38), fat), step(length(m * vec2(1.0, 1.3)), 0.40));
		front = vec3(0.75, 0.75, 0.74);
	} else if (room == GREENGROCER) {
		// Crates of one fruit each, tilted to the street, heaped.
		float crate = floor(h.x / 0.62 + luck * 3.0) + floor(h.y / 0.48) * 7.0;
		float kind = hash(vec2(crate, luck * 17.0));
		vec3 fruit = kind < 0.2 ? vec3(0.95, 0.36, 0.02) : (kind < 0.4 ? vec3(0.75, 0.04, 0.03) : (kind < 0.6 ? vec3(0.20, 0.42, 0.05) : (kind < 0.8 ? vec3(0.92, 0.66, 0.05) : vec3(0.36, 0.06, 0.24))));
		vec2 ball = fract(h / 0.085 + vec2(0.5 * mod(floor(h.y / 0.085), 2.0), 0.0)) - 0.5;
		vec3 heap = fruit * (0.55 + 0.75 * (1.0 - smoothstep(0.1, 0.55, length(ball - vec2(-0.1, 0.1)))));
		float edge = max(step(fract(h.x / 0.62 + luck * 3.0), 0.07), step(fract(h.y / 0.48), 0.20));
		return mix(heap, vec3(0.36, 0.23, 0.11), edge);
	} else if (room == MARKET) {
		vec4 r = rows(h, vec2(0.13, 0.33), 0.85, luck);
		return mix(vec3(0.62, 0.62, 0.60), pack_tone(r.x + floor(h.x / 0.8) * 0.21) * (0.7 + 0.6 * r.y), r.z);
	} else if (room == PHARMACY) {
		front = vec3(0.82);
		thing = mix(vec3(0.8), pack_tone(hash(floor(h / vec2(0.12, 0.2)))), step(0.35, fract(h.y / 0.2)));
	} else if (room == NICHES) {
		front = vec3(0.24, 0.25, 0.27);
		vec2 m = fract(h / vec2(0.24, 0.30)) - 0.5;
		thing = mix(vec3(0.85, 0.88, 0.95), pack_tone(hash(floor(h / vec2(0.24, 0.30)))) * 0.8, step(length(m), 0.26));
	} else if (room == SOUND) {
		front = vec3(0.03);
		thing = neon_tone(luck) * (0.25 + 0.9 * step(abs(h.y - 0.72), 0.02));
	} else if (room == CHAIN) {
		// The company's colours, with one line of light.
		front = mix(board, ink, step(0.92, h.y) + step(abs(h.y - 0.45), 0.05)) * 0.9;
		glassy = 0.0;
	} else if (room == LANTERNS) {
		front = vec3(0.17, 0.07, 0.03) * (0.7 + 0.5 * step(0.12, fract(h.x / 0.18)));
		glassy = 0.0;
	} else if (room == DESK) {
		glassy = 0.0;
	} else {
		// Pastries of a snack bar.
		thing = mix(vec3(0.72, 0.42, 0.13), vec3(0.50, 0.16, 0.10), hash(floor(h / vec2(0.16, 0.2)))) * 1.2;
		thing *= step(0.1, fract(h.x / 0.9));
		front = mix(board, vec3(0.75, 0.70, 0.55), step(0.5, luck));
	}
	return mix(front * (0.7 + 0.3 * step(up - 0.07, h.y)), thing, glassy);
}

// The colour of a wall, `q` metres along it and up.
vec3 shop_wall(int room, vec2 q, bool far_wall, float wide, float luck, vec3 board, vec3 ink) {
	vec3 plaster = mix(0.36 + 0.13 * cos(6.283 * (luck * 3.7 + vec3(0.0, 0.13, 0.30))), board, 0.18);
	if (room == GOODS || room == MARKET || room == PHARMACY || room == GREENGROCER) {
		vec2 item = room == GOODS ? mix(vec2(0.16, 0.36), vec2(0.34, 0.50), luck) : (room == PHARMACY ? vec2(0.11, 0.24) : vec2(0.14, 0.32));
		vec4 r = rows(q, item, 0.85, luck);
		vec3 thing = pack_tone(r.x * (room == GOODS ? 0.6 : 1.0) + luck) * (0.5 + 0.8 * r.y);
		vec3 back = vec3(0.22, 0.19, 0.16);
		if (room == PHARMACY) {
			// White boxes with a stripe.
			thing = mix(vec3(0.86, 0.88, 0.88), thing, step(0.5, fract(q.y / item.y * 2.0 + r.x)));
			back = vec3(0.70, 0.74, 0.74);
		} else if (room == MARKET && far_wall) {
			// A fridge from side to side.
			thing *= 1.5;
			back = vec3(0.62, 0.74, 0.86);
		}
		vec3 color = mix(back, thing, r.z);
		return mix(color, mix(vec3(0.62), board, 0.6), step(2.05, q.y));
	}
	if (room == BOOKS) {
		vec4 r = rows(q, vec2(0.07, 0.34), 0.95, luck);
		vec3 spine = mix(vec3(0.42, 0.13, 0.08), vec3(0.12, 0.24, 0.34), step(0.4, r.x));
		spine = mix(spine, vec3(0.55, 0.47, 0.32), step(0.7, r.x)) * (0.5 + 0.8 * r.y);
		return mix(mix(vec3(0.24, 0.13, 0.06), spine, r.z), vec3(0.62), step(2.1, q.y));
	}
	if (room == BAKERY) {
		// Loaves on wooden racks.
		vec2 cell = q / vec2(0.26, 0.42);
		vec2 m = fract(cell) - vec2(0.5, 0.32);
		vec3 loaf = mix(vec3(0.72, 0.38, 0.12), vec3(0.55, 0.24, 0.07), hash(floor(cell))) * (1.2 - 1.4 * abs(m.x));
		vec3 rack = mix(vec3(0.30, 0.17, 0.08), loaf, step(length(m * vec2(1.0, 1.5)), 0.42));
		rack = mix(rack, vec3(0.52, 0.34, 0.18), step(fract(cell.y), 0.08));
		return mix(rack, mix(plaster, vec3(0.75, 0.60, 0.40), 0.5), step(2.15, q.y) + step(q.y, 0.8));
	}
	if (room == EATERY || room == CHAIN || room == LANTERNS || room == PIZZA) {
		// Tiles below, the board with the prices over the counter.
		vec2 tile = fract(q / 0.15);
		vec3 tiles = vec3(0.70, 0.68, 0.60);
		if (room == CHAIN) {
			tiles = mix(board, ink, 0.12) + 0.06;
			plaster = mix(board, ink, step(0.5, fract((q.x + q.y) / 1.1)) * 0.22);
		} else if (room == LANTERNS) {
			tiles = vec3(0.20, 0.07, 0.03);
			plaster = vec3(0.34, 0.05, 0.03);
		} else if (room == PIZZA) {
			tiles = vec3(0.40, 0.17, 0.09);
			plaster = vec3(0.46, 0.24, 0.13);
		}
		vec3 color = mix(plaster, tiles * (0.8 + 0.2 * step(0.06, min(tile.x, tile.y))), step(q.y, 1.5));
		if (room == PIZZA && far_wall) {
			// The mouth of the wood oven, and bottles in a row over it.
			vec2 m = (q - vec2(wide * (0.3 + 0.4 * luck), 1.05)) / vec2(0.55, 0.45);
			float mouth = step(max(length(m), -m.y - 0.1), 1.0);
			vec3 fire = vec3(3.2, 1.15, 0.16) * (0.55 + 0.45 * noise(vec2(m.x * 4.0, m.y * 3.0 - TIME * 2.2)));
			color = mix(color, fire * smoothstep(1.1, -0.2, length(m + vec2(0.0, 0.3))), mouth);
		} else if (room == LANTERNS) {
			// Long banners with one stroke each.
			vec2 m = vec2(fract(q.x / 1.1) - 0.5, (q.y - 1.75) / 0.75);
			float cloth = step(abs(m.x), 0.22) * step(abs(m.y), 0.9);
			float stroke = step(0.52, noise(vec2(m.x * 11.0, q.y * 7.0) + floor(q.x / 1.1) * 5.0)) * step(abs(m.x), 0.12);
			color = mix(color, mix(vec3(0.82, 0.76, 0.62), vec3(0.45, 0.02, 0.02), stroke), cloth);
		} else if (far_wall) {
			float lit = room == CHAIN ? 1.0 : 0.0;
			float sheet = step(1.85, q.y) * step(q.y, 2.75) * step(0.06, fract(q.x / 1.25));
			float words = step(0.45, fract(q.y / 0.13)) * step(hash(floor(vec2(q.x / 0.09, q.y / 0.13))), 0.62) * step(0.16, fract(q.x / 1.25));
			vec3 menu = mix(vec3(0.04, 0.05, 0.045), vec3(0.85, 0.80, 0.62), words);
			if (lit > 0.5) {
				// Photographs of food, much bigger than what comes.
				vec2 m = vec2(fract(q.x / 1.25) - 0.36, (q.y - 2.3) / 1.25);
				vec3 food = mix(vec3(0.95, 0.52, 0.12), vec3(0.55, 0.10, 0.04), step(abs(m.y), 0.05));
				menu = mix(mix(vec3(1.25, 1.2, 1.05), ink * 1.4, 0.35), food * 1.3, step(length(m * vec2(1.0, 1.25)), 0.25));
				menu *= 1.0 - 0.7 * words * step(0.68, fract(q.x / 1.25));
			}
			color = mix(color, menu, sheet);
		}
		return color;
	}
	if (room == MIRRORS) {
		vec2 m = vec2(fract(q.x / 1.2) - 0.5, q.y - 1.5) * vec2(1.2, 1.0);
		float out_of = max(abs(m.x) - 0.40, abs(m.y) - 0.62);
		float bulbs = exp(-pow(out_of - 0.05, 2.0) * 900.0);
		vec3 color = mix(mix(plaster, board, 0.35) * 0.9, vec3(0.30, 0.36, 0.40) + 0.25 * smoothstep(-0.6, 0.6, m.y + m.x), step(out_of, 0.0));
		color += vec3(1.2, 1.0, 0.7) * bulbs * (0.4 + 0.6 * step(0.5, fract((q.x + q.y) / 0.16)));
		return mix(color, vec3(0.05), step(q.y, 0.82) * step(0.72, q.y));
	}
	if (room == DESK) {
		// A panel with keys, slips and notices behind whoever serves.
		vec2 cell = q / vec2(0.21, 0.17);
		float slip = step(0.2, fract(cell.x)) * step(0.25, fract(cell.y)) * step(0.35, hash(floor(cell) + luck * 9.0));
		float panel = step(1.15, q.y) * step(q.y, 2.25) * (far_wall ? 1.0 : 0.0);
		return mix(plaster, mix(vec3(0.16, 0.10, 0.06), vec3(0.66, 0.60, 0.42), slip), panel);
	}
	if (room == NICHES) {
		vec2 cell = q / vec2(0.62, 0.55);
		vec2 m = fract(cell) - 0.5;
		float open = step(max(abs(m.x), abs(m.y)), 0.42) * step(0.55, q.y) * step(q.y, 2.2);
		float tone = hash(floor(cell) + luck * 13.0);
		float shape = step(length((m + vec2(0.0, 0.18)) * vec2(1.0, 1.7 + tone)), 0.26);
		return mix(mix(plaster, board, 0.4) * 0.8, mix(vec3(0.80, 0.72, 0.56) * (1.0 - 0.5 * abs(m.y - 0.4)), pack_tone(tone), shape), open);
	}
	if (room == WASHERS) {
		vec2 m = vec2(fract(q.x / 0.72) - 0.5, fract(q.y / 0.95) - 0.5) * vec2(0.72, 0.95);
		float drum = length(m);
		vec3 color = vec3(0.68, 0.70, 0.72) * step(abs(m.x), 0.34) * step(abs(m.y), 0.45);
		color = mix(color, vec3(0.30), step(drum, 0.25));
		// Someone's clothes go round.
		float turn = atan(m.y, m.x) + TIME * 2.5 + floor(q.x / 0.72);
		color = mix(color, pack_tone(floor(turn / 1.3) * 0.37) * 0.35, step(drum, 0.20));
		return mix(color, plaster, step(1.9, q.y));
	}
	if (room == BUTCHER) {
		// White tile with sides of beef on hooks.
		vec2 tile = fract(q / 0.15);
		vec3 color = vec3(0.78, 0.80, 0.80) * (0.85 + 0.15 * step(0.06, min(tile.x, tile.y)));
		vec2 m = vec2(fract(q.x / 0.7) - 0.5, (q.y - 1.65) / 0.85) * vec2(0.7, 1.0);
		float side = step(length(m * vec2(4.2, 1.35)), 0.72) * step(0.3, hash(vec2(floor(q.x / 0.7), luck)));
		vec3 beef = mix(vec3(0.52, 0.05, 0.04), vec3(0.82, 0.62, 0.52), step(0.5, noise(vec2(q.x * 16.0, q.y * 5.0))));
		color = mix(color, beef, side * (far_wall ? 1.0 : 0.0));
		return mix(color, vec3(0.30), step(abs(q.y - 2.42), 0.02));
	}
	if (room == CHURCH_HALL) {
		// Cloth from side to side and a plain cross with a light behind it.
		vec3 cloth = mix(vec3(0.16, 0.05, 0.30), vec3(0.05, 0.12, 0.34), step(0.5, luck));
		cloth *= 0.75 + 0.35 * sin(q.x * 14.0);
		if (!far_wall) {
			return vec3(0.68, 0.67, 0.62);
		}
		vec2 m = q - vec2(wide * 0.5, 1.95);
		float arms = min(max(abs(m.x) - 0.05, abs(m.y) - 0.55), max(abs(m.x) - 0.30, abs(m.y - 0.18) - 0.05));
		vec3 color = cloth + vec3(1.0, 0.78, 0.45) * 0.8 * exp(-max(arms, 0.0) * 7.0);
		color = mix(color, vec3(0.30, 0.17, 0.08), step(arms, 0.0));
		// Loudspeakers bigger than the hall needs.
		vec2 box_at = vec2(abs(q.x - wide * 0.5) - wide * 0.5 + 0.45, q.y - 0.9);
		float speaker = step(max(abs(box_at.x) - 0.32, abs(box_at.y) - 0.85), 0.0);
		return mix(color, vec3(0.02) + 0.10 * step(length(vec2(box_at.x, fract(q.y / 0.55) * 0.55 - 0.28)), 0.2), speaker);
	}
	if (room == WORKSHOP) {
		// Tyres piled to the roof on one side, tools on the other.
		if (!far_wall) {
			vec2 m = vec2(fract(q.x / 0.62) - 0.5, fract(q.y / 0.22) - 0.5);
			return vec3(0.035) + 0.05 * step(0.3, abs(m.y)) + 0.03 * step(abs(m.x), 0.42);
		}
		vec2 cell = q / vec2(0.24, 0.42);
		vec2 m = fract(cell) - 0.5;
		float hang = hash(floor(cell) + luck * 5.0);
		float tool = step(abs(m.x), 0.07 + 0.10 * step(0.22, m.y)) * step(abs(m.y), 0.2 + 0.22 * hang);
		vec3 panel = mix(vec3(0.50, 0.36, 0.05), vec3(0.24, 0.26, 0.29), step(0.5, luck));
		vec3 color = mix(panel, mix(vec3(0.03), vec3(0.55, 0.05, 0.03), step(0.6, hang)), tool * step(1.0, q.y));
		return mix(color, vec3(0.45, 0.44, 0.41), step(2.4, q.y));
	}
	if (room == SOUND) {
		// Boxes with cones, ringed with light that beats.
		vec2 cell = q / vec2(0.72, 0.68);
		vec2 m = (fract(cell) - 0.5) * vec2(0.72, 0.68);
		float ring = length(m);
		float beat = 0.55 + 0.45 * pow(0.5 + 0.5 * sin(TIME * 13.0 + luck * 9.0), 4.0);
		vec3 tint = neon_tone(fract(luck * 3.0 + floor(cell.y) * 0.4));
		vec3 color = vec3(0.025) + 0.05 * step(ring, 0.24) * step(0.5, fract(ring / 0.05));
		color += tint * exp(-abs(ring - 0.27) * 60.0) * 1.7 * beat;
		return mix(color, vec3(0.05), step(2.4, q.y));
	}
	if (room == CLOTHES) {
		// Two rails, one over the other, with everything pressed together.
		float rail = step(1.45, q.y);
		float y = rail > 0.5 ? q.y - 1.45 : q.y - 0.35;
		float x = q.x / 0.075;
		float who = hash(vec2(floor(x), rail + luck * 7.0));
		float hangs = step(0.95 - 0.55 * (0.5 + 0.5 * who), y) * step(y, 0.95);
		vec3 cloth = pack_tone(floor(x / 5.0) * 0.23 + who * 0.12 + luck) * (0.6 + 0.6 * fract(x));
		vec3 color = mix(vec3(0.74, 0.70, 0.64), cloth, hangs);
		return mix(color, mix(vec3(0.74, 0.70, 0.64), board, 0.5), step(2.5, q.y));
	}
	// Frames on a clear wall.
	vec2 cell = vec2(q.x / 1.3, (q.y - 1.0) / 1.1);
	vec2 m = (fract(cell) - 0.5) / 0.7 + 0.5;
	float sheet = step(0.0, min(m.x, m.y)) * step(max(m.x, m.y), 1.0) * step(0.0, cell.y) * step(cell.y, 1.0);
	return mix(vec3(0.70), picture(m, fract(luck * 3.0 + floor(cell.x) * 0.37)) * 1.3, sheet);
}

// Seats, clothes, a car up on the lift: what stands between the glass and the
// walls. `h` is where the ray crosses a sheet at `z` metres; a = 1 when it hits.
vec4 standing(int room, vec2 h, float z, int k, float width, float luck, vec3 board) {
	if (h.x < 0.1 || h.x > width - 0.1) {
		return vec4(0.0);
	}
	if (room == EATERY || room == PIZZA || room == LANTERNS || room == CHAIN) {
		float x = (fract(h.x / 1.5 + float(k) * 0.5) - 0.5) * 1.5;
		float table = step(abs(h.y - 0.74), 0.035) * step(abs(x), 0.38) + step(abs(x), 0.03) * step(h.y, 0.74);
		float chair = step(abs(abs(x) - 0.55), 0.025) * step(h.y, 0.9) + step(abs(abs(x) - 0.44), 0.12) * step(abs(h.y - 0.45), 0.025);
		// Red and white cloth in the cantinas.
		vec3 top = room == PIZZA ? mix(vec3(0.75), vec3(0.6, 0.03, 0.02), step(0.5, fract(x / 0.12))) : (room == CHAIN ? vec3(0.8) : vec3(0.55, 0.50, 0.42));
		if (room == PIZZA) {
			table = max(table, step(abs(x), 0.38) * step(0.5, h.y) * step(h.y, 0.76));
		}
		vec3 seat = room == CHAIN ? board : vec3(0.10, 0.05, 0.03);
		return vec4(table > 0.0 ? top : seat, min(table + chair, 1.0));
	}
	if (room == CHURCH_HALL) {
		// White plastic chairs, in rows.
		float x = (fract(h.x / 0.52 + float(k) * 0.3) - 0.5) * 0.52;
		float back = step(abs(x), 0.21) * step(0.42, h.y) * step(h.y, 0.84);
		back *= 1.0 - 0.6 * step(0.5, fract(x / 0.09)) * step(0.55, h.y) * step(h.y, 0.76);
		float legs = step(abs(abs(x) - 0.19), 0.02) * step(h.y, 0.42);
		return vec4(vec3(0.82, 0.82, 0.80) * (0.95 - 0.12 * float(k)), min(back + legs, 1.0));
	}
	if (room == MIRRORS && k == 1) {
		// Chairs that go up and down.
		float x = (fract(h.x / 1.6) - 0.5) * 1.6;
		float seat = step(abs(x), 0.27) * step(0.48, h.y) * step(h.y, 1.18) + step(abs(x), 0.06) * step(h.y, 0.5) + step(abs(x), 0.25) * step(h.y, 0.05);
		return vec4(mix(vec3(0.03), board, 0.45) * (0.6 + 0.4 * h.y), min(seat, 1.0));
	}
	if (room == CLOTHES && k == 0) {
		// Dummies dressed for the window.
		float x = (fract(h.x / 1.15) - 0.5) * 1.15;
		float who = hash(vec2(floor(h.x / 1.15), luck * 11.0));
		float d = person(vec2(x * 1.25, h.y - 1.66));
		vec3 dress = pack_tone(who + luck) * 0.9;
		vec3 color = h.y > 1.50 || h.y < 0.72 - 0.3 * who ? vec3(0.72, 0.64, 0.56) : dress;
		return vec4(color, step(d, 0.0) * step(0.2, who));
	}
	if (room == WORKSHOP && k == 1) {
		// A car on the lift, seen from the side, wheels in the air.
		vec2 c = h - vec2(width * 0.5, 1.45);
		float body = max(abs(c.x) - 1.75, abs(c.y) - 0.24);
		float roof = max(abs(c.x + 0.1) - 1.0 + max(c.y - 0.25, 0.0) * 0.9, abs(c.y - 0.45) - 0.24);
		float wheel = length(vec2(abs(c.x) - 1.12, c.y + 0.24)) - 0.27;
		float posts = max(abs(abs(c.x) - 2.0) - 0.09, h.y - 2.7);
		vec3 paint_tone = pack_tone(luck * 7.0) * 0.8;
		if (wheel < 0.0) {
			return vec4(vec3(0.03) + 0.35 * step(wheel, -0.12), 1.0);
		}
		if (body < 0.0) {
			return vec4(paint_tone * (0.7 + 0.5 * step(0.0, c.y)), 1.0);
		}
		if (roof < 0.0) {
			return vec4(mix(paint_tone, vec3(0.05, 0.06, 0.07), step(roof, -0.05)), 1.0);
		}
		return vec4(vec3(0.62, 0.42, 0.02), step(posts, 0.0));
	}
	return vec4(0.0);
}

// The room behind a shop front, `size` metres, seen along `ray` from the point
// `p` of its open side.
vec3 shop_light(vec3 ray, vec3 out_world, vec3 p, vec3 size, float luck, int room, vec3 board, vec3 ink) {
	vec3 r = vec3(dot(ray, cross(vec3(0.0, 1.0, 0.0), out_world)), ray.y, max(dot(ray, -out_world), 0.05));
	if (room == CURTAIN) {
		// Heavy cloth with the light behind it: that is all there is to see.
		float x = p.x + r.x / r.z * 0.25;
		float fold = 0.5 + 0.5 * sin(x * 21.0 + 1.6 * sin(x * 5.0 + luck * 9.0));
		return vec3(0.85, 0.05, 0.20) * (0.18 + 0.55 * fold * fold) * (0.6 + 0.5 * smoothstep(0.0, 2.6, p.y));
	}
	vec3 far = mix(p, size - p, step(vec3(0.0), r)) / max(abs(r), vec3(0.001));
	float reach = min(min(far.x, far.y), far.z);
	for (int k = 0; k < 3; k++) {
		float z = room == CLOTHES ? 0.55 : (room == CHURCH_HALL ? 1.0 + 1.0 * float(k) : 1.0 + 1.1 * float(k));
		if (k == 2 && room != CHURCH_HALL || z / r.z > reach) {
			break;
		}
		vec4 thing = standing(room, p.xy + r.xy / r.z * z, z, k, size.x, luck, board);
		if (thing.a > 0.5) {
			return thing.rgb;
		}
	}
	// Whoever sells, in the colours of the house, behind the counter.
	float at_counter = shop_rooms_counter_at(room);
	if (at_counter > 0.0) {
		vec2 h = p.xy + r.xy / r.z * at_counter;
		if (at_counter / r.z < reach && h.y < shop_rooms_counter_up(room) && h.x > 0.25 && h.x < size.x - (room == MARKET ? 0.9 : 0.5)) {
			return on_counter(room, h, shop_rooms_counter_up(room), luck, board, ink);
		}
		float z = at_counter + 0.45;
		h = p.xy + r.xy / r.z * z;
		float x = h.x - size.x * (0.25 + 0.5 * fract(luck * 5.0)) - 0.12 * sin(TIME * 0.7 + luck * 30.0);
		vec2 q = vec2(x, h.y - 1.60);
		if (z / r.z < reach && room != MARKET && person(q) < 0.0) {
			vec3 skin = mix(vec3(0.16, 0.08, 0.05), vec3(0.50, 0.31, 0.22), fract(luck * 23.0));
			return q.y > -0.10 ? (q.y > 0.03 ? mix(vec3(0.03, 0.02, 0.015), board, room == CHAIN ? 1.0 : 0.0) : skin) : mix(board, vec3(0.7), 0.25) * 0.7;
		}
	}
	vec3 hit = p + r * reach;
	float depth = 1.0 - 0.3 * hit.z / size.z;
	bool warm = room == EATERY || room == PIZZA || room == LANTERNS || room == BAKERY;
	if (reach == far.y) {
		if (r.y > 0.0) {
			if (room == LANTERNS) {
				// Red paper lanterns, close together.
				vec2 lamp = (fract(hit.xz / vec2(0.9, 1.1)) - 0.5) * vec2(0.9, 1.1);
				return vec3(0.10, 0.03, 0.02) + vec3(3.0, 0.42, 0.10) * smoothstep(0.24, 0.12, length(lamp));
			}
			if (warm) {
				vec2 lamp = (fract(hit.xz / vec2(1.4, 1.6)) - 0.5) * vec2(1.4, 1.6);
				return vec3(0.34, 0.28, 0.20) * depth + vec3(2.4, 1.7, 0.9) * exp(-dot(lamp, lamp) * 60.0);
			}
			if (room == SOUND) {
				return vec3(0.02) + neon_tone(luck) * 1.4 * step(abs(fract(hit.x / 1.8) - 0.5), 0.03);
			}
			return vec3(0.7 * depth + 2.4 * step(abs(fract(hit.x / 1.8) - 0.5), 0.05) * step(fract(hit.z / 1.7), 0.75));
		}
		float check = step(0.5, fract((floor(hit.x / 0.5) + floor(hit.z / 0.5)) * 0.5));
		vec3 pale = room == WORKSHOP ? vec3(0.17) : (room == SOUND ? vec3(0.05) : vec3(0.34));
		vec3 other = room == WORKSHOP ? vec3(0.19) : (room == SOUND ? vec3(0.08) : (room == CHAIN ? mix(vec3(0.5), board, 0.4) : (warm ? vec3(0.42, 0.24, 0.15) : vec3(0.5))));
		return mix(pale, other, check) * depth;
	}
	bool far_wall = reach == far.z;
	return shop_wall(room, far_wall ? hit.xy : hit.zy, far_wall, size.x, luck, board, ink) * depth;
}

// The same room from too far to tell anything but its colour.
vec3 shop_from_afar(int room, vec3 board) {
	if (room == SOUND) {
		return vec3(0.09, 0.08, 0.14);
	}
	if (room == CURTAIN) {
		return vec3(0.32, 0.02, 0.08);
	}
	if (room == LANTERNS) {
		return vec3(0.52, 0.16, 0.07);
	}
	if (room == WORKSHOP) {
		return vec3(0.30, 0.28, 0.24);
	}
	return mix(vec3(0.46, 0.42, 0.36), board, 0.2);
}

// Inside a bar: a dark room with bottles lit from behind at the far end, tubes
// of colour along the walls, and a crowd in two rows that sways.
vec3 bar_light(vec3 ray, vec3 out_world, vec3 p, vec3 size, float luck) {
	vec3 r = vec3(dot(ray, cross(vec3(0.0, 1.0, 0.0), out_world)), ray.y, max(dot(ray, -out_world), 0.05));
	vec3 tint = neon_tone(fract(luck * 7.3));
	vec3 other = neon_tone(fract(luck * 13.7 + 0.2));
	vec3 warm = vec3(1.0, 0.56, 0.22);
	for (int k = 0; k < 2; k++) {
		float z = 0.9 + 1.5 * float(k);
		vec2 h = p.xy + r.xy / r.z * z;
		float place = h.x / 0.58 + float(k) * 0.4 + luck * 9.0;
		float who = hash(vec2(floor(place), luck * 31.0 + float(k)));
		float sway = 0.04 * sin(TIME * (1.2 + who) + who * 40.0);
		float tall = 1.50 + 0.24 * fract(who * 9.0);
		vec2 q = vec2((fract(place) - 0.5) * 0.58 + sway, h.y - tall);
		float d = person(q);
		if (who > 0.45 && h.x > 0.05 && h.x < size.x - 0.05 && d < 0.0) {
			float rim = smoothstep(-0.06, 0.0, d) * smoothstep(-0.6, 0.0, q.y);
			vec3 cloth = 0.05 + 0.05 * cos(6.283 * (who * 11.0 + vec3(0.0, 0.33, 0.67)));
			return cloth * (0.10 + 0.16 * tint) + mix(tint, other, fract(who * 3.0)) * 0.12 * rim;
		}
	}
	vec3 room = mix(p, size - p, step(vec3(0.0), r)) / max(abs(r), vec3(0.001));
	float reach = min(min(room.x, room.y), room.z);
	vec3 hit = p + r * reach;
	if (reach == room.y && r.y > 0.0) {
		vec2 lamp = (fract(hit.xz / vec2(1.3, 1.7)) - 0.5) * vec2(1.3, 1.7);
		return tint * 0.03 + warm * 2.6 * exp(-dot(lamp, lamp) * 70.0);
	}
	if (reach == room.y) {
		float shine = 0.5 + 0.5 * step(0.5, fract((floor(hit.x / 0.45) + floor(hit.z / 0.45)) * 0.5));
		return (tint * 0.045 + warm * 0.05) * shine;
	}
	bool far_wall = reach == room.z;
	float x = far_wall ? hit.x : hit.z;
	float wide = far_wall ? size.x : size.z;
	// Pools of light from above and one tube at the height of a door.
	float pool = exp(-pow((fract(x / 1.5) - 0.5) * 1.5, 2.0) * 5.0) * smoothstep(0.6, 3.0, hit.y);
	float tube = exp(-abs(hit.y - 2.55) * 14.0) + step(abs(hit.y - 2.55), 0.022) * 1.6;
	vec3 color = tint * (0.03 + 0.10 * pool) + other * tube * 0.55;
	float shelf = step(0.35, x) * step(x, wide - 0.35) * step(1.05, hit.y) * step(hit.y, 2.25);
	if (far_wall || luck > 0.5) {
		vec2 item = vec2(x / 0.115, (hit.y - 1.05) / 0.40);
		vec2 id = floor(item);
		float neck = mix(0.33, 0.12, smoothstep(0.45, 0.6, fract(item.y)));
		float glassy = step(abs(fract(item.x) - 0.5), neck) * step(fract(item.y), 0.55 + 0.25 * hash(id));
		vec3 drink = mix(vec3(0.75, 0.30, 0.04), vec3(0.10, 0.42, 0.16), step(0.6, hash(id + 2.0)));
		drink = mix(drink, vec3(0.75, 0.72, 0.62), step(0.85, hash(id + 4.0)));
		vec3 rack = warm * 0.55 * (0.35 + 0.65 * smoothstep(0.0, 0.5, fract(item.y))) * step(0.07, fract(item.y));
		color = mix(color, mix(rack, drink * 0.45, glassy), shelf);
		// The counter in front of it.
		color = mix(color, vec3(0.09, 0.045, 0.02) + warm * 0.12 * step(0.95, hit.y), step(hit.y, 1.0));
	} else {
		// Posters in frames.
		vec2 q = vec2(fract(x / 1.15) - 0.5, (hit.y - 1.6) / 0.9);
		float sheet = step(abs(q.x), 0.32) * step(abs(q.y), 0.5);
		color = mix(color, picture(q + 0.5, fract(luck * 3.0 + floor(x / 1.15) * 0.37)) * 0.55, sheet);
	}
	return color;
}
