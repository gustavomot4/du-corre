shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;
// A ring of light standing on the road where the car has to stop, and a thin
// beam above it to be seen from the other end of the street.
uniform vec4 color : source_color = vec4(0.38, 0.6, 0.93, 1.0);
uniform float power = 1.0;
// Part of the ring that is brighter: how much of the loading is done.
uniform float done = 0.0;
// 1 for the beam, 0 for the ring.
uniform float beam = 0.0;

void fragment() {
	// The side of a CylinderMesh takes the upper half of the texture: this runs
	// from 0 at the top to 1 on the ground.
	float down = clamp(UV.y * 2.0, 0.0, 1.0);
	float glow = beam > 0.5 ? pow(down, 1.6) * 0.32 : pow(down, 2.6) * 0.7;
	float line = beam > 0.5 ? 0.0 : smoothstep(0.7, 0.76, down) * (1.0 - smoothstep(0.8, 0.86, down));
	float full = step(UV.x, done);
	float pulse = 0.86 + 0.14 * sin(TIME * 3.2);
	// Seen edge on, a thin wall would flash.
	float side = beam > 0.5 ? smoothstep(0.0, 0.7, abs(dot(NORMAL, VIEW))) : 1.0;
	ALBEDO = color.rgb * power * (glow + line) * pulse * side * (1.0 + 1.6 * full);
	ALPHA = 1.0;
}
