// The sorts of ordinary building, over the five ways to build each kind: what they
// are for, their tones and their balconies. The counterpart of
// tools/osm-import/src/typology.rs: change both together. Included by
// building_style.gdshaderinc; what the walls look like is in
// typology_looks.gdshaderinc. A wall says in g one of three codes and in the first
// three bits of its seed which of eight it is; the other five are its variant.
const int FIRST_TYPE_CODE = 9;
const int T_GABLE = 0;
const int T_ROW = 1;
const int T_PALACETE = 2;
const int T_SELF_BUILT = 3;
const int T_MODERN = 4;
const int T_SEVENTIES = 5;
const int T_DECO = 6;
const int T_ECLECTIC = 7;
const int T_CLAD = 8;
const int T_STEEL = 9;
const int T_BRICKWORKS = 10;
const int T_SHED = 11;
const int T_WALK_UP = 12;
const int T_RIBBED = 13;
const int T_BAND = 14;
const int T_NEOCLASSIC = 15;
const int T_VERANDA = 16;
const int T_STUDIO = 17;
const int T_SHAFTED = 18;
const int T_HOUSING = 19;
const int T_MIRROR = 20;
const int T_FINNED = 21;
const int T_BRISE = 22;
const int T_CAR_PARK = 23;

/// White paint on wood and mouldings.
const vec3 WHITEWASH = vec3(0.470, 0.460, 0.430);
const vec3 BARE_BRICK = vec3(0.270, 0.112, 0.060);
const vec3 BARE_CONCRETE = vec3(0.255, 0.246, 0.230);

/// Which sort, or -1 for one of the five ways of its kind.
int typology_of(int kind, int seed) {
	return kind < FIRST_TYPE_CODE ? -1 : (kind - FIRST_TYPE_CODE) * 8 + (seed >> 5);
}

/// One of 32: its colours and the small choices.
int variant_of(int seed) {
	return seed & 31;
}

/// What it is for, which decides the lights and the height of its floors.
int use_of(int typology) {
	if (typology <= T_SEVENTIES) {
		return HOUSE;
	}
	if (typology <= T_STEEL) {
		return SHOP;
	}
	if (typology <= T_SHED || typology == T_CAR_PARK) {
		return INDUSTRIAL;
	}
	return typology <= T_HOUSING ? APARTMENTS : OFFICE;
}

bool typed_balcony(int typology, int variant, int column) {
	if (typology == T_WALK_UP) {
		return column % 4 == 2 && (variant & 4) != 0;
	}
	if (typology == T_RIBBED) {
		return column % 4 == 1;
	}
	if (typology == T_NEOCLASSIC) {
		return column % 4 < 2;
	}
	if (typology == T_VERANDA) {
		return column % 4 != 3;
	}
	return typology == T_STUDIO && (column + 1) % 3 == 0 && (variant & 8) != 0;
}

vec3 vivid_tone_paints(int i) {
	vec3 found = vec3(0.045, 0.120, 0.235);
	found = i == 1 ? vec3(0.330, 0.050, 0.030) : found;
	found = i == 2 ? vec3(0.060, 0.190, 0.120) : found;
	found = i == 3 ? vec3(0.430, 0.240, 0.030) : found;
	found = i == 4 ? vec3(0.200, 0.090, 0.055) : found;
	found = i == 5 ? vec3(0.090, 0.215, 0.250) : found;
	found = i == 6 ? vec3(0.420, 0.150, 0.050) : found;
	found = i == 7 ? vec3(0.150, 0.060, 0.130) : found;
	return found;
}

/// A strong colour for bands, doors and painted ground floors.
vec3 vivid_tone(int index) {
	return vivid_tone_paints(index % 8);
}

int typed_wall_homes(int i) {
	int found = 15;
	found = i == 1 ? 1 : found;
	found = i == 2 ? 9 : found;
	found = i == 3 ? 6 : found;
	found = i == 4 ? 0 : found;
	found = i == 5 ? 5 : found;
	found = i == 6 ? 7 : found;
	found = i == 7 ? 12 : found;
	return found;
}

