shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_schlick_ggx;

uniform bool studio;
uniform int kind;
uniform vec4 base_color : source_color;
uniform float wetness;
uniform float dirt;
// Onde cada vidro trincou, com w = 1 se quebrado: frente, traseiro, portas.
uniform vec4 cracks[4];
// Acabamento da pintura: 0 de fábrica, 1 metálico, 2 perolado, 3 candy,
// 4 camaleão, 5 acetinado, 6 fosco, 7 escovado, 8 carbono, 9 cromado.
uniform int coat;
uniform vec4 second_color : source_color;
// Folha do envelopamento: vermelho leva a segunda cor, verde leva a tinta das
// letras. Lado em cima, teto e capô no meio, frente e traseira embaixo.
uniform sampler2D wrap : filter_linear_mipmap_anisotropic, repeat_disable, hint_default_black;
uniform bool wrapped;
// Onde há número na porta: z, y e raio. Do lado direito ele não espelha.
uniform vec3 number_at;
// Película: 0 vidro do estudo, 1 de fábrica, 2 a 4 cada vez mais escura,
// 5 espelhada, 6 arco-íris.
uniform int film;
// Medidas do carro, em metros. O padrão é o Hatch 03. Outro carro traz as dele no
// GLB, em `extras.surface` do nó Body.
// Eixos: onde a roda joga lama na lata.
uniform vec2 axles = vec2(-1.245, 1.245);
// Coluna preta entre as portas, na malha da pintura: y de baixo, y de cima, z e meia
// largura. Zero quando a malha já traz a coluna em outro material.
uniform vec4 post = vec4(.876, 1.361, .39, .049);
// Fios do vidro de trás: z do primeiro, z do último, meia largura e passo.
uniform vec4 defogger = vec4(1.42, 1.68, .44, .032);
// O Hatch 03 repete os fios em relevo, no material do acabamento.
uniform bool raised_wires = true;
// Encostos vistos pelo vidro: z da frente, z de trás, x e altura da cabeça.
uniform vec4 seats = vec4(.34, 1.2, .36, 1.135);
// Quais ainda estão no carro: o do motorista, o do carona e o de trás.
uniform vec3 seated = vec3(1.);
// Janela do lado de lá: y de baixo, y de cima, z da frente e z de trás.
uniform vec4 far_window = vec4(.9, 1.34, -.75, 1.6);
// z da coluna dessa janela e x da parede.
uniform vec2 far_post = vec2(.42, .74);
// Folha do envelopamento no carro: z de onde começa e quantos metros cobre.
uniform vec2 sheet = vec2(-2.1, 4.);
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

// Cor pura de um matiz de 0 a 1.
vec3 hue(float h) {
	return clamp(abs(fract(h + vec3(0., 2. / 3., 1. / 3.)) * 6. - 3.) - 1., 0., 1.);
}

vec2 read_wrap(vec3 at, vec3 axis) {
	float along = (at.z - sheet.x) / sheet.y;
	if (axis.x > max(axis.y, axis.z)) {
		if (at.x > 0. && distance(at.zy, number_at.xy) < number_at.z) {
			along = (2. * number_at.x - at.z - sheet.x) / sheet.y;
		}
		return vec2(along, (1.5 - at.y) / sheet.y);
	}
	if (axis.y > axis.z) {
		return vec2(along, .35 + (at.x + .9) / sheet.y);
	}
	// Frente e traseira dividem a última faixa, a dois terços do tamanho.
	float half_sheet = at.z < 0. ? 0. : .5;
	float across = at.z < 0. ? .95 - at.x : .95 + at.x;
	return vec2(half_sheet + clamp(across / 1.9, .004, .996) * .5, .8 + (1.5 - at.y) / 1.4 * .2);
}

// Sarja 2x2 de carbono. xy é a inclinação do fio e z, quão claro ele é.
vec3 weave(vec2 uv, float pixel) {
	vec2 q = uv / .0052;
	vec2 cell = floor(q);
	vec2 f = fract(q) - .5;
	bool over = mod(cell.x + cell.y, 4.) < 2.;
	float near = 1. - smoothstep(.0012, .0045, pixel);
	vec2 tilt = over ? vec2(f.x * .9, f.y * .22) : vec2(f.x * .22, f.y * .9);
	float edge = over ? abs(f.x) : abs(f.y);
	return vec3(tilt * near, mix(.62, (over ? .85 : .5) * (1. - .55 * smoothstep(.32, .5, edge)), near));
}

