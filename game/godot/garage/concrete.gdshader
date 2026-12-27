shader_type spatial;
// Floor and walls of the workshop, laid out in metres from the world position.
// The photographs are optional: without them only the painted parts show.

#include "res://shared/graphics/floor_mirror.gdshaderinc"

uniform bool is_floor;
uniform bool has_maps;
uniform sampler2D stone_map : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D rough_map : filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D bump_map : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
// Height of the oil paint that Brazilian workshops use to hide the grease.
uniform float dado_m = 1.35;
uniform vec4 dado_color : source_color = vec4(0.07, 0.16, 0.27, 1.0);
uniform vec4 plaster_color : source_color = vec4(0.62, 0.60, 0.55, 1.0);

// The reflection of the room (floor_mirror.gd) and whether there is one: the paint is
// waxed then, and shines more. By instance, because the photo booth borrows the floor
// and looks at it from elsewhere.
uniform sampler2D mirror_map : filter_linear, repeat_disable;
instance uniform float mirror = 0.0;

varying vec3 place;
varying vec3 facing;

float hash(vec2 p) {
	vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
	q += dot(q, q.yzx + 33.33);
	return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(
		mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
		mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x),
		f.y
	);
}

float clouds(vec2 p) {
	return 0.55 * noise(p) + 0.3 * noise(p * 2.3 + 7.0) + 0.15 * noise(p * 5.1 + 3.0);
}

void vertex() {
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	facing = normalize(mat3(MODEL_MATRIX) * NORMAL);
}

void fragment() {
	vec2 at = is_floor ? place.xz : (abs(facing.x) > 0.5 ? vec2(place.z, -place.y) : vec2(place.x, -place.y));
	vec3 stone = vec3(0.5);
	float rough = 0.7;
	if (has_maps) {
		stone = texture(stone_map, at * 0.42).rgb;
		rough = texture(rough_map, at * 0.42).r;
		NORMAL_MAP = texture(bump_map, at * 0.42).rgb;
	}
	float grey = dot(stone, vec3(0.299, 0.587, 0.114));
	float grime = clouds(at * 0.9);
	float fine = clouds(at * 6.0);
	if (is_floor) {
		// Grey epoxy, worn where the wheels pass, with old oil near the engine.
		float lane = 1.0 - smoothstep(0.12, 0.34, abs(abs(at.x) - 0.73));
		float worn = smoothstep(0.50, 0.78, 0.55 * clouds(at * 1.1) + 0.45 * clouds(at * 7.3 + 4.0) + 0.14 * lane);
		vec3 paint = vec3(0.115, 0.125, 0.14) * (0.8 + 0.4 * fine);
		vec3 bare = vec3(0.19, 0.18, 0.165) * (0.45 + 1.1 * grey);
		vec3 color = mix(paint, bare, worn * 0.75);
		float shine = mix(0.17, 0.62, worn) + 0.16 * grime;
		float oil = smoothstep(0.60, 0.70, clouds(at * 1.7 + 20.0)) * (1.0 - smoothstep(0.7, 1.9, length(at - vec2(0.2, -1.1))));
		color = mix(color, vec3(0.012, 0.011, 0.010), oil * 0.85);
		shine = mix(shine, 0.09, oil);
		// The bay: a yellow line around the car, scuffed.
		vec2 away = abs(at - vec2(0.0, 0.1)) - vec2(1.55, 2.75);
		float line = max(away.x, away.y);
		float painted = 1.0 - smoothstep(0.045, 0.05, abs(line));
		painted *= smoothstep(0.30, 0.46, clouds(at * 7.0 + 5.0));
		color = mix(color, vec3(0.62, 0.40, 0.045), painted * 0.85);
		float waxed = 0.05 + 0.28 * worn + 0.05 * grime;
		ALBEDO = color * mix(1.0, 0.5, mirror);
		ROUGHNESS = clamp(mix(shine, waxed, mirror), 0.05, 0.95);
		SPECULAR = mix(0.5, 0.9, mirror);
		NORMAL_MAP_DEPTH = (0.12 + 0.5 * worn) * (1.0 - 0.8 * mirror);
		if (mirror > 0.0 && (CAMERA_VISIBLE_LAYERS & PLAYER_CAR_LAYER) != 0u) {
			vec2 bump = has_maps ? (NORMAL_MAP.xy * 2.0 - 1.0) * NORMAL_MAP_DEPTH : vec2(0.0);
			vec3 lean = mat3(VIEW_MATRIX) * vec3(bump.x, 0.0, -bump.y);
			vec3 picture = floor_picture(mirror_map, SCREEN_UV, lean.xy, ROUGHNESS, FRAGCOORD.xy);
			EMISSION = picture * floor_shine(SPECULAR, ROUGHNESS, dot(NORMAL, VIEW)) * mirror;
		}
	} else {
		float height = place.y;
		float edge = dado_m + 0.004 * (fine - 0.5);
		float dado = 1.0 - smoothstep(edge - 0.003, edge + 0.003, height);
		vec3 plaster = plaster_color.rgb * (0.62 + 0.62 * grey) * (0.72 + 0.4 * grime);
		vec3 paint = dado_color.rgb * (0.75 + 0.4 * grime);
		float chipped = smoothstep(0.71, 0.73, 0.6 * clouds(at * 1.3 + 11.0) + 0.4 * clouds(at * 9.0));
		paint = mix(paint, plaster * 0.8, chipped);
		vec3 color = mix(plaster, paint, dado);
		// Damp comes up from the floor and soot down from the ceiling.
		color *= 1.0 - 0.45 * exp(-height * 3.5) * (0.5 + grime);
		color *= 1.0 - 0.35 * smoothstep(2.6, 4.2, height + grime * 0.8);
		ALBEDO = color;
		ROUGHNESS = mix(clamp(rough + 0.12, 0.0, 1.0), 0.34 + 0.25 * grime, dado * (1.0 - chipped));
		NORMAL_MAP_DEPTH = mix(0.9, 0.35, dado);
	}
}
