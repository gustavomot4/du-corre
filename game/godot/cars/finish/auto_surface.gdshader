shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_schlick_ggx;

uniform bool studio;
uniform int kind;
uniform vec4 base_color : source_color;
uniform float wetness;
uniform float dirt;
// Onde cada vidro trincou, com w = 1 se quebrado: frente, traseiro, portas.
uniform vec4 cracks[4];
varying vec3 panel;
varying vec3 surface_normal;
// Tinta arrancada na batida, 0 a 1. A malha intacta tem cor branca.
varying float scar;

void vertex() {
	panel = studio ? vec3(VERTEX.z, VERTEX.y, -VERTEX.x - .095) : VERTEX;
	scar = 1. - COLOR.r;
	surface_normal = studio ? vec3(NORMAL.z, NORMAL.y, -NORMAL.x) : NORMAL;
}

vec3 grain(vec2 cell) {
	vec3 seed = fract(cell.xyx * vec3(.1073, .1371, .1197));
	seed += dot(seed, seed.zxy + 19.13);
	return fract((seed.xxy + seed.yzz) * seed.zyx);
}

// Teia de trincas: raios que saem do ponto e anéis partidos entre eles.
float web(vec2 p, float pixel) {
	float reach = length(p);
	float turn = atan(p.y, p.x) / TAU + .5;
	float spokes = 17.;
	float ray = turn * spokes + .32 * sin(reach * 31.) + .17 * sin(reach * 83.);
	float cell = floor(ray);
	vec3 seed = grain(vec2(cell, 5.));
	float across = min(fract(ray), 1. - fract(ray)) / spokes * TAU * reach;
	float thin = .0009 + pixel * .6;
	float line = smoothstep(thin * 2., thin * .5, across) * step(reach, .2 + .5 * seed.x);
	float ring = reach * 19. / (1. + reach * 2.1) + seed.y * .8;
	float hoop = min(fract(ring), 1. - fract(ring)) / 19.;
	line = max(line, smoothstep(thin * 2., thin * .5, hoop) * step(reach, .1 + .24 * seed.z));
	// Vidro moído no centro da pancada.
	return max(line, smoothstep(.036, .008, reach) * (.6 + .4 * grain(floor(p * 420.)).x));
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
		// Riscos ao longo da chapa: primeiro o verniz, depois o fundo, depois o aço.
		float streak = grain(vec2(floor(uv.y * 260.), floor(uv.x * 7.))).x;
		streak = mix(streak, .5, smoothstep(.002, .012, pixel));
		float patch_of = grain(floor(uv * 41.)).y * .5 + grain(floor(uv * 97.)).z * .3;
		float worn = clamp(scar * 1.5 - .62 * streak - .5 * patch_of, 0., 1.);
		float primer = smoothstep(.03, .16, worn);
		float steel = smoothstep(.34, .6, worn);
		color = mix(color, vec3(.23, .225, .215), primer * .85);
		color = mix(color, vec3(.36, .35, .34), steel);
		metal = mix(metal, mix(.1, .82, steel), primer);
		rough = mix(rough, .52 - .12 * steel, primer);
		coat *= 1. - primer;
		color *= 1. - .3 * scar * patch_of;
	} else if (kind == 1) {
		// Há uma chapa opaca sob o vidro do estudo. Reflexo sobre fundo fumê.
		color = vec3(.005, .012, .019);
		metal = .16;
		rough = .115 - .037 * wetness;
		coat = .63;
		int pane = axis.x > max(axis.y, axis.z) ? (panel.x < 0. ? 2 : 3) : (panel.z < .5 ? 0 : 1);
		vec4 crack = cracks[pane];
		if (crack.w > .5) {
			vec2 from = pane >= 2 ? panel.zy - crack.zy : (panel.xy - crack.xy) * vec2(1., 1.6);
			float broken = web(from, pixel);
			color = mix(color, vec3(.5, .55, .57), broken * .8);
			metal *= 1. - broken;
			rough = mix(rough, .5, broken);
			coat *= 1. - .7 * broken;
		}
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