int typed_wall_stucco(int i) {
	int found = 0;
	found = i == 1 ? 5 : found;
	found = i == 2 ? 9 : found;
	found = i == 3 ? 12 : found;
	found = i == 4 ? 6 : found;
	found = i == 5 ? 1 : found;
	found = i == 6 ? 14 : found;
	found = i == 7 ? 3 : found;
	return found;
}

vec3 typed_wall_boxes(int i) {
	vec3 found = vec3(0.520, 0.512, 0.490);
	found = i == 1 ? vec3(0.290, 0.280, 0.262) : found;
	found = i == 2 ? vec3(0.480, 0.460, 0.415) : found;
	found = i == 3 ? vec3(0.120, 0.118, 0.115) : found;
	return found;
}

int typed_wall_tired(int i) {
	int found = 12;
	found = i == 1 ? 0 : found;
	found = i == 2 ? 2 : found;
	found = i == 3 ? 1 : found;
	found = i == 4 ? 11 : found;
	found = i == 5 ? 9 : found;
	found = i == 6 ? 13 : found;
	found = i == 7 ? 15 : found;
	return found;
}

int typed_wall_ices(int i) {
	int found = 12;
	found = i == 1 ? 9 : found;
	found = i == 2 ? 6 : found;
	found = i == 3 ? 1 : found;
	found = i == 4 ? 0 : found;
	found = i == 5 ? 7 : found;
	found = i == 6 ? 14 : found;
	found = i == 7 ? 15 : found;
	return found;
}

int typed_wall_old(int i) {
	int found = 5;
	found = i == 1 ? 9 : found;
	found = i == 2 ? 1 : found;
	found = i == 3 ? 6 : found;
	found = i == 4 ? 3 : found;
	found = i == 5 ? 7 : found;
	found = i == 6 ? 14 : found;
	found = i == 7 ? 0 : found;
	return found;
}

vec3 typed_wall_skins(int i) {
	vec3 found = vec3(0.062, 0.062, 0.064);
	found = i == 1 ? vec3(0.165, 0.088, 0.046) : found;
	found = i == 2 ? vec3(0.270, 0.260, 0.242) : found;
	found = i == 3 ? vec3(0.250, 0.108, 0.060) : found;
	return found;
}

vec3 typed_wall_sheets(int i) {
	vec3 found = vec3(0.330, 0.340, 0.345);
	found = i == 1 ? vec3(0.400, 0.395, 0.370) : found;
	found = i == 2 ? vec3(0.105, 0.175, 0.260) : found;
	found = i == 3 ? vec3(0.215, 0.250, 0.215) : found;
	return found;
}

int typed_wall_tiles(int i) {
	int found = 12;
	found = i == 1 ? 7 : found;
	found = i == 2 ? 1 : found;
	found = i == 3 ? 6 : found;
	found = i == 4 ? 9 : found;
	found = i == 5 ? 0 : found;
	found = i == 6 ? 3 : found;
	found = i == 7 ? 15 : found;
	return found;
}

vec3 typed_wall_stone_dust(int i) {
	vec3 found = vec3(0.300, 0.270, 0.215);
	found = i == 1 ? vec3(0.265, 0.255, 0.235) : found;
	found = i == 2 ? vec3(0.350, 0.325, 0.275) : found;
	found = i == 3 ? vec3(0.305, 0.235, 0.190) : found;
	return found;
}

vec3 typed_wall_creams(int i) {
	vec3 found = vec3(0.445, 0.385, 0.290);
	found = i == 1 ? vec3(0.430, 0.400, 0.345) : found;
	found = i == 2 ? vec3(0.395, 0.320, 0.225) : found;
	found = i == 3 ? vec3(0.465, 0.440, 0.390) : found;
	return found;
}

vec3 typed_wall_new(int i) {
	vec3 found = vec3(0.480, 0.470, 0.445);
	found = i == 1 ? vec3(0.330, 0.325, 0.315) : found;
	found = i == 2 ? vec3(0.420, 0.395, 0.350) : found;
	found = i == 3 ? vec3(0.265, 0.262, 0.258) : found;
	return found;
}

vec3 typed_wall_pairs(int i) {
	vec3 found = vec3(0.262, 0.112, 0.062);
	found = i == 1 ? vec3(0.330, 0.205, 0.120) : found;
	found = i == 2 ? vec3(0.225, 0.090, 0.055) : found;
	found = i == 3 ? vec3(0.200, 0.150, 0.110) : found;
	return found;
}

