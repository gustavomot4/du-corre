// The buildings of the loading reel, seen for less than a second each: a grid of windows,
// some of them lit, and shops on the ground floor.
shader_type spatial;

uniform float bright = 1.0;
varying vec3 at;
varying vec3 out_way;
varying flat float own;

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * 0.1031);
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_way = MODEL_NORMAL_MATRIX * NORMAL;
	own = INSTANCE_CUSTOM.x;
}

void fragment() {
	float along = abs(out_way.x) > 0.5 ? at.z : at.x;
	vec2 pitch = vec2(mix(1.6, 3.2, fract(own * 7.3)), 3.1);
	vec2 cell = vec2(along, at.y - 5.0) / pitch;
	vec2 id = floor(cell);
	vec2 in_cell = fract(cell);
	bool band = fract(own * 3.7) > 0.55;
	vec2 pane = band ? vec2(0.02, 0.32) : vec2(0.2, 0.3);
	vec2 edge = smoothstep(pane, pane + 0.03, in_cell) * smoothstep(pane * vec2(1.0, 0.45), pane * vec2(1.0, 0.45) + 0.03, 1.0 - in_cell);
	float glass = edge.x * edge.y * step(0.5, abs(out_way.x) + abs(out_way.z)) * step(5.0, at.y);
	// Whole floors stay lit in an office, single rooms in a home.
	float lit = band ? step(0.72, hash(vec2(id.y, own * 91.0)) * 0.8 + hash(id + own * 17.0) * 0.35) : step(0.74, hash(id + own * 37.0));
	vec3 warm = mix(vec3(1.0, 0.66, 0.34), vec3(0.72, 0.86, 1.0), step(band ? 0.25 : 0.7, hash(id.yx + own * 5.0)));
	vec3 wall = mix(vec3(0.10, 0.105, 0.12), vec3(0.17, 0.15, 0.14), fract(own * 13.1));
	ALBEDO = mix(wall, vec3(0.02, 0.025, 0.035), glass);
	ALBEDO *= 0.7 + 0.5 * hash(floor(vec2(along * 0.6, at.y * 0.35)) + own);
	ROUGHNESS = mix(0.85, 0.12, glass);
	// Curtains, a lamp off centre and a dark sill: a flat white pane looks like a toy.
	float drape = 0.45 + 0.55 * smoothstep(0.1, 0.5, abs(in_cell.x - 0.35 - 0.3 * hash(id + 2.0)));
	float ceiling = mix(0.5, 1.0, smoothstep(0.35, 0.8, in_cell.y));
	EMISSION = warm * glass * lit * drape * ceiling * (0.16 + 0.42 * hash(id * 3.1 + own)) * bright;
	// The ground floor: shutters, and a few shops still open.
	if (at.y < 4.4 && abs(out_way.y) < 0.5) {
		vec2 shop = vec2(along / 5.2, at.y / 4.4);
		vec2 door = fract(shop);
		float which = hash(vec2(floor(shop.x), own * 11.0));
		float in_door = step(0.06, door.x) * step(door.x, 0.94) * step(door.y, 0.72);
		float rib = 0.75 + 0.25 * sin(at.y * 42.0);
		ALBEDO = mix(wall, vec3(0.09, 0.10, 0.12) * rib, in_door);
		float open = step(0.62, which) * in_door;
		vec3 hue = 0.5 + 0.5 * cos(6.283 * (vec3(0.0, 0.33, 0.67) + which * 9.0));
		// Glass between thin frames, with the lamp of the shop above and its things in the dark.
		float frame = step(0.035, fract(door.x * 4.0)) * step(0.05, abs(door.y - 0.5));
		float lamp = smoothstep(0.05, 0.7, door.y) * (0.6 + 0.4 * sin(door.x * 9.0 + which * 30.0));
		float things = step(0.28 + 0.2 * hash(vec2(floor(along * 1.6), own)), door.y);
		EMISSION = mix(vec3(1.0, 0.84, 0.62), hue, 0.22) * open * frame * mix(0.05, lamp, things) * 0.55 * bright;
		float sign_on = step(0.35, which) * step(0.78, door.y) * step(door.y, 0.95) * step(0.1, door.x) * step(door.x, 0.9);
		EMISSION += hue * hue * sign_on * (0.55 + 0.45 * step(0.4, fract(along * 1.9 + sin(along * 3.0)))) * 1.5 * bright;
	}
}
