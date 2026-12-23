// The posts of the street, with what people stick on them. The instance colour
// comes from dc-bridge (world.rs): r is random and b how busy the street is.
shader_type spatial;

#include "res://world/building_style.gdshaderinc"
#include "res://world/street_glow.gdshaderinc"
#include "res://world/street_paper.gdshaderinc"

/// Smooth iron instead of concrete.
uniform bool steel = false;
/// The most paper a post carries.
uniform float share = 1.0;
uniform float night = 1.0;
uniform float wetness = 0.0;
uniform float window_power = 1.0;

// Where hands reach, m.
const vec2 REACH = vec2(0.7, 2.1);
const vec2 CELL = vec2(0.17, 0.12);
const vec2 STICKER = vec2(0.15, 0.075);
const vec2 POSTER = vec2(0.40, 0.60);
const float POSTER_FOOT = 1.0;

varying vec3 at;
varying vec3 out_dir;
varying vec3 local;
varying flat vec2 luck;

void vertex() {
	at = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_dir = normalize(mat3(MODEL_MATRIX) * NORMAL);
	local = VERTEX;
	luck = COLOR.rb;
}

void fragment() {
	float distance_m = length(VERTEX);
	float radius = max(length(local.xz), 0.01);
	// Metres round the post. The derivatives come from the position: those of the
	// angle would jump where it closes.
	float girth = radius * TAU;
	vec2 m = vec2((atan(local.x, local.z) / TAU + 0.5) * girth, local.y);
	vec3 px = dFdx(local);
	vec3 py = dFdy(local);
	vec2 dx = vec2((local.z * px.x - local.x * px.z) / radius, px.y);
	vec2 dy = vec2((local.z * py.x - local.x * py.z) / radius, py.y);
	float pixel = max(max(abs(dx.x) + abs(dy.x), abs(dx.y) + abs(dy.y)) * 0.7, 0.0005);

	float s = floor(luck.x * 255.0);
	float stain = grime(m + s, s);
	vec3 tone = steel ? vec3(0.092, 0.101, 0.107) * (0.85 + 0.2 * stain) : vec3(0.107, 0.101, 0.089) * (0.7 + 0.4 * stain);
	float metal = steel ? 0.5 : 0.0;
	float shine = steel ? 0.5 : 0.9;

	float paper_share = luck.y * share;
	if (local.y > REACH.x && local.y < REACH.y) {
		// Old glue, then stickers one over another.
		float glue = smoothstep(0.45, 0.8, noise(m * vec2(9.0, 7.0) + s)) * paper_share;
		tone = mix(tone, vec3(0.26, 0.25, 0.22), glue * 0.55);
		float columns = max(floor(girth / CELL.x), 1.0);
		vec2 cell_size = vec2(girth / columns, CELL.y);
		vec2 id = floor(m / cell_size);
		float dice = hash(id + s * 1.7);
		if (dice < paper_share * 0.55) {
			vec2 q = (fract(m / cell_size) - 0.5) * cell_size;
			q += (vec2(hash(id + 3.1 + s), hash(id + 7.7 + s)) - 0.5) * vec2(0.02, 0.03);
			float turn = (hash(id + 5.3 + s) - 0.5) * 0.28;
			mat2 way = mat2(vec2(cos(turn), -sin(turn)), vec2(sin(turn), cos(turn)));
			q = way * q / STICKER;
			vec2 uv = vec2(q.x + 0.5, 0.5 - q.y);
			vec2 flip = vec2(1.0, -1.0);
			vec4 print = paper_sticker(int(hash(id + 11.0 + s) * float(PAPER_STICKERS)) % PAPER_STICKERS, uv, way * dx / STICKER * flip, way * dy / STICKER * flip);
			float inside = step(max(abs(q.x), abs(q.y)), 0.5);
			float torn = step(noise(q * 7.0 + id * 3.0 + s), 0.74);
			float fade = hash(id + 13.0 + s) * 0.6;
			vec3 ink = mix(print.rgb, vec3(0.42, 0.40, 0.36), fade);
			float shown = inside * torn * smoothstep(0.3, 0.7, print.a);
			tone = mix(tone, ink * (0.7 + 0.3 * stain), shown);
			metal *= 1.0 - shown;
			shine = mix(shine, 0.8, shown);
		}
		// A poster wrapped round, over them, on some.
		if (hash(vec2(s, 21.0)) < paper_share * 0.5) {
			float middle = hash(vec2(s, 22.0)) * girth;
			float away = mod(m.x - middle + girth * 1.5, girth) - girth * 0.5;
			vec2 q = vec2(away / POSTER.x + 0.5, 1.0 - (m.y - POSTER_FOOT) / POSTER.y);
			vec2 flip = vec2(1.0, -1.0);
			vec4 print = paper_poster(int(hash(vec2(s, 23.0)) * float(PAPER_POSTERS)) % PAPER_POSTERS, q, dx / POSTER * flip, dy / POSTER * flip);
			vec2 edge = abs(q - 0.5);
			float shown = step(max(edge.x, edge.y), 0.5) * smoothstep(0.3, 0.7, print.a);
			// Someone began to pull it off by a corner.
			shown *= step(q.x + q.y + 0.35 * noise(q * 9.0 + s), 1.35 + 0.6 * hash(vec2(s, 24.0)));
			vec3 ink = mix(print.rgb, vec3(0.42, 0.40, 0.36), 0.15 + 0.3 * hash(vec2(s, 25.0)));
			tone = mix(tone, ink * (0.7 + 0.3 * stain), shown);
			metal *= 1.0 - shown;
			shine = mix(shine, 0.85, shown);
		}
	}
	// A dark foot, where dogs and rain agree.
	tone *= mix(0.62, 1.0, smoothstep(0.0, 0.45, local.y + 0.1 * noise(m * 6.0 + s)));

	ALBEDO = tone * mix(1.0, 0.82, wetness);
	ROUGHNESS = mix(shine, min(shine, 0.45), wetness);
	METALLIC = metal;
	if (lamp_power > 0.0) {
		EMISSION = ALBEDO * street_glow(at, out_dir, max(local.y, 0.0), distance_m);
	}
}
