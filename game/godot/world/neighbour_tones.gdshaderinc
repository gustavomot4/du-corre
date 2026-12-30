// The houses that stand beside the famous ones, by their number in
// tools/osm-import/src/landmarks/neighbours.rs less FIRST_NEIGHBOUR: change both
// together. Tones and measures from photographs that were only looked at.
const int FIRST_NEIGHBOUR = 64;
const int NEIGHBOURS = 38;
// The numbers after the first 32 go on from here: monuments and offices lie between.
const int SECOND_NEIGHBOUR = 176;

bool is_neighbour(int seed) {
	return seed >= SECOND_NEIGHBOUR || (seed >= FIRST_NEIGHBOUR && seed < FIRST_NEIGHBOUR + 32);
}

int neighbour_row(int seed) {
	return clamp(seed >= SECOND_NEIGHBOUR ? seed - SECOND_NEIGHBOUR + 32 : seed - FIRST_NEIGHBOUR, 0, NEIGHBOURS - 1);
}

vec3 neighbour_tone(int which) {
	const vec3 STONE[NEIGHBOURS] = {
		// Edifício Alexandre Mackenzie, João Brícola (tower and foot), Esplanada and
		// the wing behind it.
		vec3(0.400, 0.340, 0.275), vec3(0.270, 0.245, 0.210), vec3(0.262, 0.238, 0.205), vec3(0.500, 0.460, 0.385),
		vec3(0.470, 0.435, 0.365),
		// CBI Esplanada, the glass one of Barão de Itapetininga, Glória, Palácio do Comércio
		// (tower and foot).
		vec3(0.450, 0.440, 0.415), vec3(0.520, 0.525, 0.530), vec3(0.430, 0.375, 0.285), vec3(0.480, 0.490, 0.485),
		vec3(0.460, 0.470, 0.465),
		// Round Praça da Sé, from the ochre house to those of Pátio do Colégio.
		vec3(0.395, 0.320, 0.205), vec3(0.400, 0.355, 0.280), vec3(0.275, 0.262, 0.235), vec3(0.300, 0.282, 0.250),
		vec3(0.400, 0.345, 0.250), vec3(0.285, 0.272, 0.245), vec3(0.185, 0.180, 0.160), vec3(0.470, 0.460, 0.430),
		vec3(0.430, 0.345, 0.240), vec3(0.440, 0.390, 0.300), vec3(0.330, 0.268, 0.180),
		vec3(0.410, 0.380, 0.320), vec3(0.150, 0.148, 0.135), vec3(0.345, 0.315, 0.255),
		vec3(0.375, 0.335, 0.262), vec3(0.235, 0.195, 0.152),
		vec3(0.560, 0.385, 0.272), vec3(0.545, 0.380, 0.272), vec3(0.330, 0.285, 0.215), vec3(0.092, 0.088, 0.080),
		vec3(0.560, 0.470, 0.300),
		// Renata Sampaio Ferreira, by the Copan.
		vec3(0.440, 0.425, 0.385),
		// Round Praça Antônio Prado: Banco de São Paulo, the round balconies of Rua São
		// Bento, the round corner of Rua Quinze and the exchange.
		vec3(0.520, 0.500, 0.440), vec3(0.420, 0.355, 0.255), vec3(0.360, 0.325, 0.262), vec3(0.455, 0.420, 0.350),
		// Rua Mauá and the offices of the railway, by Estação da Luz.
		vec3(0.450, 0.410, 0.320), vec3(0.430, 0.350, 0.220)
	};
	return STONE[neighbour_row(which)];
}
