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

vec3 neighbour_tone_stone(int i) {
	// Edifício Alexandre Mackenzie, João Brícola (tower and foot), Esplanada and
	// the wing behind it.
	vec3 found = vec3(0.400, 0.340, 0.275);
	found = i == 1 ? vec3(0.270, 0.245, 0.210) : found;
	found = i == 2 ? vec3(0.262, 0.238, 0.205) : found;
	found = i == 3 ? vec3(0.500, 0.460, 0.385) : found;
	found = i == 4 ? vec3(0.470, 0.435, 0.365) : found;
	// CBI Esplanada, the glass one of Barão de Itapetininga, Glória, Palácio do Comércio
	// (tower and foot).
	found = i == 5 ? vec3(0.450, 0.440, 0.415) : found;
	found = i == 6 ? vec3(0.520, 0.525, 0.530) : found;
	found = i == 7 ? vec3(0.430, 0.375, 0.285) : found;
	found = i == 8 ? vec3(0.480, 0.490, 0.485) : found;
	found = i == 9 ? vec3(0.460, 0.470, 0.465) : found;
	// Round Praça da Sé, from the ochre house to those of Pátio do Colégio.
	found = i == 10 ? vec3(0.395, 0.320, 0.205) : found;
	found = i == 11 ? vec3(0.400, 0.355, 0.280) : found;
	found = i == 12 ? vec3(0.275, 0.262, 0.235) : found;
	found = i == 13 ? vec3(0.300, 0.282, 0.250) : found;
	found = i == 14 ? vec3(0.400, 0.345, 0.250) : found;
	found = i == 15 ? vec3(0.285, 0.272, 0.245) : found;
	found = i == 16 ? vec3(0.185, 0.180, 0.160) : found;
	found = i == 17 ? vec3(0.470, 0.460, 0.430) : found;
	found = i == 18 ? vec3(0.430, 0.345, 0.240) : found;
	found = i == 19 ? vec3(0.440, 0.390, 0.300) : found;
	found = i == 20 ? vec3(0.330, 0.268, 0.180) : found;
	found = i == 21 ? vec3(0.410, 0.380, 0.320) : found;
	found = i == 22 ? vec3(0.150, 0.148, 0.135) : found;
	found = i == 23 ? vec3(0.345, 0.315, 0.255) : found;
	found = i == 24 ? vec3(0.375, 0.335, 0.262) : found;
	found = i == 25 ? vec3(0.235, 0.195, 0.152) : found;
	found = i == 26 ? vec3(0.560, 0.385, 0.272) : found;
	found = i == 27 ? vec3(0.545, 0.380, 0.272) : found;
	found = i == 28 ? vec3(0.330, 0.285, 0.215) : found;
	found = i == 29 ? vec3(0.092, 0.088, 0.080) : found;
	found = i == 30 ? vec3(0.560, 0.470, 0.300) : found;
	// Renata Sampaio Ferreira, by the Copan.
	found = i == 31 ? vec3(0.440, 0.425, 0.385) : found;
	// Round Praça Antônio Prado: Banco de São Paulo, the round balconies of Rua São
	// Bento, the round corner of Rua Quinze and the exchange.
	found = i == 32 ? vec3(0.520, 0.500, 0.440) : found;
	found = i == 33 ? vec3(0.420, 0.355, 0.255) : found;
	found = i == 34 ? vec3(0.360, 0.325, 0.262) : found;
	found = i == 35 ? vec3(0.455, 0.420, 0.350) : found;
	// Rua Mauá and the offices of the railway, by Estação da Luz.
	found = i == 36 ? vec3(0.450, 0.410, 0.320) : found;
	found = i == 37 ? vec3(0.430, 0.350, 0.220) : found;
	return found;
}

vec3 neighbour_tone(int which) {
	return neighbour_tone_stone(neighbour_row(which));
}
