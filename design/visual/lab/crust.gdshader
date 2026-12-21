shader_type spatial;
uniform float rough = .64;
varying vec3 world;

float hash2(vec2 p) {
	vec3 q = fract(p.xyx*.1031);
	q += dot(q,q.zyx+33.33);
	return fract((q.x+q.y)*q.z);
}

void vertex(){
	world = (MODEL_MATRIX*vec4(VERTEX,1.)).xyz;
}

void fragment() {
	vec2 point = vec2(world.x*1.12 + world.z,world.y + world.x*.72);
	float grain = hash2(floor(point*480.));
	float cell = hash2(floor(point*170.));
	float weight = 1.-smoothstep(.001,.008,length(fwidth(point)));
	float spot = (1.-smoothstep(.02,.22,cell))*weight;
	vec3 baked = pow(max(COLOR.rgb,vec3(.0)),vec3(2.15));
	float toast = rough>.6 ? 1. : .45;
	baked *= 1. + (grain-.55)*.42*weight - spot*.42*toast;
	ALBEDO = baked;
	ROUGHNESS = clamp(rough+.15+weight*(grain-.5)*.28,.34,.96);
	SPECULAR = .26;
	NORMAL = normalize(NORMAL+vec3(grain-.5,cell-.5,0.)*(.18+.12*toast)*weight);
}
