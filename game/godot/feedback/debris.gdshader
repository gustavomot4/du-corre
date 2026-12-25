// The flight of each spark and chip of debris.gd, from the moment it leaves the
// car until it lies on the road. The columns of the instance are not a place in
// space: speed; height above the road and how the road leans to X and Z; and
// when it was born, how long it lives and its size.
// Everything is solid: a see-through material first drawn in the middle of the
// game streaks the screen for one frame (D-069).
shader_type spatial;
render_mode skip_vertex_transform, cull_disabled, shadows_disabled;

uniform float now = 0.0;

varying flat vec3 tint;
varying flat float kind;
varying flat float heat;

const float GRAVITY = 9.8;
// What each touch on the road leaves of the speed, up and along.
const float SPRING = 0.36;
const float GRIP = 0.55;
// How much of a second a spark smears.
const float SMEAR = 0.036;

// Where it is after `age` seconds. `rest` is how long until it lies still.
vec3 travel(vec3 way, vec3 road, float age, out float rest) {
	// The fall counts from the road, which moves up or down under it.
	float up = way.y - dot(way.xz, road.yz);
	float hit = sqrt(up * up + 2.0 * GRAVITY * road.x);
	float flight = (up + hit) / GRAVITY;
	float high = road.x;
	vec2 along = vec2(0.0);
	vec2 pace = way.xz;
	rest = flight;
	float left = age;
	for (int i = 0; i < 4; i++) {
		if (left < flight) {
			break;
		}
		left -= flight;
		along += pace * flight;
		pace *= GRIP;
		high = 0.0;
		hit *= SPRING;
		up = hit;
		flight = 2.0 * hit / GRAVITY;
		rest += flight;
	}
	float t = min(left, flight);
	along += pace * t;
	high += up * t - 0.5 * GRAVITY * t * t;
	rest -= age;
	return vec3(along.x, high - road.x + dot(along, road.yz), along.y);
}

void vertex() {
	vec3 start = MODEL_MATRIX[3].xyz;
	vec3 way = MODEL_MATRIX[0].xyz;
	vec3 road = MODEL_MATRIX[1].xyz;
	vec3 hours = MODEL_MATRIX[2].xyz;
	kind = INSTANCE_CUSTOM.x;
	tint = COLOR.rgb;
	float age = now - hours.x;
	heat = 1.0 - age / hours.y;
	vec3 seen = vec3(0.0);
	NORMAL = vec3(0.0, 1.0, 0.0);
	if (age >= 0.0 && heat > 0.0) {
		float rest;
		vec3 at = start + travel(way, road, age, rest);
		if (kind < 0.5) {
			float ignored;
			vec3 before = start + travel(way, road, max(age - SMEAR, 0.0), ignored);
			vec3 head = (VIEW_MATRIX * vec4(at, 1.0)).xyz;
			vec3 trail = (VIEW_MATRIX * vec4(before, 1.0)).xyz;
			vec3 across = cross(head - trail + vec3(0.0, 1e-4, 0.0), head);
			// Never thinner than a pixel or so.
			float wide = (0.005 + 0.0019 * length(head)) * hours.z * mix(0.4, 1.0, heat);
			seen = mix(trail, head, UV.y) + normalize(across) * (UV.x - 0.5) * wide;
		} else {
			// Shrinks away at the end of its time.
			float size = hours.z * smoothstep(0.0, 0.06, heat);
			// No two alike: each corner is pulled its own way.
			vec2 corner = VERTEX.xz * (0.55 + 0.9 * fract(INSTANCE_CUSTOM.yz * (3.0 + 7.0 * UV.x + 13.0 * UV.y) * 5.0));
			// Tumbles until it lies flat.
			float turn = max(rest, 0.0) * (9.0 + 16.0 * INSTANCE_CUSTOM.y);
			float yaw = INSTANCE_CUSTOM.z * 6.2832;
			vec3 side = vec3(cos(yaw), 0.0, sin(yaw));
			vec3 ahead = vec3(-sin(yaw) * cos(turn), sin(turn), cos(yaw) * cos(turn));
			vec3 lie = normalize(vec3(-road.y, 1.0, -road.z));
			vec3 face = normalize(cross(ahead, side) + (lie - vec3(0.0, 1.0, 0.0)) * step(rest, 0.0));
			vec3 place = at + (side * corner.x + ahead * corner.y) * size;
			place.y += 0.006 + dot(place.xz - at.xz, road.yz) * step(rest, 0.0);
			seen = (VIEW_MATRIX * vec4(place, 1.0)).xyz;
			NORMAL = mat3(VIEW_MATRIX) * face;
		}
	}
	VERTEX = seen;
}

void fragment() {
	if (kind < 0.5) {
		// White hot, then orange, then a dull red.
		vec3 glow = mix(vec3(1.0, 0.1, 0.01), vec3(1.0, 0.42, 0.1), smoothstep(0.15, 0.95, heat));
		ALBEDO = vec3(0.0);
		ROUGHNESS = 1.0;
		SPECULAR = 0.0;
		EMISSION = glow * mix(2.0, 18.0, heat * heat);
	} else {
		bool glassy = kind > 2.5;
		ALBEDO = glassy ? tint * 0.45 : tint;
		ROUGHNESS = glassy ? 0.05 : 0.4;
		SPECULAR = glassy ? 0.9 : 0.5;
		if (!FRONT_FACING) {
			ALBEDO *= 0.6;
		}
	}
}