// O que se vê por dentro do vidro: bancos, encostos e a claridade do outro lado.
vec3 cabin_behind(vec3 at, vec3 way) {
	float light = .035;
	float seen = 1.;
	for (int row = 0; row < 2; row++) {
		float depth = row == 0 ? seats.x : seats.y;
		float reach = (depth - at.z) / (abs(way.z) < 1e-4 ? 1e-4 : way.z);
		if (reach <= 0.) {
			continue;
		}
		vec3 q = at + way * reach;
		float across = abs(abs(q.x) - seats.z);
		// Encosto que afina para cima e apoio de cabeça, com os cantos redondos.
		vec2 head = abs(vec2(across, q.y - seats.w)) - vec2(.085, .035);
		float rest = length(max(head, 0.)) - .042;
		float wide = (row == 0 ? .2 : .3) - .12 * smoothstep(.7, 1.05, q.y - seats.w + 1.135);
		vec2 trunk = vec2(across - wide, q.y - seats.w + .175);
		float back = length(max(trunk, 0.)) - .06;
		float shape = 1. - smoothstep(-.004, .012, min(rest, back));
		shape *= row == 1 ? seated.z : (q.x < 0. ? seated.x : seated.y);
		shape *= step(abs(q.x), far_post.y) * step(q.y, far_window.y + .02);
		light = mix(light, row == 0 ? .02 : .013, shape * seen);
		seen *= 1. - shape;
	}
	// Pela janela do lado de lá entra a luz da rua.
	float far = ((way.x > 0. ? far_post.y : -far_post.y) - at.x) / (abs(way.x) < 1e-4 ? 1e-4 : way.x);
	vec3 q = at + way * far;
	float pane = smoothstep(far_window.x, far_window.x + .03, q.y) * smoothstep(far_window.y, far_window.y - .04, q.y);
	pane *= smoothstep(far_window.z, far_window.z + .15, q.z) * smoothstep(far_window.w, far_window.w - .1, q.z);
	pane *= smoothstep(.05, .07, abs(q.z - far_post.x));
	return vec3(.9, 1., .96) * (light + .13 * pane * seen);
}

