shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_schlick_ggx;

uniform bool studio;
uniform int kind;
uniform vec4 base_color : source_color;
uniform float wetness;
uniform float dirt;
varying vec3 panel;
varying vec3 surface_normal;

void vertex() {
	panel = studio ? vec3(VERTEX.z, VERTEX.y, -VERTEX.x - .095) : VERTEX;
	surface_normal = studio ? vec3(NORMAL.z, NORMAL.y, -NORMAL.x) : NORMAL;
}

vec3 grain(vec2 cell) {
	vec3 seed = fract(cell.xyx * vec3(.1073, .1371, .1197));
	seed += dot(seed, seed.zxy + 19.13);
	return fract((seed.xxy + seed.yzz) * seed.zyx);
}

// Campos em metros no referencial da chapa. A água acompanha a peça ao girar.
void fragment() {
	vec3 axis = abs(surface_normal);
	vec2 uv = axis.y > max(axis.x, axis.z) ? panel.xz :
		(axis.x > axis.z ? panel.zy : panel.xy);
	float pixel = max(length(dFdx(uv)), length(dFdy(uv)));
	float fleck = grain(floor(uv * 730.)).y - .5;
	fleck *= 1. - smoothstep(.0004, .0024, pixel);
	vec2 grid = uv * vec2(89., 74.);
	vec3 seed = grain(floor(grid));
	vec2 drop = fract(grid) - .5 + .43 * (seed.xy - .5);
	float radius = .065 + .205 * seed.z * seed.z;
	float edge = clamp(pixel * 40., .012, .18);
	float bead = 1. - smoothstep(radius - edge, radius + edge, length(drop));
	bead *= wetness * (1. - smoothstep(.002, .008, pixel));
	vec3 color = base_color.rgb;
	float metal = .49;
	float rough = .29 - wetness * .068;
	float coat = .94;
	float gloss = .15 - wetness * .052;
	if (kind == 0) {
		// Pigmento de fundo e partículas de alumínio sob o verniz.
		float grazing = 1. - clamp(dot(NORMAL, VIEW), 0., 1.);
		color *= .97 + .29 * grazing + .12 * fleck;
		metal += .16 * fleck;
		float splash = max(0., 1. - abs(abs(panel.z) - 1.245) * 1.48);
		float grit = grain(floor(uv * 206.)).z;
		grit = mix(grit, .5, smoothstep(.001, .007, pixel));
		float dust = dirt * (.16 + .23 * splash) * (.29 + grit);
		dust *= 1. - smoothstep(.15, .51 + .31 * splash, panel.y);
		color = mix(color, vec3(.14, .104, .074), dust);
		rough += dust * .68;
		coat *= 1. - dust;
		// A coluna B do gerador compartilha a superfície de detalhes da pintura.
		if (abs(panel.x) > .55 && panel.y > .876 && panel.y < 1.361 && abs(panel.z - .39) < .049) {
			color = vec3(.009, .012, .016);
			metal = .07;
			rough = .34;
			coat = .38;
		}
	} else if (kind == 1) {
		// Há uma chapa opaca sob o vidro do estudo. Reflexo sobre fundo fumê.
		color = vec3(.005, .012, .019);
		metal = .16;
		rough = .115 - .037 * wetness;
		coat = .63;
	} else if (kind == 2) {
		// Oito filetes já existem no GLB, à frente do vidro e atrás do limpador.
		bool wire = panel.z > 1.43 && panel.z < 1.68 && panel.y > 1.02 && abs(panel.x) < .46;
		color = wire ? vec3(.17, .061, .025) : vec3(.014, .016, .019);
		metal = wire ? .43 : 0.;
		rough = .61 - .19 * wetness;
		coat = .12 * wetness;
	} else {
		color = vec3(.012, .013, .015) + vec3(.012, .009, .006) * dirt;
		rough = .81 - .32 * wetness + fleck * .11;
		metal = 0.;
		coat = .14 * wetness;
	}
	if (kind <= 1) {
		// Projetar a inclinação da calota na tangente da peça em espaço de vista.
		vec2 slope = drop / radius;
		vec3 shift = axis.y > max(axis.x, axis.z) ? vec3(slope.x, 0., slope.y) :
			(axis.x > axis.z ? vec3(0., slope.y, slope.x) : vec3(slope, 0.));
		if (studio) {
			shift = vec3(-shift.z, shift.y, shift.x);
		}
		vec3 bend = mat3(VIEW_MATRIX * MODEL_MATRIX) * shift;
		NORMAL = normalize(NORMAL + (bend - NORMAL * dot(bend, NORMAL)) * bead * .71);
		rough = mix(rough, .074, bead);
		metal *= 1. - .53 * bead;
	}
	ALBEDO = color;
	ROUGHNESS = rough;
	METALLIC = metal;
	CLEARCOAT = coat;
	CLEARCOAT_ROUGHNESS = gloss;
}
