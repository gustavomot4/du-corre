shader_type spatial;
// `fog_disabled` for the same reason as in neon.gdshader.
render_mode unshaded, blend_add, depth_draw_never, cull_disabled, shadows_disabled, skip_vertex_transform, fog_disabled;

// Fire at the mouth of the exhaust, made of round puffs that always face the eye, so it
// has a body seen from right behind, where the chase camera is. VERTEX is the mouth,
// NORMAL looks out of it, UV is the corner of the puff and UV2 its place in the queue
// and a number of its own. From 1 on, UV2.x is a spark.
// `heat` is unburnt fuel going off, orange; `gas` is nitrous, blue and steady.
uniform float heat;
uniform float gas;
uniform float seed;
// How fast the car goes, 0 to 1: the air stretches the fire and sweeps it back.
uniform float wind;
// Height of the road in the frame of the mesh, m.
uniform float road = -.25;
// How far each kind reaches, m, how wide it gets and how bright it is.
uniform float gas_reach = 1.15;
uniform float heat_reach = .8;
uniform float girth = .125;
uniform float power = 1.;

const float FLOW = 5.5;
const float SPARK_REACH = 2.6;

varying float along;
varying float own;
varying float spark;
varying float height;

float grain(vec2 at) {
	vec2 cell = floor(at);
	vec2 in_cell = smoothstep(0., 1., at - cell);
	vec4 corners = fract(sin(vec4(0., 1., 57., 58.) + dot(cell, vec2(1., 57.))) * 43758.5453);
	vec2 rows = mix(corners.xz, corners.yw, in_cell.x);
	return mix(rows.x, rows.y, in_cell.y);
}

void vertex() {
	own = UV2.y;
	spark = step(1., UV2.x);
	along = fract(UV2.x + TIME * FLOW * mix(1., .55 + .5 * own, spark));
	float life = floor(UV2.x + TIME * FLOW) + own * 31. + seed;
	vec2 wander = vec2(sin(life * 12.9 + own * 40.), sin(life * 7.3 + own * 90.));
	float strength = max(gas, heat);
	float reach = max(gas * gas_reach * (.85 + .45 * wind), heat * heat_reach);
	reach *= mix(.92 + .08 * sin(TIME * 71. + seed), SPARK_REACH, spark);
	vec3 across = normalize(cross(NORMAL, vec3(0., 1., 0.)));
	vec3 middle = VERTEX + NORMAL * reach * along;
	middle += (across * wander.x + vec3(0., 1., 0.) * wander.y) * along * mix(.035, .3, spark);
	// A pipe that comes out by the side has its fire swept back.
	middle.z += reach * along * along * wind * .9 * (1. - max(NORMAL.z, 0.));
	middle.y += mix(.10, -.25 * along, spark) * along;
	float size = girth * (.38 + 1.25 * sqrt(along)) * pow(1. - along, .55) * (.7 + .3 * strength);
	size = mix(size, .011 * (1. - along) * strength, spark);
	vec2 corner = (UV - .5) * 2.;
	vec3 eye = (MODELVIEW_MATRIX * vec4(middle, 1.)).xyz;
	eye.xy += corner * size;
	height = middle.y + corner.y * size - road;
	VERTEX = eye;
}

void fragment() {
	vec2 at = (UV - .5) * 2.;
	float soft = max(1. - dot(at, at), 0.);
	float ragged = grain(at * 2.3 + vec2(own * 60., TIME * 9.)) * .6 + grain(at * 5.1 - vec2(TIME * 13., own * 90.)) * .4;
	float body = soft * soft * mix(1., smoothstep(.18, .72, ragged) * 1.5, smoothstep(.05, .5, along));
	// Born in the pipe and gone at the tip, so no puff jumps when it starts again.
	body *= smoothstep(0., .06, along) * smoothstep(1., .55, along);
	vec3 blue = mix(vec3(1.7, 2.3, 3.6), vec3(.16, .5, 3.1), smoothstep(.0, .28, along));
	blue = mix(blue, vec3(1.5, .34, 1.1), smoothstep(.38, .72, along));
	blue = mix(blue, vec3(2.2, .62, .1), smoothstep(.62, .95, along));
	vec3 orange = mix(vec3(3.4, 2.4, 1.3), vec3(3.2, .95, .16), smoothstep(.05, .45, along));
	orange = mix(orange, vec3(1.5, .2, .03), smoothstep(.5, 1., along));
	vec3 fire = (blue * gas * .34 + orange * heat * .5) * body;
	vec3 ember = vec3(4., 1.9, .5) * soft * max(gas * .7, heat) * step(.35, fract(own * 7.));
	// Fades into the road instead of being cut by it.
	ALBEDO = mix(fire, ember, spark) * smoothstep(0., .07, height) * power;
}
