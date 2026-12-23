// What is written on a prop: the two labels of dc_world::Prop, low and high byte
// of each. They come in the custom values of an instance or, for the one a car
// sent flying, in a value of its own.
instance uniform vec4 own_labels = vec4(-1.0);

ivec2 labels_of(vec4 custom) {
	ivec4 b = ivec4((own_labels.x < 0.0 ? custom : own_labels) * 255.0 + 0.5);
	return ivec2(b.x | (b.y << 8), b.z | (b.w << 8));
}

// Reads one cell of a drawing without letting its neighbours in: far away it
// stops at a level where a cell still has a few texels.
vec4 cell_at(sampler2D map, vec2 cell, vec2 size, vec2 q, vec2 dx, vec2 dy) {
	const float LEAST = 12.0;
	vec2 whole = vec2(textureSize(map, 0));
	float wide = max(max(length(dx * size), length(dy * size)), 0.0001);
	float keep = min(1.0, size.y / LEAST / wide);
	vec2 per = size / whole;
	return textureGrad(map, (cell + clamp(q, 0.015, 0.985)) * per, dx * per * keep, dy * per * keep);
}
