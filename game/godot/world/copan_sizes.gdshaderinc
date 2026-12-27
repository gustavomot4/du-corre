// Edifício Copan: the sizes that tools/osm-import/src/landmarks/copan.rs also has.
// Change both together. After building_style.gdshaderinc, which has `hash`.
const int WAVE = 20;
const float COPAN_FOOT = 14.4;
const float COPAN_STOREY = 3.25;
const float COPAN_TOP = 118.4;
/// Three sunshades to a floor, but for the two floors of the machines.
const float COPAN_SHADE = COPAN_STOREY / 3.0;
const float COPAN_BARE_LOW = 14.0;
const float COPAN_BARE_HIGH = 22.0;
/// What a wall is, in the blue of its colour.
const int COPAN_FRONT = 0;
const int COPAN_KITCHENS = 1;
const int COPAN_SERVICE = 2;
const int COPAN_GABLE = 3;
const int COPAN_LANDING = 4;
const int COPAN_RIBBON = 5;
const int COPAN_LIFTS = 6;
const int COPAN_SPIRAL = 7;
const int COPAN_TERRACE = 8;
const int COPAN_MEZZANINE = 9;
const int COPAN_ATTIC = 10;

/// Thinner than a pixel, sunshades of real concrete flicker. From this distance on
/// the glass comes forward to meet their edges, and draws them itself.
const vec2 COPAN_PULL_M = vec2(50.0, 88.0);

/// How far what stands in front of a wall sticks out.
float copan_depth(int look) {
	return look == COPAN_FRONT ? 1.35 : (look == COPAN_KITCHENS || look == COPAN_SERVICE ? 1.0 : 0.0);
}

/// How far that wall comes forward, seen from so many metres.
float copan_pull(int look, float distance_m) {
	return copan_depth(look) * smoothstep(COPAN_PULL_M.x, COPAN_PULL_M.y, distance_m);
}

/// Whether somebody is home behind the sunshades, and how much light that is.
/// `room` is the bay and the floor.
float copan_home(vec2 room, float share) {
	return step(hash(room + 60.0), share) * mix(0.45, 1.0, hash(room + 8.0));
}

/// The colour of that light.
vec3 copan_lamp(vec2 room) {
	return mix(vec3(1.0, 0.74, 0.46), vec3(0.84, 0.93, 1.0), step(0.78, hash(room + 5.0)));
}

/// How many homes of the front have a light on.
const float COPAN_FRONT_SHARE = 0.34;
/// Between two fins of the front.
const float COPAN_BAY = 4.37;
