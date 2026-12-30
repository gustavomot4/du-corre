// What the lamps of a car of the traffic do around it, on flat sheets: the
// shadow below, the pool of its headlights, the glare of each lamp in the air
// and, when wet, the streaks they draw on the road towards whoever looks. Real
// lights for all of them would cost more than the whole street.
shader_type spatial;
render_mode unshaded, blend_premul_alpha, depth_draw_never, shadows_disabled, fog_disabled;

uniform float night = 1.0;
uniform float wet = 0.5;
// The player's car stands in the way of the pools: its middle, and where it points.
uniform vec2 player = vec2(1.0e6);
uniform vec2 player_way = vec2(0.0, -1.0);

const float POOL_LENGTH = 13.0;
const float POOL_WIDTH = 6.4;
// Half the width and half the length of what blocks the light, m.
const vec2 PLAYER_HALF = vec2(0.78, 1.95);

varying flat float what;
varying flat float power;
varying vec2 place;
varying flat float glare;
varying flat vec4 lamps;
varying vec2 at;

void vertex() {
	what = COLOR.r;
	place = UV;
	glare = COLOR.b;
	int bits = int(INSTANCE_CUSTOM.z + 0.5);
	float lit = float(bits & 1) * night;
	float braking = float((bits >> 1) & 1);
	// A lamp is dead when the dent of its corner is deep; see traffic_car.
	int dents = int(INSTANCE_CUSTOM.w + 0.5);
	vec4 alive = vec4(lessThan(vec4(float(dents & 7), float((dents >> 6) & 7), float((dents >> 18) & 7), float((dents >> 12) & 7)), vec4(2.8)));
	// The instance is stretched to the size of the car.
	vec2 size = vec2(length(MODEL_MATRIX[0].xyz), length(MODEL_MATRIX[2].xyz));
	vec3 right = MODEL_MATRIX[0].xyz / size.x;
	vec3 back = MODEL_MATRIX[2].xyz / size.y;
	vec3 up = normalize(MODEL_MATRIX[1].xyz);
	vec3 middle = MODEL_MATRIX[3].xyz;
	vec3 spot;
	float rear = step(0.6, what);
	vec2 pair = rear > 0.5 ? alive.zw : alive.xy;
	float works = COLOR.g < 0.5 ? pair.x : pair.y;
	// The tail lamps are a little higher, but on a bus.
	float height = length(MODEL_MATRIX[1].xyz) + (size.x > 2.2 ? 0.0 : 0.16 * rear);
	if (COLOR.b > 0.5) {
		// Glare: always faces the eye and never gets smaller than a few pixels.
		vec3 lamp = middle + right * (COLOR.g - 0.5) * size.x * 0.66 + back * (rear - 0.5) * (size.y + 0.1) + up * height;
		vec3 to_eye = CAMERA_POSITION_WORLD - lamp;
		float away = length(to_eye);
		to_eye /= max(away, 0.1);
		vec3 across = normalize(cross(vec3(0.0, 1.0, 0.0), to_eye));
		vec3 above = cross(to_eye, across);
		float wide = (rear > 0.5 ? 0.16 : 0.24) + away * 0.0055;
		spot = lamp + to_eye * 0.25 + (across * (UV.x - 0.5) + above * (UV.y - 0.5)) * 2.0 * wide;
		float facing = dot(to_eye, back) * (rear * 2.0 - 1.0);
		power = smoothstep(0.15, 1.0, facing) * (rear > 0.5 ? 0.30 * lit + 0.7 * braking : 1.7 * lit * mix(0.3, 1.0, facing * facing * facing)) * works;
	} else if (what < 0.1) {
		// Zero under a car that brings a shadow of its own.
		power = COLOR.a;
		lamps = vec4(size * 0.5, (size + 0.7) * 0.5);
		spot = middle + right * (UV.x - 0.5) * (size.x + 0.7) + back * (UV.y - 0.5) * (size.y + 0.7) + up * 0.02;
	} else if (what < 0.4) {
		power = lit * 0.5 * (alive.x + alive.y);
		vec3 nose = middle - back * size.y * 0.5;
		lamps = vec4((nose - right * size.x * 0.33).xz, (nose + right * size.x * 0.33).xz);
		spot = middle + right * (UV.x - 0.5) * POOL_WIDTH - back * (size.y * 0.5 + (1.0 - UV.y) * POOL_LENGTH) + up * 0.05;
	} else {
		vec3 lamp = middle + right * (COLOR.g - 0.5) * size.x * 0.68 + back * (rear - 0.5) * size.y;
		vec3 to_eye = CAMERA_POSITION_WORLD - lamp;
		float high = max(dot(to_eye, up), 0.3);
		vec3 level = to_eye - up * dot(to_eye, up);
		float away = length(level);
		vec3 toward = level / max(away, 0.1);
		// Where a mirror would show the lamp, smeared both ways by the texture.
		float mirror = away * height / (height + high);
		float reach = min(mirror * 1.9 + 0.5, away * 0.9);
		float wide = 0.2 + 0.012 * away;
		vec3 across = normalize(cross(up, toward));
		spot = lamp + toward * UV.y * reach + across * (UV.x - 0.5) * 2.0 * wide + up * 0.045;
		float facing = dot(toward, back) * (rear * 2.0 - 1.0);
		power = smoothstep(0.1, 0.8, facing) * wet * lit * (rear > 0.5 ? 0.16 + braking * 0.75 : 0.95);
		power *= works * (1.0 - smoothstep(70.0, 120.0, away));
	}
	if (power < 0.004) {
		spot = middle;
	}
	at = spot.xz;
	POSITION = PROJECTION_MATRIX * VIEW_MATRIX * vec4(spot, 1.0);
}

