// The houses that stand beside the famous ones, by their number in
// tools/osm-import/src/landmarks/neighbours.rs less FIRST_NEIGHBOUR: change both
// together. Tones and measures from photographs that were only looked at.
const int FIRST_NEIGHBOUR = 64;
const int NEIGHBOURS = 10;

vec3 neighbour_tone(int which) {
	const vec3 STONE[NEIGHBOURS] = {
		// Edifício Alexandre Mackenzie, João Brícola (tower and foot), Esplanada and
		// the wing behind it.
		vec3(0.400, 0.340, 0.275), vec3(0.270, 0.245, 0.210), vec3(0.262, 0.238, 0.205), vec3(0.500, 0.460, 0.385),
		vec3(0.470, 0.435, 0.365),
		// CBI Esplanada, the glass one of Barão de Itapetininga, Glória, Palácio do Comércio
		// (tower and foot).
		vec3(0.450, 0.440, 0.415), vec3(0.520, 0.525, 0.530), vec3(0.430, 0.375, 0.285), vec3(0.480, 0.490, 0.485),
		vec3(0.460, 0.470, 0.465)
	};
	return STONE[clamp(which - FIRST_NEIGHBOUR, 0, NEIGHBOURS - 1)];
}
