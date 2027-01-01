// The walls of the famous buildings, by the number of the landmark in
// tools/osm-import/src/landmarks.rs: change both together. For facade.gdshader
// only, which has the light of the rooms and the city in the glass.
const int PODIUM = 0;
const int SLAB = 1;
const int BANK = 2;
const int PYRAMID = 3;
const int TREASURY = 5;
const int MILK_GLASS = 6;
const int GLASS_TOWER = 7;
const int OLD_MANSION = 8;
const int ROSE_HOUSE = 9;
const int DINER = 10;
const int CHURCH = 11;
const int PYRAMID_FOOT = 12;
const int CATHEDRAL = 16;
const int OPERA = 17;
const int FINNED_TOWER = 21;
const int ANNEX = 41;
const int ANNEX_PLAIN = 42;
const int ANNEX_SLOT = 43;
const int GREY_CURTAIN = 47;
const int ROWS = 48;
const int BLUE_TOWER = 50;
const int NATIONS = 51;
const int CEDAR_HOUSE = 53;
const int ARTS_TOWER = 55;
// The other sides of MILK_GLASS and the rooms open to the air in it.
const int MILK_SIDES = 57;
const int MILK_HALL = 58;

struct Wall {
	vec3 tone;
	vec3 glow;
	float shine;
	float metal;
};

// A pane of glass with a room behind it. `q` is metres inside the pane and `size`
// the pane; `room` tells one from the next.
Wall pane_of(vec3 ray, vec3 outside, vec2 q, vec2 size, vec2 room, float height, vec3 tint, float coat, float lit, vec3 lamp, bool office, float blur) {
	Wall w;
	vec4 other_side = mirrored_city(reflect(ray, outside), height);
	float facing = 1.0 - clamp(dot(-ray, outside), 0.0, 1.0);
	float mirror = mix(0.06 + 0.6 * pow(facing, 4.0), 0.75, coat);
	vec3 day = other_side.rgb * mix(vec3(1.0), tint * 2.2, coat) * (1.0 - night) * mirror * other_side.a;
	w.tone = mix(vec3(0.020, 0.023, 0.026), tint * 0.12, coat) + day;
	w.metal = coat * (1.0 - other_side.a);
	w.tone = mix(w.tone, tint, w.metal);
	w.shine = 0.07;
	w.glow = vec3(0.0);
	if (lit > 0.0) {
		float view = 0.4;
		if (blur < 1.0) {
			view = mix(room_light(ray, outside, vec3(clamp(q, vec2(0.0), size), 0.0), vec3(size, 5.5), office, hash(room) * 60.0), view, blur);
		}
		w.glow = lamp * view * lit;
	}
	return w;
}

// What a point sees on a wall of upright fins `step_m` apart, `wide` thick and
// `deep`: x = 1 on the face of a fin, 0.x on its side, 0 between them; yz = where
// the look ends on the wall behind.
vec3 fins(vec2 m, vec2 slope, float step_m, float wide, float deep, float pixel) {
	float x = (fract(m.x / step_m + 0.5) - 0.5) * step_m;
	float face = within(abs(x), wide * 0.5, pixel);
	// From the gap, the first side the look meets.
	float room = slope.x > 0.0 ? step_m - wide * 0.5 - mod(x + step_m, step_m) : mod(x + step_m, step_m) - wide * 0.5;
	float reach = room / max(abs(slope.x), 0.001);
	float side = step(reach, deep) * (1.0 - clamp(reach / deep, 0.0, 1.0) * 0.6);
	return vec3(max(face, side * 0.62 * (1.0 - face)), m + slope * min(reach, deep));
}

// How far `p` is from the line between two points.
float off_line(vec2 p, vec2 a, vec2 b) {
	vec2 way = b - a;
	return length(p - a - way * clamp(dot(p - a, way) / dot(way, way), 0.0, 1.0));
}

float photo_house_levels(int i) {
	float found = 8.0;
	found = i == 1 ? 11.16 : found;
	found = i == 2 ? 14.1 : found;
	found = i == 3 ? 17.3 : found;
	found = i == 4 ? 20.0 : found;
	found = i == 5 ? 22.65 : found;
	found = i == 6 ? 25.1 : found;
	found = i == 7 ? 27.5 : found;
	found = i == 8 ? 30.0 : found;
	found = i == 9 ? 32.35 : found;
	found = i == 10 ? 35.2 : found;
	return found;
}

