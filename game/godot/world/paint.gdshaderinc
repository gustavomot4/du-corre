// Painted concrete: tools/osm-import packs the colour in 3, 3 and 2 bits of the
// first data byte. What the survey calls "red" is the paint of a red beam, so
// everything comes out a bit darker and duller.
vec3 paint(float byte) {
	int bits = int(byte * 255.0 + 0.5);
	vec3 tone = vec3(float(bits >> 5), float(bits >> 2 & 7), float(bits & 3)) / vec3(7.0, 7.0, 3.0);
	return tone * tone * vec3(0.40, 0.46, 0.48) + 0.012;
}
