shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;

// Drops on the glass seen from the driver's seat. Each one bends the picture
// behind it like a small lens. The wipers clear the arc they swept, and it
// fills again until the next pass.

uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_linear;
/// Rain falling on the glass, 0..1.
uniform float rain = 0.0;
uniform float clock_s = 0.0;
/// How strongly the air pushes the drops, 0 stopped to 1 fast.
uniform float airflow = 0.0;
/// 0 windshield, 1 side windows, 2 rear window.
uniform int window = 0;
/// Share of the light that a dark film lets through. The windscreen has none.
uniform float film = 1.0;

/// Pivot (across, up the glass) and blade reach (near, far) of each wiper.
uniform vec4 wiper_left = vec4(-0.5, 0.0, 0.14, 0.7);
uniform vec4 wiper_right = vec4(0.1, 0.0, 0.112, 0.56);
/// Where the glass starts, in the middle of the car, and the way up it.
uniform vec3 foot = vec3(0.0, 0.984, -0.807);
uniform vec3 up_glass = vec3(0.0, 0.52, 0.854);
/// Widest angle, time of one stroke, time between starts, time into the cycle.
uniform vec4 stroke = vec4(1.7, 0.62, 3.0, 0.0);
uniform bool wiping = false;
/// Where each pane broke, w = 1 if it did: windscreen, rear, left, right.
uniform vec4 cracks[4];

varying vec2 pane;
varying vec3 spot;

void vertex() {
	spot = VERTEX;
	pane = window == 1 ? VERTEX.zy : VERTEX.xy;
	if (window == 0) {
		pane.y = dot(VERTEX - foot, up_glass);
	}
}

vec3 random(vec2 cell) {
	vec3 s = fract(cell.xyx * vec3(0.1031, 0.1030, 0.0973));
	s += dot(s, s.yxz + 33.33);
	return fract((s.xxy + s.yzz) * s.zyx);
}

// Seconds since the blade last went over this point; negative if it never does.
float since_wiped(vec4 wiper) {
	vec2 arm = pane - wiper.xy;
	float reach = length(arm);
	float angle = atan(arm.y, arm.x);
	if (reach < wiper.z || reach > wiper.w || angle < 0.0 || angle > stroke.x) {
		return -1.0;
	}
	float up = stroke.y / PI * acos(1.0 - 2.0 * angle / stroke.x);
	float down = 2.0 * stroke.y - up;
	float now = stroke.w;
	return now > down ? now - down : (now > up ? now - up : now + stroke.z - down);
}

// Slope of the drops in one layer (xy) and how much glass they cover (z).
vec3 beads(vec2 p, float size, float fill, float pixel) {
	vec2 grid = p / size;
	vec2 cell = floor(grid);
	vec3 seed = random(cell);
	// A drop is somewhere in its life: it grows, sits and dries or is hit.
	float life = fract(seed.z + clock_s * (0.02 + 0.05 * seed.x));
	float radius = (0.13 + 0.27 * seed.y * seed.y) * smoothstep(0.0, 0.12, life);
	radius *= step(seed.x * 0.98 + 0.01, fill);
	vec2 off = grid - cell - 0.5 - (seed.xy - 0.5) * 0.44;
	off.y *= 0.86;
	float gap = length(off);
	float edge = clamp(pixel / size, 0.02, 0.4);
	return vec3(off / max(radius, 0.01), 1.0) * smoothstep(radius + edge, radius - edge, gap);
}

// Streams that run down when parked and up the glass at speed.
vec3 streams(vec2 p, float fill, float pixel) {
	const float LANE = 0.034;
	float lane = floor(p.x / LANE);
	vec3 seed = random(vec2(lane, 7.0));
	float way = mix(1.0, -1.0, smoothstep(0.25, 0.6, airflow));
	float pace = mix(0.05, 0.42, abs(airflow - 0.42) * 1.7) * (0.6 + 0.8 * seed.x);
	float run = p.y * way + clock_s * pace + seed.y * 3.0;
	float turn = floor(run / 0.62);
	vec3 roll = random(vec2(lane, turn));
	if (roll.z > fill * 0.6) {
		return vec3(0.0);
	}
	float along = fract(run / 0.62) * 0.62;
	float bend = 0.006 * sin(p.y * 31.0 + seed.z * 40.0) + 0.003 * sin(p.y * 83.0);
	float across = (p.x / LANE - lane - 0.5 - (roll.x - 0.5) * 0.4) * LANE + bend;
	float head = 0.0046;
	float ball = length(vec2(across, (along - 0.02) * 0.7));
	float drop = smoothstep(head + pixel, head - pixel, ball);
	float tail = smoothstep(0.02, 0.05, along) * smoothstep(0.34, 0.06, along);
	float width = head * 0.5;
	float trace = smoothstep(width + pixel, width - pixel, abs(across)) * tail * 0.6;
	vec2 slope = vec2(across / head, (along - 0.02) * 0.7 / head * drop);
	return vec3(slope, 1.0) * max(drop, trace);
}

