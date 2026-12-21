shader_type sky;

float panel(vec3 dir, vec3 center, float half_width, float half_height) {
	vec3 n = normalize(center);
	vec3 right = normalize(cross(n, vec3(0., 1., 0.)));
	vec3 up = cross(right, n);
	vec2 p = abs(vec2(dot(dir, right), dot(dir, up))) / max(dot(n, dir), .001);
	float d = max(p.x - half_width, p.y - half_height);
	return (1. - smoothstep(-.035, .035, d)) * step(.01, dot(n, dir));
}

void sky() {
	vec3 d = EYEDIR;
	vec3 room = mix(vec3(.075, .083, .10), vec3(.34, .36, .39), smoothstep(-.05, .9, d.y));
	room += vec3(3.3) * panel(d, vec3(-.9, .72, .1), 1.25, .135);
	room += vec3(2.8) * panel(d, vec3(.9, .42, -.2), 1.1, .085);
	room += vec3(4.8) * panel(d, vec3(.05, .9, .15), .93, .25);
	room += vec3(1.8) * panel(d, vec3(-.1, .38, -.95), .86, .13);
	COLOR = room * .64;
}
