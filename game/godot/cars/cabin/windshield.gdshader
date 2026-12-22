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

/// Pivot (across, up the glass) and blade reach (near, far) of each wiper.
uniform vec4 wiper_left = vec4(-0.5, 0.0, 0.14, 0.7);
uniform vec4 wiper_right = vec4(0.1, 0.0, 0.112, 0.56);
uniform vec3 foot = vec3(0.0, 0.984, -0.807);
uniform vec3 up_glass = vec3(0.0, 0.52, 0.854);
/// Widest angle, time of one stroke, time between starts, time into the cycle.
uniform vec4 stroke = vec4(1.7, 0.62, 3.0, 0.0);
uniform bool wiping = false;

varying vec2 pane;

void vertex() {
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
	ALBEDO = behind + vec3(0.012, 0.014, 0.017) * smear;
	ALPHA = clamp(max(water.z, smear * 0.35), 0.0, 1.0);
}
