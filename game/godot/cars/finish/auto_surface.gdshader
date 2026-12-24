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
// Lidos por light(): a cor do alumínio sob o verniz, quanto dele há, e para onde
// cada grão está virado.
varying vec3 pearl;
varying vec3 grain_tilt;
varying float polish;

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

// Ruído sem quadradinhos, para manchas de tinta solta.
float cloudy(vec2 p) {
	vec2 cell = floor(p);
	vec2 f = fract(p);
	f = f * f * (3. - 2. * f);
	return mix(mix(grain(cell).x, grain(cell + vec2(1., 0.)).x, f.x),
		mix(grain(cell + vec2(0., 1.)).x, grain(cell + 1.).x, f.x), f.y);
}

// Riscos soltos: cada linha tem um começo, um fim e uma força.
float scratches(vec2 uv, float rows, float reach, float share, float pixel) {
	vec2 q = vec2(uv.x / reach, uv.y * rows + 1.1 * sin(uv.x * 9.));
	float row = floor(q.y);
	q.x += 7. * grain(vec2(row, 3.)).y;
	vec3 seed = grain(vec2(floor(q.x), row));
	float along = fract(q.x);
	float taper = smoothstep(0., .15, along) * smoothstep(1., .45, along) * seed.y;
	float thin = .02 + .1 * taper;
	float soft = max(pixel * rows, .02);
	float line = smoothstep(thin + soft, thin, abs(fract(q.y) - .5)) * thin / (thin + soft * .5);
	return line * step(.01, taper) * step(seed.z, share);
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

// Ruído suave com a inclinação dele: valor em x, derivadas em yz.
vec3 slope_of(vec2 p) {
	vec2 cell = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * f * (f * (f * 6. - 15.) + 10.);
	vec2 du = 30. * f * f * (f * (f - 2.) + 1.);
	float a = grain(cell + 40.).x;
	float b = grain(cell + vec2(41., 40.)).x;
	float c = grain(cell + vec2(40., 41.)).x;
	float d = grain(cell + 41.).x;
	float k = a - b - c + d;
	return vec3(a + (b - a) * u.x + (c - a) * u.y + k * u.x * u.y,
		du * vec2(b - a + k * u.y, c - a + k * u.x));
}

// Chapa amassada: dobras compridas e tortas, com a chapa curva entre uma e outra.
// xy é a inclinação e z a distância até a dobra mais próxima, em metros.
vec3 crumple(vec2 uv) {
	vec2 q = uv + .035 * sin(uv.yx * 19. + 1.3);
	vec3 wide = slope_of(q * 6.5);
	vec3 fine = slope_of(mat2(vec2(.8, .6), vec2(-.6, .8)) * q * 15.);
	float side = wide.x < .5 ? -1. : 1.;
	float other = fine.x < .5 ? -1. : 1.;
	vec2 tilt = side * wide.yz * 1.15 + other * (fine.yz * mat2(vec2(.8, .6), vec2(-.6, .8))) * .5;
	float far = abs(wide.x - .5) / max(length(wide.yz), .3) / 6.5;
	float near = abs(fine.x - .5) / max(length(fine.yz), .3) / 15.;
	return vec3(clamp(tilt, -1.6, 1.6), min(far, near * 1.6));
}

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
	float metal = 0.;
	float rough = .5;
	// Reflexo de frente: .5 é o de um plástico comum.
	float shine = .5;
	pearl = vec3(0.);
	grain_tilt = vec3(0.);
	if (kind == 0) {
		// O verniz fica por cima e reflete a rua. Embaixo, pigmento e alumínio.
		float grazing = 1. - clamp(dot(NORMAL, VIEW), 0., 1.);
		// O pigmento some no fundo do verniz: quem olha de lado vê mais reflexo que cor.
		color *= (.52 + .07 * fleck) * mix(1., .72, grazing);
		color = mix(vec3(dot(color, vec3(.299, .587, .114))), color, 1.08);
		rough = .03;
		shine = .92;
		// Casca de laranja: ondas de milímetros que entortam o reflexo de leve.
		vec3 bent = vec3(0., 0., 1.);
		float beaten = smoothstep(.05, .3, scar) * (1. - smoothstep(.01, .035, pixel));
		if (beaten > 0.) {
			bent = crumple(uv);
		}
		vec2 wave = vec2(sin(uv.x * 610. + 2.1 * sin(uv.y * 283.)), sin(uv.y * 557. + 1.8 * sin(uv.x * 331.)));
		wave *= .0016 * (1. - smoothstep(.001, .005, pixel));
		wave += bent.xy * .27 * beaten;
		vec3 across = axis.y > max(axis.x, axis.z) ? vec3(wave.x, 0., wave.y) :
			(axis.x > axis.z ? vec3(0., wave.y, wave.x) : vec3(wave, 0.));
		if (studio) {
			across = vec3(-across.z, across.y, across.x);
		}
		NORMAL = normalize(NORMAL + mat3(VIEW_MATRIX * MODEL_MATRIX) * across);
		pearl = mix(base_color.rgb, vec3(dot(base_color.rgb, vec3(.333))), .18) * (.55 + .5 * grazing);
		vec2 speck = floor(uv * 730.);
		grain_tilt = (grain(speck) - .5) * .62 * (1. - smoothstep(.0005, .003, pixel));
		float splash = max(0., 1. - abs(abs(panel.z) - 1.245) * 1.48);
		float grit = grain(floor(uv * 206.)).z;
		grit = mix(grit, .5, smoothstep(.001, .007, pixel));
		float dust = dirt * (.16 + .23 * splash) * (.29 + grit);
		dust *= 1. - smoothstep(.15, .51 + .31 * splash, panel.y);
		color = mix(color, vec3(.14, .104, .074), dust);
		rough += dust * .8;
		shine *= 1. - .7 * dust;
		pearl *= 1. - dust;
		// A coluna B do gerador compartilha a superfície de detalhes da pintura.
		if (abs(panel.x) > .55 && panel.y > .876 && panel.y < 1.361 && abs(panel.z - .39) < .049) {
			color = vec3(.009, .012, .016);
			rough = .2;
			shine = .5;
			pearl = vec3(0.);
		}
		if (scar > .01) {
			// A tinta aguenta amassar. Ela solta em lascas onde a pancada foi mais
			// forte e na quina dos vincos, com o fundo cinza aparecendo em volta do aço.
			float loose = cloudy(uv * 17.) * .55 + cloudy(uv * 47.) * .28 + cloudy(uv * 151.) * .17;
			float gone = loose - 1.02 + .5 * scar;
			float edge_m = (.001 + .006 * loose) * smoothstep(.42, .62, cloudy(uv * 31. + 9.));
			gone = max(gone, beaten * .09 * smoothstep(edge_m + pixel, edge_m * .3, bent.z) - .02);
			float primer = smoothstep(0., .012 + pixel, gone);
			float steel = smoothstep(.022, .05 + pixel, gone);
			float share = .5 * smoothstep(.08, .8, scar);
			float lines = max(scratches(uv, 130., .11, share, pixel),
				.8 * scratches(uv * mat2(vec2(.97, .24), vec2(-.24, .97)) + 3., 210., .06, share, pixel));
			primer = max(primer, lines * .75);
			// O aço exposto não é liso: traz as marcas do que raspou nele.
			float brushed = cloudy(vec2(uv.x * 23., uv.y * 420.));
			color = mix(color, vec3(.2, .195, .19), primer * .9);
			color = mix(color, vec3(.3, .295, .29) * (.75 + .4 * brushed), steel);
			metal = mix(metal, .85 * steel, primer);
			rough = mix(rough, mix(.6, .34 + .16 * brushed, steel), primer);
			shine = mix(shine, .4, primer);
			pearl *= 1. - primer;
			// Poeira de concreto e tinta moída embaçam o verniz em volta.
			float haze = .55 * smoothstep(.25, 1., scar) * smoothstep(.3, .75, loose + .15 * lines);
			color *= 1. - .35 * haze;
			rough = max(rough, .4 * haze);
		}
	} else if (kind == 1) {
		// Há uma chapa opaca sob o vidro do estudo. Reflexo sobre fundo fumê.
		color = vec3(.005, .012, .019);
		rough = .025;
		// Dois lados do vidro refletem, e a película por dentro também.
		shine = .85;
		int pane = axis.x > max(axis.y, axis.z) ? (panel.x < 0. ? 2 : 3) : (panel.z < .5 ? 0 : 1);
		vec4 crack = cracks[pane];
		if (crack.w > .5) {
			vec2 from = pane >= 2 ? panel.zy - crack.zy : (panel.xy - crack.xy) * vec2(1., 1.6);
			float broken = web(from, pixel);
			color = mix(color, vec3(.5, .55, .57), broken * .8);
			rough = mix(rough, .5, broken);
			shine *= 1. - .5 * broken;
		}
	} else if (kind == 2) {
		// Oito filetes já existem no GLB, à frente do vidro e atrás do limpador.
		bool wire = panel.z > 1.43 && panel.z < 1.68 && panel.y > 1.02 && abs(panel.x) < .46;
		color = wire ? vec3(.17, .061, .025) : vec3(.014, .016, .019);
		metal = wire ? .43 : 0.;
		rough = .55 - .3 * wetness;
	} else {
		color = vec3(.012, .013, .015) + vec3(.012, .009, .006) * dirt;
		rough = .81 - .32 * wetness + fleck * .11;
		metal = 0.;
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
		rough = mix(rough, .05, bead);
	}
	ALBEDO = color;
	ROUGHNESS = rough;
	METALLIC = metal;
	SPECULAR = shine;
	polish = shine;
}

