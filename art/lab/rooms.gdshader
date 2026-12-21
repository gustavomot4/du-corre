shader_type spatial;

uniform float id;
uniform bool daylight=false;
varying vec3 pos;
varying vec3 axis;
varying float unit;

float hash(vec2 p){
	vec3 q=fract(p.xyx*.1031);
	q+=dot(q,q.yzx+33.33);
	return fract((q.x+q.y)*q.z);
}

void vertex(){
	pos=(MODEL_MATRIX*vec4(VERTEX,1.)).xyz;
	axis=normalize(MODEL_MATRIX[0].xyz);
	unit=hash(MODEL_MATRIX[3].xz+vec2(id,MODEL_MATRIX[3].y));
}

void fragment(){
	vec3 eye=normalize(CAMERA_POSITION_WORLD-pos);
	vec2 tilt=vec2(dot(eye,axis),eye.y);
	float c=max(.12,abs(dot(eye,cross(axis,vec3(0.,1.,0.)))));
	vec2 p=vec2(UV.x,1.-UV.y);
	// Interseção com laterais, teto e fundo de um cômodo recuado.
	vec2 ray=-tilt/c;
	vec2 dist=mix(p,1.-p,step(vec2(0.),ray))/max(vec2(.001),abs(ray));
	float travel=min(min(dist.x,dist.y),1.18);
	vec2 q=p+ray*travel;
	float light=step(.712,unit);
	vec3 lamp=unit>.931?vec3(.68,.79,1.):unit>.822?vec3(1.,.68,.32):vec3(1.,.43,.15);
	float interior=(.23+.35*q.y+.19*step(1.175,travel)+.13*step(.998,q.y));
	float frame=step(.32,q.x)*step(q.x,.78)*step(.40,q.y)*step(q.y,.68)*step(1.17,travel);
	interior*=1.-.54*frame;
	float cupboard=step(q.x,.25+unit*.22)*step(q.y,.54)*step(1.17,travel);
	interior*=1.-.79*cupboard;
	float side=abs(p.x-.5);
	float curtain=smoothstep(.15+.26*fract(unit*37.),.175+.26*fract(unit*37.),side);
	interior=mix(interior,.17+.18*pow(abs(sin(p.x*57.+unit)),2.),curtain);
	float blind=step(.25+.82*fract(unit*7.24),p.y);
	interior=mix(interior,.20+.08*cos(p.y*119.),blind);
	float fresnel=pow(1.-min(1.,c),3.);
	float horizon=1.-smoothstep(-.28,.42,eye.y);
	vec3 glass=mix(vec3(.018,.034,.048),vec3(.145,.235,.31),horizon);
	ALBEDO=glass*(daylight?.76:.28)+vec3(.046)*curtain;
	EMISSION=lamp*interior*light*(daylight?.042:1.33)*(1.-.75*fresnel)+glass*(.09+.38*fresnel)*(daylight?1.22:.32);
	ROUGHNESS=.19+.16*blind;
	SPECULAR=.72;
}