int typed_wall_estate(int i) {
	int found = 0;
	found = i == 1 ? 12 : found;
	found = i == 2 ? 9 : found;
	found = i == 3 ? 15 : found;
	return found;
}

vec3 typed_wall(int typology, int variant) {
	if (typology == T_GABLE || typology == T_ROW) {
		return plaster_tone(typed_wall_homes(variant % 8));
	}
	if (typology == T_PALACETE) {
		return plaster_tone(typed_wall_stucco(variant % 8));
	}
	if (typology == T_SELF_BUILT || typology == T_BRICKWORKS) {
		return BARE_BRICK * (0.82 + 0.09 * float(variant % 4));
	}
	if (typology == T_MODERN) {
		return typed_wall_boxes(variant % 4);
	}
	if (typology == T_SEVENTIES) {
		return plaster_tone(typed_wall_tired(variant % 8));
	}
	if (typology == T_DECO) {
		return plaster_tone(typed_wall_ices(variant % 8));
	}
	if (typology == T_ECLECTIC) {
		return plaster_tone(typed_wall_old(variant % 8));
	}
	if (typology == T_CLAD) {
		return plaster_tone(variant % 3 == 0 ? 8 : 0);
	}
	if (typology == T_STEEL) {
		return typed_wall_skins(variant % 4);
	}
	if (typology == T_SHED) {
		return typed_wall_sheets(variant % 4);
	}
	if (typology == T_WALK_UP) {
		return plaster_tone(typed_wall_tiles(variant % 8));
	}
	if (typology == T_RIBBED) {
		return typed_wall_stone_dust(variant % 4);
	}
	if (typology == T_BAND) {
		return vec3(0.430, 0.425, 0.400);
	}
	if (typology == T_NEOCLASSIC) {
		return typed_wall_creams(variant % 4);
	}
	if (typology == T_VERANDA) {
		return typed_wall_new(variant % 4);
	}
	if (typology == T_STUDIO) {
		return variant % 3 == 0 ? vec3(0.075, 0.076, 0.080) : vec3(0.470, 0.465, 0.450);
	}
	if (typology == T_SHAFTED) {
		return typed_wall_pairs(variant % 4);
	}
	if (typology == T_HOUSING) {
		return plaster_tone(typed_wall_estate(variant % 4));
	}
	if (typology == T_MIRROR) {
		return variant % 2 == 0 ? vec3(0.062, 0.058, 0.058) : vec3(0.170, 0.115, 0.092);
	}
	if (typology == T_FINNED) {
		return variant % 3 == 0 ? vec3(0.080, 0.080, 0.084) : vec3(0.400, 0.402, 0.400);
	}
	if (typology == T_BRISE) {
		return variant % 2 == 0 ? BARE_CONCRETE : vec3(0.425, 0.418, 0.392);
	}
	return BARE_CONCRETE * 0.9;
}

vec3 typed_trim(int typology, int variant) {
	if (typology == T_SELF_BUILT || typology == T_BRICKWORKS || typology == T_BRISE) {
		return BARE_CONCRETE;
	}
	if (typology == T_MODERN) {
		return typed_wall(typology, variant) * (variant % 4 == 3 ? 1.6 : 0.96);
	}
	if (typology == T_CLAD || typology == T_STEEL || typology == T_MIRROR || typology == T_CAR_PARK) {
		return vec3(0.075);
	}
	if (typology == T_SHED || typology == T_RIBBED || typology == T_FINNED) {
		return typed_wall(typology, variant) * 1.18;
	}
	if (typology == T_VERANDA) {
		return variant % 4 == 0 ? vec3(0.205, 0.125, 0.075) : WHITEWASH;
	}
	if (typology == T_STUDIO) {
		return variant % 3 == 0 ? vec3(0.200, 0.115, 0.062) : vec3(0.085);
	}
	if (typology == T_SHAFTED) {
		return vec3(0.400, 0.380, 0.335);
	}
	if (typology == T_HOUSING) {
		return mix(vivid_tone(variant / 4), vec3(0.32), 0.25);
	}
	return WHITEWASH;
}