// The house of photographs (photo_house in hung.rs): milky glass from floor to floor,
// and behind it, out of focus, the stairs, the red room and the library. `q` is metres
// from the left end and from the street, `slope` where the look goes behind the glass.
Wall photo_house(bool front, vec2 q, vec2 slope, vec3 ray, vec3 outside, float pixel, float stain) {
	Wall w;
	const float SHEET = 1.186;
	slope = clamp(slope, vec2(-3.0), vec2(3.0));
	vec2 near = q + slope * 0.9;
	vec2 far = q + slope * 2.2;
	float soft = max(0.16, pixel);
	float y = q.y;

	// What is lit in there, from the street up.
	vec3 room = vec3(0.86, 0.66, 0.40);
	float blobs = noise(far * vec2(0.55, 0.9) + 3.0);
	room = mix(room, vec3(1.0, 0.80, 0.50), smoothstep(0.35, 0.8, blobs));
	// The library: dark, with yellow chairs low in it.
	vec3 library = mix(vec3(0.05, 0.10, 0.16), vec3(0.16, 0.34, 0.52), smoothstep(0.55, 0.85, noise(vec2(far.x * 0.5, 2.0))));
	library = mix(library, vec3(0.62, 0.36, 0.12), smoothstep(13.6, 12.6, far.y) * smoothstep(0.40, 0.62, blobs));
	room = mix(room, library, smoothstep(11.0, 11.5, y) * smoothstep(17.3, 17.0, y));
	// Shelves at the reception.
	room *= 1.0 - 0.35 * smoothstep(0.35, 0.5, abs(fract(far.y / 0.75) - 0.5)) * step(y, 8.4);
	vec3 pale = vec3(0.80, 0.68, 0.52);
	room = mix(room, pale * (0.75 + 0.4 * blobs), smoothstep(17.3, 17.6, y));
	float ends = front ? smoothstep(4.0 - soft, 4.0 + soft, far.x) * smoothstep(12.9 + soft, 12.9 - soft, far.x) : smoothstep(3.6 - soft, 3.6 + soft, far.x) * smoothstep(36.0 + soft, 36.0 - soft, far.x);
	// Its underside leans, higher at the back.
	float red = ends * smoothstep(22.3 - soft, 22.3 + soft, far.y) * smoothstep(36.8 + soft, 36.8 - soft, far.y);
	float folds = 0.82 + 0.18 * smoothstep(0.42, 0.5, abs(fract(far.x / 0.62) - 0.5));
	float level_lamps = smoothstep(0.22, 0.05, abs(mod(y - 22.75, 4.87) - 0.1)) * smoothstep(0.30, 0.42, abs(fract(near.x / 1.8) - 0.5)) * step(22.0, y);
	room = mix(room, vec3(0.84, 0.27, 0.15) * folds * (0.75 + 0.5 * noise(far * 0.35)), red);
	room = mix(room, vec3(1.25, 1.05, 0.85), level_lamps * ends * step(y, 36.0));

	if (front) {
		// The stairs on the left: a landing every metre and a half and a flight behind it.
		float in_stairs = smoothstep(0.75, 1.0, near.x) * smoothstep(4.0, 3.75, near.x) * step(y, 36.8);
		float up = mod(near.y - 5.6, 1.53);
		float slab = smoothstep(0.10 + soft * 0.4, 0.05, abs(up - 0.16));
		float bright = smoothstep(0.5, 0.05, abs(up + 0.10)) * step(0.25, hash(vec2(floor((near.y - 5.6) / 1.53), 8.0)));
		float flight = smoothstep(0.32, 0.12, abs(near.x - 1.0 - fract((near.y - 5.6) / 3.06) * 2.9));
		vec3 well = mix(vec3(0.92, 0.78, 0.56), vec3(1.2, 1.08, 0.84), bright);
		well = mix(well, vec3(0.60, 0.54, 0.44), flight * 0.55);
		room = mix(room, mix(well, vec3(0.13, 0.13, 0.12), slab), in_stairs);
		float posts = smoothstep(0.20, 0.10, min(abs(near.x - 4.05), abs(near.x - 12.95)));
		room = mix(room, vec3(0.40, 0.42, 0.40), posts * 0.8);
	}
	float wide = front ? 13.6 : 40.0;
	float brace = min(off_line(near, vec2(0.9, 17.2), vec2(4.0, 11.4)), off_line(near, vec2(wide - 0.9, 17.2), vec2(wide - 4.0, 11.4)));
	brace = min(brace, min(off_line(near, vec2(0.9, 36.6), vec2(4.0, 32.4)), off_line(near, vec2(wide - 0.9, 36.6), vec2(wide - 4.0, 32.4))));
	room = mix(room, vec3(0.45, 0.48, 0.47), smoothstep(0.20, 0.08, brace) * 0.75);
	// The top is only glass, and the ends of the box are empty.
	float crown = smoothstep(37.6, 38.0, y);
	float edge = max(crown, 1.0 - smoothstep(0.5, 1.0, min(near.x, wide - near.x)));
	room = mix(room, vec3(0.26, 0.40, 0.46), edge * 0.75);

	// The sheets: thin posts, a heavier beam at each floor.
	float along = q.x - 0.87;
	float post = lines(along, SHEET, 0.045, pixel);
	float beam = 0.0;
	for (int k = 0; k < 11; k++) {
		beam = max(beam, within(abs(y - photo_house_levels(k)), 0.035, pixel));
	}
	beam = max(beam, within(abs(y - 37.9), 0.07, pixel));
	float bars = max(post, beam);
	vec2 sheet = vec2(floor(along / SHEET), floor(y / 2.7));
	vec3 bent = outside + 0.012 * vec3(hash(sheet) - 0.5, hash(sheet + 4.0) - 0.5, hash(sheet + 9.0) - 0.5);
	vec4 sky = mirrored_city(reflect(ray, normalize(bent)), y);
	float facing = 1.0 - clamp(dot(-ray, outside), 0.0, 1.0);
	float day = 1.0 - night;
	// Frost in the glass: some of the light of the day stays in it.
	vec3 frost = vec3(0.034, 0.047, 0.055) * stain;
	w.tone = room * room * mix(0.17, 0.15, night) + frost + sky.rgb * sky.a * day * (0.20 + 0.55 * pow(facing, 3.0));
	w.tone = mix(w.tone, vec3(0.40, 0.43, 0.43), bars);
	w.glow = room * room * mix(0.03, 0.34, night) * (1.0 - bars) * (1.0 - 0.7 * crown);
	w.shine = mix(0.16, 0.4, bars);
	w.metal = 0.0;
	return w;
}

// The show on the pyramid: slow waves, bars and rain of coloured dots.
vec3 led_show(vec2 m, float pixel) {
	vec2 dot_size = vec2(0.9, 0.9);
	vec2 cell = floor(m / dot_size);
	float seen = 1.0 - smoothstep(0.25, 0.8, pixel);
	vec2 q = abs(fract(m / dot_size) - 0.5);
	float lamp = mix(0.36, 1.0 - smoothstep(0.26, 0.36, max(q.x, q.y)), seen);
	vec2 p = cell * dot_size;
	float t = TIME * 0.22;
	float scene = fract(TIME / 48.0) * 3.0;
	float wave = 0.5 + 0.5 * sin(p.y * 0.11 + 2.2 * sin(p.x * 0.07 + t * 2.0) - t * 5.0);
	vec3 one = mix(vec3(0.02, 0.10, 0.55), vec3(0.05, 0.75, 0.60), wave) * (0.25 + 0.75 * wave);
	float column = floor(p.x / 3.6);
	float level = 20.0 + 70.0 * abs(sin(t * (1.0 + hash(vec2(column, 1.0))) * 2.0 + column * 1.7));
	vec3 two = mix(vec3(0.95, 0.35, 0.02), vec3(0.85, 0.03, 0.12), p.y / 95.0) * step(p.y, level);
	float drop = fract(hash(vec2(cell.x, 7.0)) - p.y / 60.0 - t * (0.5 + hash(vec2(cell.x, 8.0))));
	vec3 three = mix(vec3(0.45, 0.10, 0.85), vec3(0.9, 0.9, 1.0), step(0.96, drop)) * smoothstep(0.55, 1.0, drop);
	vec3 a = scene < 1.0 ? one : (scene < 2.0 ? two : three);
	vec3 b = scene < 1.0 ? two : (scene < 2.0 ? three : one);
	return mix(a, b, smoothstep(0.92, 1.0, fract(scene))) * lamp;
}

