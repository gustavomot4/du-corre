shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_schlick_ggx;

#include "res://cars/cabin/window_light.gdshaderinc"

// Same order as Kind in cabin_kind.gd.
const int PLASTIC = 0;
const int FABRIC = 1;
const int FELT = 2;
const int SMOOTH = 3;
const int METAL = 4;
const int LAMP = 5;
const int DIAL = 6;
const int HIDE = 7;
const int PLAID = 8;
const int LEOPARD = 9;
const int WOOD = 10;
const int RIBBED = 11;

uniform int kind;
uniform vec4 base : source_color = vec4(0.1, 0.1, 0.1, 1.0);
/// Light of the instruments, 0 off to 1.
uniform float backlight = 0.0;
uniform vec4 backlight_color : source_color = vec4(1.0, 0.62, 0.3, 1.0);
/// Own light of a LAMP surface.
uniform float glow = 0.0;
uniform vec3 cluster = vec3(-0.36, 0.998, -0.572);
/// Printed picture of a DIAL surface and the part of it to show.
uniform sampler2D print_map : source_color, filter_linear_mipmap_anisotropic, hint_default_black;
uniform vec4 print_region = vec4(0.0, 0.0, 1.0, 1.0);
/// Cuts the upper corners off, to fit under the hood of the instruments.
uniform bool print_arched = false;
/// Cuts it round, for a gauge on its own.
uniform bool print_round = false;
/// The print takes the colour of the light behind it.
uniform bool print_tinted = false;

/// Where a moving part sits in the car: quaternion and pivot.
instance uniform vec4 turn = vec4(0.0, 0.0, 0.0, 1.0);
instance uniform vec3 pivot = vec3(0.0);

varying vec3 at;
varying vec3 car_normal;
// The car's axes in view space.
varying flat vec3 axis_x;
varying flat vec3 axis_y;
varying flat vec3 axis_z;

vec3 rotated(vec3 v, vec4 q) {
	return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

float hash(vec2 p) {
	vec3 s = fract(p.xyx * vec3(0.1031, 0.1030, 0.0973));
	s += dot(s, s.yzx + 33.33);
	return fract((s.x + s.y) * s.z);
}

float bumps(vec2 p) {
	vec2 cell = floor(p);
	vec2 f = p - cell;
	f = f * f * (3.0 - 2.0 * f);
	return mix(
		mix(hash(cell), hash(cell + vec2(1.0, 0.0)), f.x),
		mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), f.x),
		f.y
	);
}

void vertex() {
	at = rotated(VERTEX, turn) + pivot;
	car_normal = rotated(NORMAL, turn);
	mat3 to_view = mat3(VIEW_MATRIX * MODEL_MATRIX);
	vec4 back = vec4(-turn.xyz, turn.w);
	axis_x = to_view * rotated(vec3(1.0, 0.0, 0.0), back);
	axis_y = to_view * rotated(vec3(0.0, 1.0, 0.0), back);
	axis_z = to_view * rotated(vec3(0.0, 0.0, 1.0), back);
}

// Thread lines of a check, `count` per metre.
float thread(float v, float count, float width, float pixel) {
	float line = abs(fract(v * count) - 0.5) / count;
	return smoothstep(width + pixel, max(width - pixel, 0.0), line);
}

// Spots of a big cat: 0 outside, 1 on the broken ring, 0.5 in the middle.
float spots(vec2 p) {
	vec2 q = p + 0.35 * vec2(bumps(p * 1.7), bumps(p * 1.7 + 9.0));
	vec2 cell = floor(q);
	float near = 9.0;
	vec2 to_near = vec2(0.0);
	float seed = 0.0;
	for (int y = -1; y <= 1; y++) {
		for (int x = -1; x <= 1; x++) {
			vec2 other = cell + vec2(float(x), float(y));
			vec2 off = other + 0.5 + 0.55 * (vec2(hash(other), hash(other + 7.0)) - 0.5) - q;
			float gap = length(off * vec2(1.0, 1.15));
			if (gap < near) {
				near = gap;
				to_near = off;
				seed = hash(other + 3.0);
			}
		}
	}
	float size = 0.27 + 0.12 * seed;
	float ring = smoothstep(0.1, 0.05, abs(near - size));
	// The ring opens on one side.
	ring *= smoothstep(-0.1, 0.35, sin(atan(to_near.y, to_near.x) * 2.0 + seed * 40.0) + 0.45);
	return max(ring, 0.5 * smoothstep(size, size - 0.08, near));
}