// 1 where the lamp sees the road, 0 behind the player's car.
float seen(vec2 lamp, vec2 road) {
	vec2 side = vec2(-player_way.y, player_way.x);
	vec2 from = vec2(dot(lamp - player, side), dot(lamp - player, player_way));
	vec2 way = vec2(dot(road - lamp, side), dot(road - lamp, player_way));
	way += vec2(lessThan(abs(way), vec2(1.0e-4))) * 1.0e-3;
	vec2 near = (-sign(way) * PLAYER_HALF - from) / way;
	vec2 far = (sign(way) * PLAYER_HALF - from) / way;
	float enter = max(near.x, near.y);
	return 1.0 - step(enter, min(far.x, far.y)) * step(0.0, enter) * step(enter, 1.0);
}

void fragment() {
	vec2 q = place * 2.0 - 1.0;
	vec3 light = vec3(0.0);
	float dark = 0.0;
	vec3 tint = what > 0.6 ? vec3(1.0, 0.045, 0.02) : vec3(1.0, 0.86, 0.66);
	if (glare > 0.5) {
		float r = min(length(q), 1.0);
		light = tint * power * (exp(-r * r * 9.0) * 0.5 + 0.09 * (1.0 - r) * (1.0 - r));
	} else if (what < 0.1) {
		// Black in the middle, fading from well inside the sills to a hand's
		// breadth outside them, as light creeps in under a car.
		vec2 out_of = abs(q) * lamps.zw - lamps.xy + 0.3;
		float off = length(max(out_of, vec2(0.0))) + min(max(out_of.x, out_of.y), 0.0) - 0.3;
		float under = smoothstep(0.34, -0.55, off);
		dark = 0.88 * under * sqrt(under);
	} else if (what < 0.4) {
		float ahead = 1.0 - place.y;
		float spread = mix(0.34, 0.95, ahead);
		float off = q.x / spread;
		float side = exp(-off * off * 3.2);
		float reach = smoothstep(0.0, 0.12, ahead) * pow(max(1.0 - ahead, 0.0), 1.5);
		light = vec3(1.0, 0.86, 0.66) * side * reach * 0.065 * power * smoothstep(1.0, 0.8, abs(q.x));
		light *= 0.5 * (seen(lamps.xy, at) + seen(lamps.zw, at));
	} else {
		float across = exp(-q.x * q.x * 5.0);
		float along = smoothstep(0.0, 0.25, place.y) * smoothstep(1.0, 0.45, place.y);
		light = tint * across * along * power * 0.55;
	}
	ALBEDO = light;
	ALPHA = dark;
}