// Tall windows of the old houses and the church: 1 inside, with a round head.
float arched(vec2 p, vec2 low, vec2 high, float round_head, vec2 aa) {
	float straight = box(p, low, high, aa);
	float r = (high.x - low.x) * 0.5;
	vec2 c = vec2(low.x + r, high.y - r);
	float head = step(c.y, p.y) * smoothstep(r - aa.x, r + aa.x, length(p - c));
	return straight * (1.0 - head * round_head);
}

// The same under two arcs that meet in a point.
float pointed(vec2 p, vec2 low, vec2 high, vec2 aa) {
	float r = (high.x - low.x) * 0.5;
	float spring = high.y - r * 1.732;
	vec2 q = vec2(abs(p.x - low.x - r) + r, p.y - spring);
	float head = step(spring, p.y) * smoothstep(2.0 * r - aa.x, 2.0 * r + aa.x, length(q));
	return box(p, low, high, aa) * (1.0 - head);
}

// What each of them is made of, before its windows.
Coat landmark_coat(int which, vec2 m, inout Relief relief) {
	vec3 tone = wall_tone(LANDMARK, which);
	if (which == PODIUM || which == TREASURY) {
		return coat_of(GRAIN_BOARDS, tone);
	}
	if (which == BANK || which == PYRAMID || which == PYRAMID_FOOT || which == MILK_GLASS || which == GLASS_TOWER || which == FINNED_TOWER || which >= ANNEX) {
		return coat_of(GRAIN_NONE, tone);
	}
	if (which == OLD_MANSION) {
		// Plaster that came off long ago, down to the brick.
		float worn = smoothstep(0.76, 0.80, noise(m * vec2(0.55, 0.8) + 3.0) + 0.12 * noise(m * 5.0));
		relief.height -= 0.02 * worn;
		return coat_of(worn > 0.5 ? GRAIN_BRICK : GRAIN_PAINT, mix(tone, vec3(0.215, 0.110, 0.072), step(0.5, worn)));
	}
	return coat_of(GRAIN_PAINT, tone);
}

vec3 landmark_wall_glass(int i) {
	vec3 found = vec3(0.05, 0.13, 0.62);
	found = i == 1 ? vec3(0.03, 0.07, 0.38) : found;
	found = i == 2 ? vec3(0.62, 0.05, 0.04) : found;
	found = i == 3 ? vec3(0.72, 0.36, 0.06) : found;
	found = i == 4 ? vec3(0.05, 0.34, 0.14) : found;
	return found;
}

