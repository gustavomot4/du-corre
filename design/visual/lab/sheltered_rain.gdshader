shader_type spatial;
render_mode unshaded, cull_disabled;
uniform bool retail = false;
varying float exposed;

void vertex(){
	vec3 p=MODEL_MATRIX[3].xyz;
	float roof=clamp(2.71+(p.x-7.7)*.19,2.71,3.2);
	bool inside=p.x>7.7 && p.x<14.4 && abs(p.z+12.)<4.;
	if(retail && p.x< -8.94 && abs(p.z+8.)<4.){
		inside=true;
		roof=3.14;
	}
	if(retail && p.x>9.24 && abs(p.z+44.)<4.){
		inside=true;
		roof=3.53;
	}
	exposed=(inside && p.y<roof) ? 0. : 1.;
}

void fragment(){
	ALBEDO=vec3(.395,.653,1.);
	ALPHA=.15*exposed;
}
