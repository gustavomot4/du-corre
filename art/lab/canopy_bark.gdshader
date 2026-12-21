shader_type spatial;

varying vec3 pos;

void vertex() {
	pos = (MODEL_MATRIX * vec4(VERTEX,1.)).xyz;
}

float bark(vec2 p) {
	vec2 cell = floor(p);
	vec2 w = smoothstep(vec2(0.),vec2(1.),fract(p));
	vec4 n = dot(cell,vec2(59.,173.)) + vec4(0.,59.,173.,232.);
	n = fract(sin(n)*13031.42);
	return mix(mix(n.x,n.y,w.x),mix(n.z,n.w,w.x),w.y);
}

void fragment() {
	vec2 p = vec2(UV.x*1.37,UV.y);
	float knot = bark(p*vec2(5.,3.));
	float ridges = bark(p*vec2(34.,4.)+knot*2.);
	float grain = bark(p*vec2(127.,45.)+ridges);
	float rough = smoothstep(.09,.41,ridges+.23*grain);
	vec3 wood = mix(vec3(.067,.045,.034),vec3(.221,.175,.118),knot);
	vec3 moss = vec3(.16,.191,.092);
	ALBEDO = mix(wood,moss,.65*smoothstep(.69,.86,knot+.21*grain)) *
		(.31+.65*rough) * (.51+.73*grain) * mix(.42,1.,smoothstep(.18,1.15,pos.y));
	ROUGHNESS = .96;
}