void fragment() {
	vec3 face = normalize(car_normal) * (FRONT_FACING ? 1.0 : -1.0);
	vec3 wide = abs(face);
	vec2 uv = wide.y > max(wide.x, wide.z) ? at.xz : (wide.x > wide.z ? at.zy : at.xy);
	float pixel = max(length(dFdx(uv)), length(dFdy(uv)));
	vec3 color = base.rgb;
	float rough = 0.72;
	float metal = 0.0;
	float shine = 0.35;
	vec2 tilt = vec2(0.0);

	if (kind == PLASTIC) {
		// Leather-like grain of moulded plastic.
		float seen = 1.0 - smoothstep(0.0006, 0.0022, pixel);
		vec2 grain = uv * 880.0;
		float here = bumps(grain);
		tilt = vec2(here - bumps(grain + vec2(0.4, 0.0)), here - bumps(grain + vec2(0.0, 0.4)));
		tilt *= 0.3 * seen;
		color *= 0.93 + 0.14 * bumps(uv * 41.0);
		rough = 0.62 + 0.12 * here;
	} else if (kind == FABRIC) {
		float weave = sin(uv.x * 2300.0) * sin(uv.y * 2300.0);
		weave *= 1.0 - smoothstep(0.0004, 0.0016, pixel);
		color *= 0.9 + 0.22 * weave + 0.12 * bumps(uv * 300.0);
		float blue = thread(uv.x + 0.012, 17.0, 0.0011, pixel) + thread(uv.y, 17.0, 0.0011, pixel);
		float red = thread(uv.x - 0.012, 17.0, 0.0008, pixel);
		color = mix(color, vec3(0.055, 0.13, 0.33), 0.75 * min(blue, 1.0));
		color = mix(color, vec3(0.32, 0.03, 0.035), 0.75 * red);
		rough = 0.95;
		shine = 0.12;
	} else if (kind == HIDE) {
		// Creases of tanned leather: cells of two sizes with dark lines between.
		float seen = 1.0 - smoothstep(0.0005, 0.002, pixel);
		vec2 grain = uv * 420.0;
		float here = abs(bumps(grain) - 0.5) + 0.5 * abs(bumps(grain * 2.3) - 0.5);
		tilt = vec2(here - abs(bumps(grain + vec2(0.4, 0.0)) - 0.5), here - abs(bumps(grain + vec2(0.0, 0.4)) - 0.5));
		tilt *= 0.34 * seen;
		color *= 0.84 + 0.2 * bumps(uv * 23.0) + 0.3 * here * seen;
		rough = 0.46 + 0.1 * bumps(uv * 60.0);
		shine = 0.42;
	} else if (kind == PLAID) {
		// Tartan: wide dark bands both ways, with a red and a white thread.
		vec2 band = smoothstep(vec2(0.16 + pixel * 11.0), vec2(0.16 - pixel * 11.0), abs(fract(uv * 11.0) - 0.5));
		color = mix(color, vec3(0.012), 0.62 * band.x);
		color = mix(color, vec3(0.012), 0.62 * band.y);
		float red = thread(uv.x + 0.045, 11.0, 0.0016, pixel) + thread(uv.y + 0.045, 11.0, 0.0016, pixel);
		color = mix(color, vec3(0.55, 0.02, 0.025), 0.85 * min(red, 1.0));
		float weave = sin((uv.x + uv.y) * 2600.0);
		color *= 1.0 + 0.16 * weave * (1.0 - smoothstep(0.0004, 0.0016, pixel));
		rough = 0.95;
		shine = 0.12;
	} else if (kind == LEOPARD) {
		float spot = spots(uv * 24.0);
		color *= 0.8 + 0.4 * bumps(uv * 14.0);
		color = mix(color, color * vec3(0.55, 0.42, 0.3), smoothstep(0.1, 0.5, spot));
		color = mix(color, vec3(0.018, 0.011, 0.007), smoothstep(0.55, 0.9, spot));
		color *= 0.88 + 0.24 * bumps(uv * vec2(900.0, 260.0)) * (1.0 - smoothstep(0.0008, 0.003, pixel));
		rough = 0.95;
		shine = 0.12;
	} else if (kind == RIBBED) {
		// Vinyl pressed into long channels: round on top, a dark seam between them.
		float across = fract(uv.x * 27.0) * 2.0 - 1.0;
		float seen = 1.0 - smoothstep(0.004, 0.014, pixel);
		tilt.x = 0.75 * across * across * across * seen;
		color *= 0.9 + 0.2 * bumps(uv * 260.0) * (1.0 - smoothstep(0.0008, 0.003, pixel));
		color *= mix(1.0, 0.3, smoothstep(0.82, 1.0, abs(across)) * seen);
		rough = 0.5;
		shine = 0.42;
	} else if (kind == WOOD) {
		// Varnished: long grain under a clear coat.
		float grain = bumps(vec2(at.x * 260.0 + 3.0 * bumps(at.xy * 9.0), at.y * 34.0));
		color *= 0.62 + 0.75 * grain;
		rough = 0.16;
		shine = 0.55;
	} else if (kind == FELT) {
		color *= 0.86 + 0.24 * bumps(uv * 520.0) * (1.0 - smoothstep(0.0008, 0.003, pixel));
		rough = 1.0;
		shine = 0.05;
	} else if (kind == SMOOTH) {
		rough = 0.24;
		shine = 0.5;
	} else if (kind == METAL) {
		rough = 0.22;
		metal = 1.0;
	} else if (kind == DIAL) {
		// Rounder on top than at the bottom.
		vec2 corner = abs(UV - 0.5) * 2.0;
		float round_off = UV.y < 0.5 ? 3.2 : 7.0;
		if (print_arched && dot(pow(corner, vec2(round_off)), vec2(1.0)) > 1.0) {
			discard;
		}
		if (print_round && length(UV - 0.5) > 0.5) {
			discard;
		}
		color = texture(print_map, print_region.xy + UV * print_region.zw).rgb;
		rough = 0.6;
		shine = 0.1;
	}

	vec3 right = wide.x > max(wide.y, wide.z) ? axis_z : axis_x;
	vec3 up = wide.y > max(wide.x, wide.z) ? axis_z : axis_y;
	NORMAL = normalize(NORMAL + right * tilt.x + up * tilt.y);
	ALBEDO = color;
	ROUGHNESS = rough;
	METALLIC = metal;
	SPECULAR = shine;

	// Sky light only comes in above the sills and fades towards the floor.
	float height = smoothstep(0.3, 1.02, at.y);
	float under_glass = smoothstep(-0.3, -0.72, at.z) * smoothstep(0.8, 0.94, at.y);
	AO = mix(0.17, 0.62, height * height) + 0.35 * under_glass * max(face.y, 0.0);
	AO_LIGHT_AFFECT = 0.0;

	vec3 to_cluster = cluster + vec3(0.0, 0.0, 0.04) - at;
	float gap = dot(to_cluster, to_cluster);
	float spill = max(dot(face, to_cluster) / sqrt(gap), 0.0) / (1.0 + gap * 60.0);
	EMISSION = color * backlight_color.rgb * backlight * spill * 1.6;
	if (kind == LAMP) {
		EMISSION += base.rgb * glow;
	} else if (kind == DIAL) {
		// Lit from behind: only the print shines.
		vec3 behind = print_tinted ? backlight_color.rgb * 1.25 : vec3(1.0);
		EMISSION = color * mix(vec3(0.25), behind * 1.5, backlight);
	}
}

void light() {
	vec3 dir = vec3(dot(LIGHT, axis_x), dot(LIGHT, axis_y), dot(LIGHT, axis_z));
	float open = through_windows(at, dir) * ATTENUATION;
	float facing = clamp(dot(NORMAL, LIGHT), 0.0, 1.0);
	DIFFUSE_LIGHT += LIGHT_COLOR * open * facing * (1.0 - METALLIC) / PI;
	vec3 half_way = normalize(LIGHT + VIEW);
	float a = ROUGHNESS * ROUGHNESS;
	float nh = clamp(dot(NORMAL, half_way), 0.0, 1.0);
	float d = nh * nh * (a * a - 1.0) + 1.0;
	float gloss = a * a / (PI * d * d) * 0.25 * facing;
	SPECULAR_LIGHT += LIGHT_COLOR * SPECULAR_AMOUNT * open * gloss * mix(vec3(0.05), ALBEDO, METALLIC);
}
