// What a floor reads of floor_mirror.gd. Any camera but the player's, like the one of a
// reflection probe, looks from elsewhere and gets nothing: they do not see the layer of
// the player's car (car_mirror.gd).
const uint PLAYER_CAR_LAYER = 2u;
// The mirror itself does not see this one: LAYER in floor_mirror.gd.
const uint FLOOR_LAYER = 8u;
const int FLOOR_TAPS = 12;
// How far the relief of the floor pushes the picture, and how wide a rough floor
// spreads it, in screens.
const float FLOOR_BEND = 0.35;
const float FLOOR_SPREAD = 0.055;
// One lamp far brighter than the rest would leave dots.
const float FLOOR_CLIP = 12.0;

// `lean` is how much the normal of the point leans away from the one of the plane, in
// view space.
vec3 floor_picture(sampler2D picture, vec2 screen, vec2 lean, float rough, vec2 pixel) {
	// The camera of the mirror sees left on the right.
	vec2 at = vec2(1.0 - screen.x, screen.y) - lean * FLOOR_BEND;
	float wide = clamp(rough, 0.0, 0.6) * FLOOR_SPREAD;
	float turn = 6.283 * fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715))));
	vec3 sum = vec3(0.0);
	for (int i = 0; i < FLOOR_TAPS; i++) {
		float r = sqrt((float(i) + 0.5) / float(FLOOR_TAPS));
		float a = turn + float(i) * 2.399;
		vec2 tap = at + vec2(cos(a) * 0.5, sin(a)) * r * wide;
		sum += min(texture(picture, tap).rgb, vec3(FLOOR_CLIP));
	}
	return sum / float(FLOOR_TAPS);
}

// How much of it a floor gives back, looked at from `facing` (the cosine).
float floor_shine(float specular, float rough, float facing) {
	float least = 0.08 * specular;
	float most = max(1.0 - rough, least);
	return least + (most - least) * pow(1.0 - clamp(facing, 0.0, 1.0), 5.0);
}