float lobe(float nh, float rough) {
	float a = rough * rough;
	float d = nh * nh * (a * a - 1.) + 1.;
	return a * a / (PI * d * d);
}

// O verniz devolve um reflexo nítido, sem cor. O que passa por ele acende o
// pigmento e os grãos de alumínio, cada um virado para um lado.
void light() {
	float facing = clamp(dot(NORMAL, LIGHT), 0., 1.);
	vec3 halfway = normalize(LIGHT + VIEW);
	float towards = clamp(dot(LIGHT, halfway), 0., 1.);
	float nh = clamp(dot(NORMAL, halfway), 0., 1.);
	float bare = .16 * polish * polish;
	vec3 mirror = mix(vec3(bare), ALBEDO, METALLIC);
	vec3 fresnel = mirror + (1. - mirror) * pow(1. - towards, 5.);
	float reach = .25 / max(towards * towards, .08);
	vec3 power = LIGHT_COLOR * ATTENUATION * facing;
	// Uma lâmpada tem tamanho: o brilho dela nunca é um ponto.
	SPECULAR_LIGHT += power * fresnel * lobe(nh, max(ROUGHNESS, .13)) * reach * SPECULAR_AMOUNT;
	vec3 under = power * (1. - fresnel);
	DIFFUSE_LIGHT += under * (1. - METALLIC) / PI;
	vec3 grains = normalize(NORMAL + grain_tilt);
	float spark = lobe(clamp(dot(grains, halfway), 0., 1.), .36) * .55 + lobe(clamp(dot(grains, halfway), 0., 1.), .17) * .1;
	SPECULAR_LIGHT += under * pearl * spark * reach * min(SPECULAR_AMOUNT * 2., 1.);
}