void fragment() {
	if (!FRONT_FACING) {
		// Na beirada da silhueta aparece um fio do avesso da chapa. O avesso olha
		// para dentro do carro e saía preto, em pontinhos por todo o contorno.
		float away = -dot(NORMAL, VIEW);
		if (away > -.3) {
			NORMAL = normalize(-NORMAL + VIEW * max(.02 - away, 0.));
		}
	}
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
		vec3 tone = base_color.rgb;
		if (wrapped) {
			vec2 mask = textureLod(wrap, read_wrap(panel, axis), log2(max(pixel * 2048. / sheet.y, 1.))).rg;
			// A folha tem 2 mm por ponto: apertar a borda deixa o corte de vinil.
			float soft = clamp(pixel * 260., .06, .5);
			mask = smoothstep(vec2(.5 - soft), vec2(.5 + soft), mask);
			tone = mix(tone, second_color.rgb, mask.r);
			float bright = dot(tone, vec3(.299, .587, .114));
			tone = mix(tone, bright > .18 ? vec3(.012) : vec3(.83), mask.g);
		}
		if (coat == 4) {
			// O camaleão vai da primeira à segunda cor conforme o ângulo.
			vec3 turned = mix(tone, second_color.rgb, smoothstep(.1, .62, grazing));
			float loud = max(turned.r, max(turned.g, turned.b));
			tone = mix(turned, turned * turned / max(loud, .04) * 1.15, .5);
		}
		color = tone;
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
		mat3 to_view = mat3(VIEW_MATRIX * MODEL_MATRIX);
		vec3 smooth_normal = NORMAL;
		NORMAL = normalize(NORMAL + to_view * across);
		pearl = mix(tone, vec3(dot(tone, vec3(.333))), .18) * (.55 + .5 * grazing);
		vec2 speck = floor(uv * 730.);
		grain_tilt = (grain(speck) - .5) * .62 * (1. - smoothstep(.0005, .003, pixel));
		if (coat != 0) {
			float close = 1. - smoothstep(.0006, .0034, pixel);
			vec2 cell = floor(uv * 470.);
			vec3 flake = grain(cell + 11.);
			vec3 turned = vec3(0.);
			vec2 lean = vec2(0.);
			if (coat == 1) {
				// Alumínio graúdo: cada escama acende num ângulo.
				color = tone * (.42 + .22 * (flake.x - .5) * close);
				pearl = mix(tone, vec3(dot(tone, vec3(.333)) + .1), .42) * (1.25 + .5 * grazing);
				grain_tilt = (flake - .5) * 1.05 * close;
			} else if (coat == 2) {
				// Pérola: o fundo é a primeira cor e o brilho puxa para a segunda.
				color = mix(tone, vec3(1.), .06) * mix(.72, .5, grazing);
				pearl = mix(mix(tone, vec3(.9), .35), second_color.rgb * 1.5, smoothstep(.05, .55, grazing)) * 1.15;
				grain_tilt *= .5;
			} else if (coat == 3) {
				// Candy: verniz colorido sobre prata, fundo no reflexo e escuro na borda.
				vec3 dye = pow(max(tone, vec3(.004)), vec3(1.35));
				color = dye * mix(.9, .22, smoothstep(.05, .8, grazing));
				pearl = dye * 4.2 * mix(1., .3, grazing);
				grain_tilt = (flake - .5) * .5 * close;
			} else if (coat == 4) {
				color = tone * .3;
				pearl = tone * 2.1;
				grain_tilt *= .4;
			} else if (coat == 5) {
				color = tone * .82;
				rough = .3;
				shine = .52;
				pearl *= .75;
			} else if (coat == 6) {
				color = tone * .95;
				rough = .68;
				shine = .3;
				pearl = vec3(0.);
			} else if (coat == 7) {
				// Riscos finos no sentido do carro, como alumínio passado na lixa.
				float line = grain(vec2(floor(uv.y * 1900.), floor(uv.x * 7. + 3. * grain(vec2(floor(uv.y * 1900.), 7.)).x))).x - .5;
				float broad = cloudy(vec2(uv.x * 3., uv.y * 260.)) - .5;
				line = line * (1. - smoothstep(.0003, .0016, pixel)) + broad * (1. - smoothstep(.002, .01, pixel));
				color = mix(tone, vec3(.62), .22) * (.88 + .3 * line);
				metal = .92;
				rough = .36 + .1 * line;
				shine = .6;
				pearl = vec3(0.);
				lean = vec2(0., line * .16);
			} else if (coat == 8) {
				vec3 cloth = weave(uv, pixel);
				color = mix(vec3(.05), tone * .14, .45) * cloth.z;
				pearl = vec3(.16) * cloth.z;
				lean = vec2(0.);
				grain_tilt = axis.y > max(axis.x, axis.z) ? vec3(cloth.x, 0., cloth.y) :
					(axis.x > axis.z ? vec3(0., cloth.y, cloth.x) : vec3(cloth.xy, 0.));
				grain_tilt = to_view * grain_tilt;
			} else if (coat == 9) {
				color = mix(vec3(.86, .88, .9), tone, .55);
				metal = 1.;
				rough = .045;
				pearl = vec3(0.);
			}
			if (lean.y != 0.) {
				turned = axis.y > max(axis.x, axis.z) ? vec3(lean.y, 0., 0.) : vec3(0., lean.y, 0.);
				NORMAL = normalize(NORMAL + to_view * turned);
			}
			if (coat == 5 || coat == 6) {
				// Sem verniz não há casca de laranja: o fosco é liso.
				NORMAL = normalize(mix(smooth_normal, NORMAL, beaten));
			}
		}
		float splash = max(0., 1. - min(abs(panel.z - axles.x), abs(panel.z - axles.y)) * 1.48);
		float grit = grain(floor(uv * 206.)).z;
		grit = mix(grit, .5, smoothstep(.001, .007, pixel));
		float dust = dirt * (.16 + .23 * splash) * (.29 + grit);
		dust *= 1. - smoothstep(.15, .51 + .31 * splash, panel.y);
		color = mix(color, vec3(.14, .104, .074), dust);
		rough += dust * .8;
		shine *= 1. - .7 * dust;
		pearl *= 1. - dust;
		// A coluna B do gerador compartilha a superfície de detalhes da pintura.
		if (abs(panel.x) > .55 && panel.y > post.x && panel.y < post.y && abs(panel.z - post.z) < post.w) {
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
		if (film > 0) {
			vec3 eye = (inverse(MODEL_MATRIX) * INV_VIEW_MATRIX * vec4(VERTEX, 1.)).xyz;
			vec3 from = (inverse(MODEL_MATRIX) * vec4(CAMERA_POSITION_WORLD, 1.)).xyz;
			vec3 room = cabin_behind(eye, normalize(eye - from));
			float clear = film == 1 ? 1. : film == 2 ? .55 : film == 3 ? .2 : film == 4 ? .02 : .0;
			color = mix(vec3(.003, .004, .005), room, clear);
			float slant = 1. - clamp(dot(NORMAL, VIEW), 0., 1.);
			if (film == 5) {
				color = vec3(.5, .54, .58);
				metal = .95;
				rough = .05;
			} else if (film == 6) {
				color = mix(vec3(.4), hue(.62 + .75 * slant + .1 * panel.y), .72) * .62;
				metal = .92;
				rough = .06;
			}
		}
		if (!studio && panel.z > defogger.x && panel.z < defogger.y && abs(panel.x) < defogger.z) {
			// Os oito fios do desembaçador. Longe, somem aos poucos em vez de piscar.
			float across = fwidth(panel.z);
			float apart = abs(fract((panel.z - defogger.x) / defogger.w) - .5) * defogger.w;
			float thread = 1. - smoothstep(.0006, .0006 + across, apart);
			thread *= clamp(.0024 / across, 0., 1.) * smoothstep(defogger.z, defogger.z - .01, abs(panel.x));
			color = mix(color, vec3(.17, .061, .025), thread * .7);
		}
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
		bool wire = raised_wires && panel.z > 1.43 && panel.z < 1.68 && panel.y > 1.02 && abs(panel.x) < .46;
		color = wire ? vec3(.17, .061, .025) : vec3(.014, .016, .019);
		metal = wire ? .43 : 0.;
		rough = .55 - .3 * wetness;
	} else if (kind == 4) {
		vec3 cloth = weave(uv, pixel);
		color = vec3(.045, .047, .05) * cloth.z;
		pearl = vec3(.17) * cloth.z;
		grain_tilt = axis.y > max(axis.x, axis.z) ? vec3(cloth.x, 0., cloth.y) :
			(axis.x > axis.z ? vec3(0., cloth.y, cloth.x) : vec3(cloth.xy, 0.));
		grain_tilt = mat3(VIEW_MATRIX * MODEL_MATRIX) * grain_tilt;
		rough = .05;
		shine = .85;
	} else if (kind == 5) {
		// Tela de colmeia: arame escuro na frente de um fundo quase preto.
		vec2 q = uv / .021;
		vec2 a = mod(q, vec2(1., 1.732)) - vec2(.5, .866);
		vec2 b = mod(q - vec2(.5, .866), vec2(1., 1.732)) - vec2(.5, .866);
		vec2 hole = abs(dot(a, a) < dot(b, b) ? a : b);
		float rim = .5 - max(hole.x, dot(hole, vec2(.5, .866)));
		float soft = max(pixel / .021, .02);
		float wire = mix(1. - smoothstep(.07 - soft * .5, .07 + soft * .5, rim), .27, smoothstep(.25, .7, soft));
		color = mix(vec3(.0025), vec3(.055, .058, .062), wire);
		rough = mix(.95, .42, wire);
		shine = mix(.05, .5, wire);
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
	// Uma lâmpada tem tamanho: o brilho dela nunca é um ponto. O sol é bem menor no
	// céu, e com o mesmo tamanho virava uma bola branca no vidro.
	float least = LIGHT_IS_DIRECTIONAL ? .045 : .13;
	SPECULAR_LIGHT += power * fresnel * lobe(nh, max(ROUGHNESS, least)) * reach * SPECULAR_AMOUNT;
	vec3 under = power * (1. - fresnel);
	DIFFUSE_LIGHT += under * (1. - METALLIC) / PI;
	vec3 grains = normalize(NORMAL + grain_tilt);
	float spark = lobe(clamp(dot(grains, halfway), 0., 1.), .36) * .55 + lobe(clamp(dot(grains, halfway), 0., 1.), .17) * .1;
	SPECULAR_LIGHT += under * pearl * spark * reach * min(SPECULAR_AMOUNT * 2., 1.);
}