// Rays from the blow and broken rings between them: line (x), glass dust (y).
vec2 web(vec2 p, float pixel) {
	float reach = length(p);
	float ray = (atan(p.y, p.x) / TAU + 0.5) * 19.0 + 0.3 * sin(reach * 29.0) + 0.15 * sin(reach * 87.0);
	vec3 seed = random(vec2(floor(ray), 5.0));
	float across = min(fract(ray), 1.0 - fract(ray)) / 19.0 * TAU * reach;
	float thin = 0.0004 + pixel * 0.55;
	float line = smoothstep(thin * 2.2, thin * 0.4, across) * step(reach, 0.16 + 0.55 * seed.x);
	float ring = reach * 21.0 / (1.0 + reach * 2.2) + seed.y * 0.8;
	float hoop = min(fract(ring), 1.0 - fract(ring)) / 21.0;
	line = max(line, smoothstep(thin * 2.2, thin * 0.4, hoop) * step(reach, 0.08 + 0.2 * seed.z));
	return vec2(line, smoothstep(0.03, 0.006, reach));
}

void fragment() {
	float pixel = max(length(dFdx(pane)), length(dFdy(pane)));
	float fill = rain;
	float smear = 0.0;
	if (window == 0 && wiping) {
		float left = since_wiped(wiper_left);
		float right = since_wiped(wiper_right);
		float age = left < 0.0 ? right : (right < 0.0 ? left : min(left, right));
		if (age >= 0.0) {
			fill *= clamp(age * 0.42, 0.0, 1.0);
			// Water left in thin arcs right behind the rubber.
			vec2 arm = pane - (left >= 0.0 ? wiper_left.xy : wiper_right.xy);
			smear = rain * exp(-age * 5.0) * step(0.62, random(vec2(floor(length(arm) * 420.0), 3.0)).x);
		}
	}
	vec3 water = beads(pane, 0.0135, fill * 0.62, pixel);
	vec3 fine = beads(pane + 0.37, 0.0062, fill * 0.7, pixel);
	water = water.z > fine.z ? water : fine;
	vec3 stream = streams(pane, fill, pixel);
	water = stream.z > water.z ? stream : water;

	vec2 bend = vec2(-water.x, water.y) * 0.03 * water.z;
	bend.x *= VIEWPORT_SIZE.y / VIEWPORT_SIZE.x;
	vec3 behind = texture(screen, clamp(SCREEN_UV + bend, vec2(0.001), vec2(0.999))).rgb;
	// Dark lower edge and a bright spot on top, as in a real drop.
	float rim = dot(water.xy, water.xy);
	behind *= 1.0 - 0.42 * smoothstep(0.35, 1.1, rim) * water.z;
	behind += vec3(0.02, 0.024, 0.03) * smoothstep(0.5, 0.0, length(water.xy - vec2(-0.3, 0.45))) * water.z;
	int which = window == 0 ? 0 : (window == 2 ? 1 : (spot.x < 0.0 ? 2 : 3));
	vec4 crack = cracks[which];
	vec2 broken = vec2(0.0);
	if (crack.w > 0.5) {
		vec2 from = window == 1 ? spot.zy - crack.zy : spot.xy - crack.xy;
		from.y *= window == 0 ? 1.6 : 1.0;
		broken = web(from, pixel);
	}
	// A crack catches the light of what is behind it, and shows dark by day.
	vec3 edge = mix(behind * 0.35, behind * 1.5 + vec3(0.03), step(0.5, fract(spot.x * 41.0 + spot.y * 67.0)));
	vec3 dust = behind * 0.6 + vec3(0.05);
	behind = mix(behind, edge, broken.x * 0.75);
	behind = mix(behind, dust, broken.y * 0.7);
	ALBEDO = behind + vec3(0.012, 0.014, 0.017) * smear;
	ALPHA = clamp(max(max(water.z, smear * 0.35), max(broken.x, broken.y)), 0.0, 1.0);
	if (window != 0) {
		ALBEDO *= film;
		// Where the glass is clean the film alone darkens what is behind.
		ALBEDO = mix(vec3(0.0), ALBEDO, ALPHA / max(1.0 - film * (1.0 - ALPHA), 0.001));
		ALPHA = 1.0 - film * (1.0 - ALPHA);
	}
}
