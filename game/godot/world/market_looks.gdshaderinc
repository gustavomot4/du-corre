// Stone, glass, slate and copper of the Mercado Municipal, the ones of
// `landmarks/market.rs`: `detail` of `Trim::Ashlar` from 72 on. Change both together.
// For trim.gdshader, after `hash`, `noise` and `lines`.

const int FIRST_MARKET = 72;
const int MARKET_STONE = 72;
const int MARKET_BANDED = 73;
const int MARKET_LEADED = 74;
const int MARKET_SLATE = 75;

vec3 market_skin(int finish, vec2 m, float stain, float pixel, out float shine, out float sunk, out vec3 lit) {
	shine = 0.84;
	sunk = 0.0;
	lit = vec3(0.0);
	float soot = mix(stain, 1.0, 0.40);
	float run = 0.85 + 0.20 * noise(vec2(m.x * 1.2, m.y * 0.08)) + 0.07 * noise(m * 2.2);
	const vec3 FLOOD = vec3(1.0, 0.76, 0.45);
	if (finish == MARKET_STONE || finish == MARKET_BANDED) {
		vec3 stone = vec3(0.470, 0.335, 0.186) * run * soot;
		bool banded = finish == MARKET_BANDED;
		float groove = lines(m.y, banded ? 0.64 : 1.28, banded ? 0.042 : 0.007, pixel);
		sunk = (banded ? 0.040 : 0.003) * groove;
		stone *= 1.0 - (banded ? 0.48 : 0.12) * groove;
		lit = stone * FLOOD * (banded ? 0.28 : 0.34);
		return stone;
	}
	if (finish == MARKET_LEADED) {
		// Small panes in lead. Stained glass is only seen from inside, or at night.
		vec2 cell = vec2(0.44, 0.50);
		float bar = max(lines(m.x, cell.x, 0.030, pixel), lines(m.y, cell.y, 0.030, pixel));
		vec2 c = floor(m / cell);
		vec3 pane = vec3(0.060, 0.064, 0.062) * (0.6 + 0.8 * hash(c + 3.0));
		shine = mix(0.16, 0.6, bar);
		float luck = hash(floor(m / vec2(0.88, 1.0)) + 17.0);
		vec3 stained = luck < 0.35 ? vec3(0.90, 0.62, 0.20) : (luck < 0.60 ? vec3(0.30, 0.62, 0.30) : (luck < 0.82 ? vec3(0.86, 0.82, 0.62) : vec3(0.28, 0.46, 0.78)));
		lit = stained * 0.55 * (1.0 - bar);
		return mix(pane, vec3(0.070, 0.068, 0.062), bar);
	}
	if (finish == MARKET_SLATE) {
		vec2 c = m / vec2(0.34, 0.26);
		c.x += 0.5 * mod(floor(c.y), 2.0);
		float seen = 1.0 - smoothstep(0.04, 0.16, pixel);
		vec2 rim = (0.5 - abs(fract(c) - 0.5)) * vec2(0.34, 0.26);
		float gap = seen * (1.0 - smoothstep(0.008, 0.020 + pixel, min(rim.x, rim.y)));
		vec3 slate = mix(vec3(0.105, 0.110, 0.108), vec3(0.185, 0.188, 0.180), mix(0.5, hash(floor(c)), seen));
		slate = mix(slate, vec3(0.150, 0.160, 0.110), 0.35 * smoothstep(0.55, 0.85, noise(m * 0.5)));
		sunk = 0.010 * gap;
		lit = slate * FLOOD * 0.18;
		return slate * (1.0 - 0.5 * gap);
	}
	// Copper that turned green long ago, and is brown where it still is not.
	vec3 copper = mix(vec3(0.165, 0.420, 0.330), vec3(0.260, 0.520, 0.420), noise(m * 1.6));
	copper = mix(copper, vec3(0.210, 0.130, 0.085), 0.55 * smoothstep(0.62, 0.90, noise(m * 0.7 + 9.0)));
	shine = 0.62;
	lit = copper * FLOOD * 0.16;
	return copper;
}
