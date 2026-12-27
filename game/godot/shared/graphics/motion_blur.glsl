#[compute]
#version 450

// What stands still in the world runs along the way the camera went since the last
// frame; what drives runs along its own way, so a rival at the same speed stays sharp.
// Two steps: the first keeps the colours and writes in alpha who is in each point, the
// second blurs.

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

const int MOST = 13;
const float STREET = 0.0;
const float OWN = 1.0;

layout(rgba16f, set = 0, binding = 0) uniform image2D color;
layout(set = 0, binding = 1) uniform sampler2D kept;
layout(set = 0, binding = 2) uniform sampler2D depth_map;
layout(rgba16f, set = 0, binding = 4) uniform image2D keep;
layout(std140, set = 0, binding = 3) uniform Frame {
	// From what the camera sees now to what it saw before.
	mat4 back;
	// Half the width and the height of the view at 1 m, and the two numbers of the
	// projection that turn a distance into depth.
	vec4 lens;
	// Share of the frame with the shutter open, longest streak in screen heights,
	// samples, and how many boxes there are.
	vec4 knobs;
	// From the view to each box, which reaches from -1 to 1. The first is the camera's
	// own car.
	mat4 boxes[MOST];
	// How far each box went since the last frame, as the camera saw it before.
	vec4 went[MOST];
}
frame;
layout(push_constant) uniform Step {
	vec2 size;
	float blurring;
	float unused;
}
step_now;

vec3 view_of(vec2 uv) {
	float away = frame.lens.z / max(texture(depth_map, uv).r + frame.lens.w, 1e-7);
	vec2 side = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
	return vec3(side * frame.lens.xy * away, -away);
}

float who(vec3 at) {
	for (int i = 0; i < int(frame.knobs.w); i++) {
		vec3 inside = abs((frame.boxes[i] * vec4(at, 1.0)).xyz);
		if (max(inside.x, max(inside.y, inside.z)) < 1.0) {
			return OWN + float(i);
		}
	}
	return STREET;
}

void main() {
	ivec2 pixel = ivec2(gl_GlobalInvocationID.xy);
	if (any(greaterThanEqual(vec2(pixel), step_now.size))) {
		return;
	}
	vec2 uv = (vec2(pixel) + 0.5) / step_now.size;
	vec4 here = imageLoad(color, pixel);
	vec3 at = view_of(uv);
	if (step_now.blurring < 0.5) {
		imageStore(keep, pixel, vec4(here.rgb, who(at)));
		return;
	}
	float me = texelFetch(kept, pixel, 0).a;
	if (me == OWN) {
		return;
	}
	vec3 before = (frame.back * vec4(at, 1.0)).xyz;
	if (me > OWN) {
		before -= frame.went[int(me - OWN + 0.5)].xyz;
	}
	if (before.z > -0.05) {
		return;
	}
	vec2 from = vec2(before.x, -before.y) / (-before.z * frame.lens.xy) * 0.5 + 0.5;
	vec2 streak = (uv - from) * frame.knobs.x;
	float tall = length(streak * vec2(step_now.size.x / step_now.size.y, 1.0));
	if (tall * step_now.size.y < 1.0) {
		return;
	}
	streak *= min(1.0, frame.knobs.y / tall);
	int samples = int(frame.knobs.z);
	// A different start in each point turns the steps between samples into fine grain.
	float start = fract(52.9829189 * fract(dot(vec2(pixel), vec2(0.06711056, 0.00583715))));
	vec4 sum = vec4(here.rgb, 1.0);
	for (int i = 0; i < samples; i++) {
		vec2 there = uv + streak * ((float(i) + start) / float(samples) - 0.5);
		if (any(lessThan(there, vec2(0.0))) || any(greaterThan(there, vec2(1.0)))) {
			continue;
		}
		vec4 found = texture(kept, there);
		// The cars do not run into the street, nor into each other.
		if (found.a != me) {
			continue;
		}
		// One lamp far brighter than the rest would leave a dotted line.
		sum += vec4(min(found.rgb, vec3(24.0)), 1.0);
	}
	imageStore(color, pixel, vec4(sum.rgb / sum.a, here.a));
}
