shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_schlick_ggx;

uniform bool studio;
uniform int kind;
uniform vec4 levels; // Farol, lanterna, freio, ré.
uniform int turn;
// Lâmpadas quebradas: frente esquerda e direita, traseira esquerda e direita.
uniform vec4 broken;
// 0 de fábrica. Faróis: 1 máscara negra, 2 amarelo, 3 xenon, 4 anel de luz.
// Lanternas: 1 fumê, 2 cristal, 3 LED.
uniform int style;
// Medidas do carro, em metros. O padrão é o Hatch 03. Outro carro traz as dele no
// GLB, em `extras.optics` do nó Body.
// x que separa a ré, para dentro, da seta, para fora.
uniform float split = .594;
// x e y do canhão do farol, e o raio do anel de luz em volta dele.
uniform vec3 bulb = vec3(.589, .621, .066);
// x e y da lâmpada da seta, quando ela mora no farol.
uniform vec2 blinker_bulb = vec2(.701, .589);
varying vec3 panel;

void vertex() {
	panel = studio ? vec3(VERTEX.z, VERTEX.y, -VERTEX.x - .095) : VERTEX;
}

void fragment() {
	float side = abs(panel.x);
	float signal_on = float(turn == 2 || (turn != 0 && float(turn) * panel.x > 0.0));
	// Prismas no verso das lentes. Filtrar os sulcos menores que um pixel.
	vec2 uv = vec2(side * 85.0, (panel.y - panel.z * .46) * 104.0);
	vec2 ribs = cos(uv * TAU) * (1.0 - smoothstep(vec2(.15), vec2(.68), fwidth(uv)));
	float prism = .87 + .16 * ribs.x + .18 * ribs.y + .14 * ribs.x * ribs.y;
	vec3 amber = vec3(1., .26, .006);
	vec3 red = vec3(1., .009, .005);
	vec3 white = vec3(1., .92, .79);
	vec3 tint = vec3(.34, .38, .43);
	vec3 glow = vec3(0.);
	float metal = .27;
	float rough = .22;
	if (kind == 0 || kind == 1) {
		bool center = side < .28;
		bool reflector = panel.y < .62;
		float running = center || reflector ? 0. : levels.y;
		float stop = kind == 1 ? levels.z : 0.;
		tint = vec3(.32, .004, .009) * (kind == 1 ? 1.24 : .75);
		glow = red * (.31 * running + 3.6 * stop);
		glow += vec3(1., .115, .037) * stop * pow(max(0., prism - .65), 2.);
		if (style == 1) {
			tint *= .16;
			glow *= .62;
		} else if (style == 2) {
			tint = vec3(.5, .47, .47);
		} else if (style == 3) {
			// Pontos de LED em fileiras, acesos contra um fundo escuro.
			vec2 dots = vec2(side * 58., (panel.y - panel.z * .46) * 58.);
			float dot_size = max(fwidth(dots.x), fwidth(dots.y));
			float lit = 1. - smoothstep(.2, .34 + dot_size, length(fract(dots) - .5));
			lit = mix(lit, .26, smoothstep(.35, .9, dot_size));
			tint = mix(vec3(.03, .004, .006), vec3(.4, .01, .012), lit);
			glow = red * (running * 2.4 + stop * 11.) * lit;
		}
	} else if (kind == 2) {
		// Ré na metade interna, seta âmbar na externa, em ambos os GLBs.
		float outer = smoothstep(split - .002, split + .002, side);
		tint = mix(vec3(.44, .49, .53), vec3(.45, .145, .017), outer);
		tint *= .48 + .52 * smoothstep(0., .003, abs(side - split));
		if (style == 1) {
			tint *= .2;
		} else if (style == 2) {
			tint = vec3(.52) * (.6 + .4 * smoothstep(0., .003, abs(side - split)));
		} else if (style == 3) {
			tint *= .45;
		}
		glow = mix(vec3(.89, .96, 1.) * levels.w * 4.3, amber * signal_on * 5., outer);
	} else if (kind == 3) {
		tint = amber * .6;
		glow = amber * signal_on * 6.;
	} else if (kind == 4) {
		if (style == 2) {
			white = vec3(1., .72, .16);
		} else if (style == 3 || style == 4) {
			white = vec3(.78, .9, 1.);
		}
		tint = white;
		glow = white * levels.x * 13.;
	} else {
		metal = .91;
		rough = .15;
		tint = kind == 6 ? vec3(.45, .47, .49) : vec3(.14, .16, .19);
		if (panel.z < -1.57 && panel.y > .52) {
			if (kind == 5 && style > 0) {
				if (style == 1) {
					tint = vec3(.012, .013, .015);
					metal = .3;
				} else if (style == 2) {
					white = vec3(1., .68, .12);
					tint = vec3(.2, .15, .05);
				} else {
					white = vec3(.74, .88, 1.);
				}
				if (style == 4) {
					tint = vec3(.02, .022, .026);
					metal = .4;
					// O anel fica aceso até de dia, em volta do canhão.
					float ring = abs(length(vec2(side, panel.y) - bulb.xy) - bulb.z);
					glow += vec3(.82, .92, 1.) * (1. - smoothstep(.003, .0075, ring)) * 5.5;
				}
			}
			vec2 offset = vec2(side, panel.y) - bulb.xy;
			float cup = 1.0 - smoothstep(.02, .092, length(offset));
			float blinker = 1.0 - smoothstep(.015, .049, length(vec2(side, panel.y) - blinker_bulb));
			glow += white * levels.x * (.19 + 3.2 * cup) + amber * signal_on * 3.3 * blinker;
		}
	}
	bool left = panel.x < 0.;
	float dead = panel.z < 0. ? (left ? broken.x : broken.y) : (left ? broken.z : broken.w);
	if (dead > .5 && side > .28) {
		// Lente estilhaçada: cacos em ângulos diferentes e buracos escuros.
		vec2 lens = vec2(panel.y * 61. + panel.x * 23., panel.x * 47. - panel.y * 31.);
		vec2 shard = floor(lens + .8 * sin(lens.yx * 1.7 + 2.) + .5 * sin(lens * 3.9));
		float bit = fract(sin(dot(shard, vec2(12.99, 78.23))) * 43758.5);
		glow = vec3(0.);
		tint = mix(tint * (.35 + .9 * bit), vec3(.012), step(.66, bit));
		metal *= .4;
		rough = .35 + .4 * bit;
	}
	ALBEDO = tint * (kind <= 3 ? prism : 1.);
	METALLIC = metal;
	ROUGHNESS = rough;
	CLEARCOAT = kind <= 3 ? .84 : 0.;
	CLEARCOAT_ROUGHNESS = .13;
	EMISSION = glow * prism;
}