// `skin` is that coat with its grain.
Wall landmark_wall(int which, vec2 m, float bay, float top, vec3 ray, vec3 outside, vec3 along, vec2 aa, float stain, bool front, vec3 skin, inout Relief relief) {
	float pixel = max(aa.x, aa.y);
	float s = float(which) + 40.0;
	vec3 r = vec3(dot(ray, along), ray.y, max(dot(ray, -outside), 0.08));
	vec2 slope = r.xy / r.z;
	Wall w;
	w.tone = skin * stain;
	w.glow = vec3(0.0);
	w.shine = 0.85;
	w.metal = 0.0;
	float blur = smoothstep(0.3, 1.0, pixel / bay * 2.0);
	vec3 cool = vec3(0.82, 0.92, 1.0);
	vec3 warm = vec3(1.0, 0.76, 0.48);

	if (which == PODIUM) {
		// What is behind the louvres: long rooms with glass from floor to floor, twice.
		float field = box(m, vec2(-1e5, top - 9.4), vec2(1e5, top - 0.8), aa);
		vec2 q = vec2(mod(m.x, bay * 2.0), mod(m.y - top + 8.0, 3.65));
		vec2 room = vec2(floor(m.x / (bay * 2.0)), floor((m.y - top + 8.0) / 3.65));
		float lit = night * step(hash(room + s), 0.55) * 0.8;
		Wall glass = pane_of(ray, outside, q, vec2(bay * 2.0, 3.65), room, m.y, vec3(0.2), 0.0, lit, warm, true, blur);
		float post = max(lines(m.x, bay, 0.05, pixel), lines(m.y - top + 8.0, 3.65, 0.16, pixel));
		w.tone = mix(w.tone, mix(glass.tone * 0.6, vec3(0.10, 0.098, 0.092), post), field);
		w.shine = mix(0.85, mix(glass.shine, 0.6, post), field);
		relief.lean *= 1.0 - field;
		w.glow = glass.glow * (1.0 - post) * field;
		return w;
	}
	if (which == BANK) {
		// Dark bronze glass, floor after floor, behind the piers of hung.rs.
		const float STOREY = 3.45;
		float level = floor(m.y / STOREY);
		vec2 q = vec2(mod(m.x, 5.4), m.y - level * STOREY);
		vec2 room = vec2(floor(m.x / 5.4), level);
		float lit = night * 0.75 * step(hash(room + s), hash(vec2(level, s)) < 0.3 ? 0.7 : 0.08);
		Wall glass = pane_of(ray, outside, q, vec2(5.4, STOREY), room, m.y, vec3(0.13, 0.10, 0.09), 0.45, lit, cool, true, blur);
		float slab = within(q.y, 0.75, pixel);
		float joint = lines(m.y, STOREY * 0.5, 0.03, pixel);
		w.tone = mix(glass.tone, vec3(0.020, 0.017, 0.016), max(slab * 0.7, joint));
		w.shine = mix(glass.shine, 0.25, joint);
		w.glow = glass.glow * (1.0 - slab) * (1.0 - joint);
		w.metal = glass.metal * (1.0 - joint);
		return w;
	}
	if (which == PYRAMID) {
		// A skin of aluminium in small square holes, held a step in front of the glass,
		// joined in tall sheets and streaked by the rain.
		const float HOLE = 0.34;
		vec2 q = abs(fract(m / HOLE) - 0.5) * HOLE;
		vec2 seen_in = fract((m + slope * 0.10) / HOLE);
		float bar = 1.0 - within(max(q.x, q.y), 0.115, pixel);
		float deep = step(max(abs(seen_in.x - 0.5), abs(seen_in.y - 0.5)), 0.34);
		float mesh = mix(max(bar, 0.45 * (1.0 - deep)), 0.60, smoothstep(0.05, 0.20, pixel));
		vec3 metal = vec3(0.115, 0.106, 0.092) * (0.72 + 0.30 * stain) * (0.88 + 0.24 * noise(vec2(m.x * 0.45, m.y * 0.035)));
		w.tone = mix(vec3(0.016, 0.017, 0.018), metal, mesh);
		w.tone *= 1.0 - 0.35 * max(lines(m.y, 6.4, 0.05, pixel), lines(m.x, 5.0, 0.03, pixel));
		// The last floors are closed.
		w.tone = mix(w.tone, vec3(0.040, 0.037, 0.033), step(92.5, m.y));
		w.shine = 0.45;
		w.glow = led_show(m, pixel) * night * 0.85 * smoothstep(14.0, 20.0, m.y) * step(m.y, 92.5);
		return w;
	}
	if (which == PYRAMID_FOOT) {
		float tube = lines(m.x, 0.45, 0.10, pixel);
		w.tone = mix(vec3(0.016, 0.017, 0.019), vec3(0.085, 0.088, 0.094), mix(tube, 0.42, blur)) * mix(0.9, 1.0, stain);
		vec2 q = vec2(mod(m.x, 6.0), m.y);
		Wall glass = pane_of(ray, outside, q, vec2(6.0, 6.2), vec2(floor(m.x / 6.0), 0.0), m.y, vec3(0.2), 0.0, 1.0, warm * mix(0.2, 1.0, night), true, blur);
		float post = max(lines(m.x, 6.0, 0.35, pixel), step(6.2, m.y));
		w.tone = mix(glass.tone, vec3(0.05), post);
		w.glow = glass.glow * (1.0 - post);
		w.shine = mix(0.08, 0.5, post);
		return w;
	}
	if (which == TREASURY) {
		// Between the fins of dark metal, which are modelled: a pale beam at the foot of
		// each floor, a sash and a fixed sheet over it. As FIRST and STOREY in hung.rs.
		const float STOREY = 3.25;
		const float BAY = 1.74;
		float level = floor((m.y - 4.6) / STOREY);
		vec2 q = vec2(mod(m.x, BAY), m.y - 4.6 - level * STOREY);
		vec2 room = vec2(floor(m.x / (BAY * 3.0)), level);
		float beam = step(q.y, 0.78);
		float frame = max(within(abs(q.y - 1.75), 0.04, pixel), max(lines(m.x, BAY, 0.06, pixel), within(STOREY - q.y, 0.1, pixel)));
		float lit = night * step(hash(room + s), hash(vec2(level, s)) < 0.3 ? 0.7 : 0.14) * 0.8;
		Wall glass = pane_of(ray, outside, q - vec2(0.0, 0.78), vec2(BAY, STOREY - 0.78), room, m.y, vec3(0.13, 0.17, 0.19), 0.35, lit, cool, true, blur);
		float blind = step(STOREY - 1.6 * hash(room + 4.0), q.y) * step(0.45, hash(room + 2.0));
		glass.tone = mix(glass.tone, vec3(0.20, 0.20, 0.19), blind * 0.6);
		vec3 pale = vec3(0.40, 0.385, 0.35) * stain * (0.8 + 0.25 * noise(vec2(m.x * 1.3, m.y * 0.3)));
		w.tone = mix(mix(glass.tone, vec3(0.035, 0.037, 0.04), frame), pale, beam);
		w.shine = mix(mix(glass.shine, 0.4, frame), 0.85, beam);
		w.glow = glass.glow * (1.0 - frame) * (1.0 - beam) * mix(1.0, 0.5, blind);
		w.metal = glass.metal * (1.0 - frame) * (1.0 - beam);
		return w;
	}
	if (which == ARTS_TOWER) {
		// Sheets of grey metal in long rows, and slots between them of all lengths:
		// some thin, some a window high, at the end of a row a glass that turns the
		// corner.
		const float ROW = 1.715;
		// UV grows to the left here: facade.gdshader turns it round.
		float right = -m.x;
		float row = floor((m.y - 7.4) / ROW);
		float up = m.y - 7.4 - row * ROW;
		float from = 13.0 * hash(vec2(row, s + 1.0));
		float slot_long = 2.0 + 8.0 * hash(vec2(row, s + 2.0));
		float tall = hash(vec2(row, s + 3.0)) < 0.28 ? 0.86 : 0.34;
		float slot = box(vec2(right, up), vec2(from, 0.08), vec2(from + slot_long, 0.08 + tall), aa);
		float second = from > 6.0 ? 0.0 : 9.0 + 9.0 * hash(vec2(row, s + 5.0));
		slot = max(slot, box(vec2(right, up), vec2(second, 0.55), vec2(second + 1.0 + 3.0 * hash(vec2(row, s + 6.0)), 0.89), aa) * step(hash(vec2(row, s + 7.0)), 0.7));
		slot *= step(8.6, m.y) * step(m.y, top - 1.4);
		float lit = night * step(hash(vec2(row, floor(m.x / 5.0))), 0.45) * 0.8;
		Wall glass = pane_of(ray, outside, vec2(mod(m.x, 5.0), up), vec2(5.0, ROW), vec2(floor(m.x / 5.0), row), m.y, vec3(0.10), 0.1, lit, warm, true, blur);
		float joint = max(lines(m.y - 7.4, ROW * 0.5, 0.022, pixel), lines(m.x + 1.7 * mod(row, 3.0), 3.4, 0.018, pixel));
		vec3 metal = vec3(0.250, 0.260, 0.285) * (0.86 + 0.18 * hash(vec2(floor((m.y - 7.4) / (ROW * 0.5)), floor((m.x + 1.7 * mod(row, 3.0)) / 3.4)))) * (0.75 + 0.3 * stain);
		// The slots are deep: what they show is shade, not the sky.
		w.tone = mix(metal * (1.0 - 0.55 * joint), vec3(0.010) + glass.tone * 0.12, slot);
		w.shine = mix(0.42, 0.7, slot);
		w.metal = 0.35 * (1.0 - slot);
		w.glow = glass.glow * slot;
		relief.height -= 0.05 * slot + 0.012 * joint;
		return w;
	}
	if (which == GREY_CURTAIN) {
		// Grey glass in frames of pale aluminium: a sheet below, one that opens and one
		// that does not. Some have stood ajar for years.
		const float STOREY = 3.95;
		const float PANE = 1.42;
		float level = floor(m.y / STOREY);
		vec2 q = vec2(mod(m.x, PANE), m.y - level * STOREY);
		vec2 room = vec2(floor(m.x / (PANE * 3.0)), level);
		vec2 id = vec2(floor(m.x / PANE), level);
		float wide = max(lines(m.x, PANE, 0.055, pixel), 0.55 * lines(m.x, PANE * 0.5, 0.03, pixel) * step(1.0, q.y) * step(q.y, 2.2));
		float across = max(lines(m.y, STOREY, 0.075, pixel), max(within(abs(q.y - 1.0), 0.04, pixel), within(abs(q.y - 2.2), 0.04, pixel)));
		float frame = max(wide, across);
		float lit = night * step(hash(room + s), hash(vec2(level, s)) < 0.35 ? 0.65 : 0.16) * 0.8;
		vec3 leaning = outside;
		float ajar = step(1.0, q.y) * step(q.y, 2.2) * step(hash(id + 31.0), 0.10);
		leaning = normalize(outside + vec3(0.0, 0.35 * ajar, 0.0) + along * 0.02 * (hash(id + 3.0) - 0.5));
		Wall glass = pane_of(ray, leaning, vec2(mod(m.x, PANE * 3.0), q.y), vec2(PANE * 3.0, STOREY), room, m.y, vec3(0.20, 0.22, 0.225), 0.30, lit, mix(cool, warm, step(0.6, hash(room + 5.0))), true, blur);
		float sheet = step(q.y, 1.0);
		glass.tone = mix(glass.tone, vec3(0.115, 0.125, 0.125) * (0.8 + 0.4 * hash(id + 2.0)), sheet);
		float blind = step(1.0, q.y) * step(STOREY - 2.4 * hash(room + 9.0), q.y) * step(0.5, hash(room + 2.0));
		glass.tone = mix(glass.tone, vec3(0.22, 0.215, 0.20), blind * 0.6);
		glass.glow *= (1.0 - sheet) * mix(1.0, 0.45, blind);
		w.tone = mix(glass.tone, vec3(0.36, 0.365, 0.355) * (0.7 + 0.35 * stain), frame);
		w.shine = mix(mix(glass.shine, 0.3, sheet), 0.45, frame);
		w.metal = glass.metal * (1.0 - frame) * (1.0 - sheet);
		w.glow = glass.glow * (1.0 - frame);
		relief.height += 0.03 * frame;
		return w;
	}
	if (which == BLUE_TOWER) {
		// A mirror from the first floors to the sky: sheets of blue glass, one tall and
		// one short to a floor, with hardly a line between them.
		const float STOREY = 4.2;
		const float SHEET = 1.52;
		float level = floor(m.y / STOREY);
		vec2 q = vec2(mod(m.x, SHEET * 4.0), m.y - level * STOREY);
		vec2 id = vec2(floor(m.x / SHEET), floor(m.y / STOREY * 2.0));
		vec2 room = vec2(floor(m.x / (SHEET * 4.0)), level);
		float joint = max(lines(m.x, SHEET, 0.018, pixel), max(lines(m.y, STOREY, 0.022, pixel), within(abs(q.y - 1.3), 0.018, pixel)));
		float lit = night * step(hash(vec2(level, s)), 0.6) * step(hash(room + s), 0.5) * 0.5;
		// No two sheets hang quite the same, which breaks what they mirror.
		vec3 hung = normalize(outside + along * 0.012 * (hash(id + 3.0) - 0.5) + vec3(0.0, 0.016 * (hash(id + 8.0) - 0.5), 0.0));
		Wall glass = pane_of(ray, hung, q, vec2(SHEET * 4.0, STOREY), room, m.y, vec3(0.30, 0.42, 0.60), 0.85, lit, cool, true, blur);
		w.tone = mix(glass.tone, vec3(0.030, 0.036, 0.046), joint);
		w.shine = mix(0.05, 0.5, joint);
		w.metal = glass.metal * (1.0 - joint);
		w.glow = glass.glow * (1.0 - joint);
		return w;
	}
	if (which == ROWS) {
		// Bands of old concrete and rows of windows between them.
		const float STOREY = 3.95;
		float level = floor(m.y / STOREY);
		vec2 q = vec2(mod(m.x, 3.0), m.y - level * STOREY);
		vec2 room = vec2(floor(m.x / 3.0), level);
		float open_side = box(vec2(0.0, q.y), vec2(-1.0, 1.15), vec2(1.0, 3.0), aa) * step(4.0, m.y) * step(m.y, top - 1.2);
		float lit = night * step(hash(room + s), 0.22) * 0.8;
		Wall glass = pane_of(ray, outside, q, vec2(3.0, STOREY), room, m.y, vec3(0.2), 0.0, lit, warm, true, blur);
		float post = max(lines(m.x, 1.0, 0.03, pixel), lines(m.x, 6.0, 0.22, pixel));
		vec3 cement = vec3(0.262, 0.248, 0.215) * stain * (0.85 + 0.2 * noise(vec2(m.x * 1.9, m.y * 0.12)));
		w.tone = mix(cement, mix(glass.tone, vec3(0.24), post), open_side);
		w.shine = mix(0.88, mix(0.08, 0.5, post), open_side);
		w.glow = glass.glow * open_side * (1.0 - post);
		relief.lean *= 1.0 - open_side;
		return w;
	}
	if (which == CEDAR_HOUSE) {
		// Two tall halls behind sheets of glass, lit warm until the city sleeps.
		float upper = step(5.0, m.y);
		float floor_y = upper * 6.2;
		vec2 q = vec2(mod(m.x, 7.2), m.y - floor_y);
		float joint = max(lines(m.x, 1.8, 0.022, pixel), within(q.y, 0.06, pixel));
		vec2 room = vec2(floor(m.x / 7.2), upper);
		Wall glass = pane_of(ray, outside, q, vec2(7.2, 4.1 - 0.8 * upper), room, m.y, vec3(0.2), 0.0, night * 0.95, warm, true, blur);
		w.tone = mix(glass.tone, vec3(0.03), joint);
		w.shine = mix(glass.shine, 0.5, joint);
		w.glow = glass.glow * (1.0 - joint);
		return w;
	}
	if (which == NATIONS) {
		// Four hundred flats behind white bands: a wall to the sill, a dark strip of
		// sliding windows above it, and the blinds and machines of who lives there.
		const float STOREY = 2.94;
		const float FLAT = 3.6;
		float level = floor((m.y - 5.2) / STOREY);
		vec2 q = vec2(mod(m.x, FLAT), m.y - 5.2 - level * STOREY);
		vec2 room = vec2(floor(m.x / FLAT), level);
		vec2 id = vec2(floor(m.x / 0.9), level);
		float open_side = box(vec2(0.0, q.y), vec2(-1.0, 1.22), vec2(1.0, 2.72), aa);
		float lit = night * step(hash(room + s), 0.42) * 0.9;
		Wall glass = pane_of(ray, outside, q, vec2(FLAT, STOREY), room, m.y, vec3(0.2), 0.0, lit, mix(cool, warm, step(0.25, hash(room + 6.0))), true, blur);
		float post = max(lines(m.x, 0.9, 0.035, pixel), lines(m.x, FLAT, 0.12, pixel));
		float shut = step(hash(id + 4.0), 0.16) + step(0.5, hash(room + 7.0)) * step(2.72 - 1.2 * hash(room + 8.0), q.y);
		glass.tone = mix(glass.tone, vec3(0.30, 0.29, 0.265) * (0.6 + 0.5 * hash(id + 5.0)), clamp(shut, 0.0, 1.0) * 0.8);
		vec3 white = vec3(0.54, 0.53, 0.50) * stain * (0.82 + 0.22 * noise(vec2(m.x * 1.7, m.y * 0.15)));
		white *= 1.0 - 0.35 * within(abs(q.y - 0.05), 0.035, pixel);
		float machine = box(vec2(mod(m.x + 1.1, FLAT), q.y), vec2(0.1, 0.7), vec2(0.8, 1.15), aa) * step(hash(room + 12.0), 0.13);
		white = mix(white, vec3(0.34, 0.335, 0.315), machine);
		w.tone = mix(white, mix(glass.tone, vec3(0.10, 0.10, 0.095), post), open_side);
		w.shine = mix(0.85, mix(glass.shine, 0.5, post), open_side);
		w.glow = glass.glow * open_side * (1.0 - post) * mix(1.0, 0.4, clamp(shut, 0.0, 1.0));
		relief.lean *= 1.0 - open_side;
		return w;
	}
	if (which >= ANNEX && which <= ANNEX_SLOT) {
		// The black tower of the museum. Its skin starts over a floor of glass.
		const float SKIN = 4.95;
		const float STOREY = 6.5;
		float level = floor((m.y - SKIN) / STOREY);
		if (level < 0.0 && which != ANNEX_PLAIN || which == ANNEX_SLOT) {
			float wide = which == ANNEX_SLOT ? 1.26 : 2.4;
			float high = level < 0.0 ? SKIN : STOREY * 0.5;
			vec2 q = vec2(mod(m.x, wide), level < 0.0 ? m.y : mod(m.y - SKIN, high));
			vec2 room = vec2(floor(m.x / wide), floor(m.y / high));
			float lit = night * (level < 0.0 ? 1.0 : 0.25);
			Wall glass = pane_of(ray, outside, q, vec2(wide, high), room, m.y, vec3(0.10, 0.11, 0.12), level < 0.0 ? 0.0 : 0.25, lit, vec3(1.0, 0.92, 0.80), true, blur);
			float post = max(lines(m.x, wide, 0.03, pixel), lines(q.y, high, 0.04, pixel));
			w.tone = mix(glass.tone, vec3(0.018), post);
			w.shine = mix(glass.shine, 0.5, post);
			w.metal = glass.metal * (1.0 - post);
			w.glow = glass.glow * (1.0 - post);
			return w;
		}
		if (which == ANNEX_PLAIN) {
			// Sheets of dark concrete with a few small windows, one here and one there.
			vec2 cell = vec2(5.2, STOREY * 0.5);
			vec2 id = floor(m / cell);
			vec2 q = m - id * cell - vec2(1.0 + 2.6 * hash(vec2(id.x, floor(id.y * 0.5))), 1.1);
			float there = step(0.30, hash(id + 5.0)) * step(8.0, m.y) * step(m.y, top - 3.0);
			float hole = box(q, vec2(0.0), vec2(0.95), aa) * there;
			float joint = max(lines(m.x, 2.6, 0.012, pixel), lines(m.y, STOREY * 0.5, 0.012, pixel));
			Wall glass = pane_of(ray, outside, clamp(q, vec2(0.0), vec2(0.95)), vec2(0.95), id, m.y, vec3(0.1), 0.0, night * step(hash(id + 9.0), 0.4), warm, true, blur);
			w.tone = mix(w.tone * (1.0 - 0.3 * joint), glass.tone, hole);
			w.shine = mix(0.62, glass.shine, hole);
			w.glow = glass.glow * hole;
			relief.height -= 0.01 * joint;
			return w;
		}
		// Sheets folded into ribs, pierced so finely that the light of the rooms comes
		// through at night, and a pale joint every other floor.
		const float RIB = 0.31;
		vec3 fold = fins(m, slope, RIB, 0.10, 0.15, pixel);
		float shown = mix(fold.x, 0.52, smoothstep(0.06, 0.20, pixel));
		float up = m.y - SKIN;
		float joint = lines(up, STOREY, 0.045, pixel) * step(1.0, up);
		w.tone = wall_tone(LANDMARK, ANNEX) * mix(0.25, 1.9, shown);
		w.tone = mix(w.tone, vec3(0.17, 0.172, 0.175), joint);
		w.shine = 0.46;
		vec2 room = vec2(floor(m.x / 8.0), level);
		float seen = 0.35 + 0.65 * smoothstep(0.0, STOREY, mod(up, STOREY));
		w.glow = vec3(1.0, 0.93, 0.82) * night * 0.10 * seen * (0.4 + 0.6 * hash(room + 3.0)) * mix(1.0, 0.35, shown) * (1.0 - joint);
		return w;
	}
	if (which == MILK_GLASS || which == MILK_SIDES) {
		return photo_house(which == MILK_GLASS, vec2(-m.x, m.y), vec2(-slope.x, slope.y), ray, outside, pixel, stain);
	}
	if (which == MILK_HALL) {
		// Shelves of books and pale wood, with someone passing in front of them.
		vec2 q = vec2(mod(-m.x, 1.3), mod(m.y - 0.35, 0.46));
		float board = max(within(q.x, 0.05, pixel), within(q.y, 0.05, pixel));
		vec2 book = vec2(floor(-m.x / 0.09), floor((m.y - 0.35) / 0.46));
		vec3 spine = mix(vec3(0.34, 0.26, 0.18), vec3(0.30, 0.07, 0.04) + 0.25 * vec3(hash(book), hash(book + 3.0), hash(book + 7.0)), 0.7);
		spine = mix(spine, vec3(0.27, 0.19, 0.12), smoothstep(0.02, 0.10, pixel));
		vec3 wood = vec3(0.42, 0.31, 0.21);
		float wall = step(0.62, hash(vec2(floor(-m.x / 2.6), 5.0)));
		w.tone = mix(mix(spine, wood, board), wood * 1.1, wall);
		w.shine = 0.6;
		w.glow = w.tone * vec3(1.0, 0.84, 0.62) * mix(0.10, 1.05, night);
		return w;
	}
	if (which == GLASS_TOWER) {
		float foot = 5.0;
		float storey = 3.7;
		float level = floor((m.y - foot) / storey);
		vec2 q = vec2(mod(m.x, bay * 4.0), m.y - foot - level * storey);
		vec2 room = vec2(floor(m.x / (bay * 4.0)), level);
		bool lobby = level < 0.0;
		if (lobby) {
			q.y = m.y;
		}
		float joints = max(lines(m.x, bay, 0.03, pixel), lines(m.y - foot, storey, 0.05, pixel));
		float lit = night * (lobby ? 1.1 : step(hash(vec2(level, s)), 0.62) * mix(0.25, 0.6, hash(room + s)));
		Wall glass = pane_of(ray, outside, q, vec2(bay * 4.0, lobby ? foot : storey), room, m.y, vec3(0.22, 0.27, 0.30), lobby ? 0.0 : 0.42, lit, lobby ? warm : vec3(1.0, 0.90, 0.74), true, blur);
		float slab = lobby ? step(foot - 0.6, m.y) : within(q.y, 0.55, pixel);
		float solid = max(slab, joints);
		w.tone = mix(glass.tone, vec3(0.27, 0.28, 0.29), solid);
		w.shine = mix(glass.shine, 0.35, solid);
		w.metal = glass.metal * (1.0 - solid);
		w.glow = glass.glow * (1.0 - solid);
		return w;
	}
	if (which == SLAB) {
		// Windows from end to end, floor after floor.
		float storey = 3.5;
		float level = floor((m.y - 11.0) / storey);
		vec2 p = vec2(mod(m.x, bay), m.y - 11.0 - level * storey);
		vec2 q = p + slope * 0.35;
		vec2 room = vec2(floor(m.x / (bay * 2.0)), level);
		float open_side = box(p, vec2(-1.0, 1.05), vec2(1e3, 2.95), aa) * step(m.y, top - 2.0);
		float window = open_side * box(q, vec2(-1e3, 1.05), vec2(1e3, 2.95), aa);
		float lit = night * step(hash(room + s), hash(vec2(level, s)) < 0.25 ? 0.7 : 0.22) * 0.8;
		Wall glass = pane_of(ray, outside, vec2(mod(m.x, bay * 2.0), q.y), vec2(bay * 2.0, storey), room, m.y, vec3(0.2), 0.0, lit, mix(cool, warm, step(0.5, hash(room + 5.0))), true, blur);
		float post = max(lines(q.x, bay * 0.5, 0.035, pixel), within(abs(q.y - 1.7), 0.03, pixel));
		float blind = step(q.y, 2.95) * step(2.95 - 1.7 * hash(room + 9.0), q.y) * step(0.45, hash(room + 2.0));
		glass.tone = mix(glass.tone, vec3(0.20, 0.195, 0.18), blind * 0.8);
		glass.glow *= mix(1.0, 0.45, blind);
		vec3 wall = w.tone * mix(1.0, 0.86, step(p.y, 1.05)) * (1.0 - 0.18 * lines(m.x, bay, 0.012, pixel));
		w.tone = mix(mix(wall, wall * 0.4, open_side), mix(glass.tone, vec3(0.24), post), window);
		w.shine = mix(0.85, mix(0.08, 0.5, post), window);
		relief.lean *= 1.0 - open_side;
		w.glow = glass.glow * window * (1.0 - post);
		return w;
	}
	if (which == FINNED_TOWER) {
		float storey = 3.55;
		vec3 fin = fins(m, slope, bay, 0.16, 0.62, pixel);
		float level = floor(fin.z / storey);
		vec2 q = vec2(mod(fin.y, bay * 4.0), fin.z - level * storey);
		vec2 room = vec2(floor(fin.y / (bay * 4.0)), level);
		float lit = night * 0.85 * step(hash(room + s), hash(vec2(level, s)) < 0.2 ? 0.7 : 0.20);
		Wall glass = pane_of(ray, outside, q, vec2(bay * 4.0, storey), room, m.y, vec3(0.13, 0.12, 0.10), 0.30, lit, cool, true, blur);
		float slab = within(abs(q.y), 0.5, pixel);
		float shown = mix(fin.x, 0.36, blur);
		vec3 metal = w.tone * (0.8 + 0.3 * stain);
		w.tone = mix(mix(glass.tone, metal * 0.55, slab), metal * mix(0.55 + 0.75 * fin.x, 1.0, blur), smoothstep(0.0, 0.1, shown) * mix(1.0, 0.5, blur));
		float solid = max(slab, step(0.05, fin.x));
		w.shine = mix(0.08, 0.5, solid);
		w.metal = glass.metal * (1.0 - solid);
		w.glow = glass.glow * (1.0 - solid);
		return w;
	}
	// The old houses and the churches: tall openings with mouldings in plaster.
	bool holy = which == CHURCH || which == CATHEDRAL;
	bool grand = which == OPERA;
	float foot = which == DINER ? 0.0 : (which == OLD_MANSION ? 1.1 : (grand ? 1.4 : 1.0));
	float storey = which == OLD_MANSION ? 3.1 : (which == ROSE_HOUSE ? 4.0 : (which == DINER ? 4.35 : 10.5));
	storey = which == OPERA ? 6.6 : (which == CATHEDRAL ? 14.6 : storey);
	float level = floor((m.y - foot) / storey);
	vec2 p = vec2(mod(m.x, bay), m.y - foot - level * storey);
	vec2 room = vec2(floor(m.x / bay), level);
	float c = bay * 0.5;
	float half_wide = min(grand ? 1.15 : (which == CATHEDRAL ? 1.0 : (which == CHURCH ? 0.75 : (which == DINER ? 0.72 : 0.55))), c - 0.3);
	vec2 low = vec2(c - half_wide, holy ? 2.4 : 0.55);
	vec2 high = vec2(c + half_wide, storey * (holy ? 0.80 : 0.78));
	float round_head = which == ROSE_HOUSE ? 0.0 : (which == DINER ? 0.6 : 1.0);
	float there = step(0.0, m.y - foot) * step(m.y + storey - p.y, top + 0.9) * step(0.35, half_wide);
	bool gothic = which == CATHEDRAL;
	float hole = (gothic ? pointed(p, low, high, aa) : arched(p, low, high, round_head, aa)) * there;
	vec2 rim = gothic ? vec2(0.30, 0.42) : vec2(0.17, 0.17);
	float around = (gothic ? pointed(p, low - vec2(0.30, 0.2), high + rim, aa) : arched(p, low - vec2(0.17, 0.14), high + rim, round_head, aa)) * there;
	vec2 q = p + slope * 0.24;
	float pane = hole * (gothic ? pointed(q, low, high, aa) : arched(q, low, high, round_head, aa));
	vec3 light = trim_tone(LANDMARK, which) * mix(stain, 1.0, 0.3);
	vec3 wall = w.tone;
	if (which == OLD_MANSION) {
		wall *= mix(0.55, 1.0, smoothstep(0.0, 2.2, m.y + noise(m * 1.3)));
	} else if ((which == ROSE_HOUSE || which == OPERA) && level < 1.0) {
		wall *= 1.0 - 0.28 * lines(m.y - foot, 0.5, 0.025, pixel);
	} else if (gothic) {
		// Blocks of granite, darker where the rain runs.
		float course = lines(m.y, 0.62, 0.018, pixel);
		float joint = lines(m.x + 0.6 * step(0.5, fract(m.y / 1.24)), 1.2, 0.018, pixel);
		wall *= (0.86 + 0.22 * hash(floor(vec2(m.x / 1.2, m.y / 0.62)))) * (1.0 - 0.30 * max(course, joint));
		relief.height -= 0.02 * max(course, joint);
	}
	// The plinth, the belt between the floors and a flat pilaster at each bay.
	wall = mix(wall, light * 0.62, 1.0 - step(0.0, m.y - foot));
	float belt = max(within(abs(m.y - foot - storey), 0.17, pixel), within(abs(m.y - foot), 0.09, pixel));
	belt = max(belt, which == OPERA ? within(min(p.x, bay - p.x), 0.26, pixel) : which == CHURCH ? within(p.x, 0.3, pixel) : 0.0);
	wall = mix(wall, light * (0.85 + 0.2 * step(m.y - foot - storey, 0.0)), belt);
	wall = mix(wall, light, around);
	float moulded = max(belt, around);
	relief.lean *= (1.0 - 0.8 * moulded) * (1.0 - hole);
	relief.height = (relief.height + 0.04 * moulded) * (1.0 - hole);
	float lit_share = which == DINER ? 1.0 : (which == OLD_MANSION ? 0.10 : 0.55);
	float lit = night * step(hash(room + s), lit_share);
	Wall glass = pane_of(ray, outside, q, vec2(bay, storey), room, m.y, vec3(0.2), 0.0, lit, warm, false, blur);
	float bars = max(within(abs(q.x - c), 0.035, pixel), lines(q.y - low.y, 0.62, 0.02, pixel));
	vec3 leaf = which == OLD_MANSION ? vec3(0.085, 0.060, 0.045) : vec3(0.40, 0.39, 0.36);
	if (holy) {
		// Lead and coloured glass.
		vec2 bit = floor(vec2(q.x / 0.32, q.y / 0.36));
		vec3 stained = landmark_wall_glass(int(hash(bit) * 4.99)) * (0.6 + 0.8 * hash(bit + 7.0));
		// From afar the pieces melt into the blue there is most of.
		stained = mix(stained, vec3(0.16, 0.13, 0.42), smoothstep(0.05, 0.16, pixel) * 0.8);
		glass.tone = stained * 0.12;
		glass.glow = stained * night * (gothic ? 0.62 : 0.5);
		bars = max(lines(q.x, 0.32, 0.014, pixel), lines(q.y, 0.36, 0.014, pixel));
		leaf = vec3(0.03);
	} else if (which == OLD_MANSION && hash(room + 21.0) < 0.55) {
		// Closed for years.
		glass.tone = leaf * mix(0.6 + 0.6 * step(0.35, fract(q.y / 0.07)), 0.95, smoothstep(0.012, 0.05, pixel));
		glass.glow = vec3(0.0);
		glass.shine = 0.7;
	}
	vec3 cheek = wall * (q.y > high.y ? 0.38 : 0.62);
	w.tone = mix(mix(wall, cheek, hole), mix(glass.tone, leaf, bars), pane);
	w.shine = mix(0.88, mix(glass.shine, 0.6, bars), pane);
	w.glow = glass.glow * pane * (1.0 - bars) * 1.3;
	if (which != OLD_MANSION) {
		// Flood lights in the garden.
		vec3 flood = which == DINER ? vec3(1.0, 0.80, 0.52) : vec3(1.0, 0.86, 0.66);
		float power = which == DINER ? 0.55 : 1.0;
		// The tall ones have theirs at every ledge.
		float up = m.y;
		if (gothic) {
			up = mod(m.y, 16.5) * 0.8;
			power = 1.5;
		} else if (which == OPERA) {
			power = 2.2;
		}
		w.glow += wall * flood * night * power * (0.26 * exp(-up * 0.16) + 0.05) * (1.0 - pane);
	}
	return w;
}
