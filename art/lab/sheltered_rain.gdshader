shader_type spatial;
render_mode unshaded, cull_disabled;
uniform bool retail = false;
uniform vec4 stop_bounds = vec4(0.0);
uniform float stop_height = 0.0;
uniform bool drizzle = false;
uniform vec3 umbrella = vec3(0.0);
uniform vec3 lamps[20];
uniform vec3 hues[20];
varying vec4 streak;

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
	if (stop_height > 0.0 && all(lessThan(abs(p.xz - stop_bounds.xy), stop_bounds.zw))) {
		inside = true;
		roof = stop_height;
	}
	if (umbrella.z>0. && distance(p.xz,umbrella.xy)<umbrella.z) {
		inside = true;
		roof = 2.05;
	}
	float exposed = (inside && p.y<roof) ? 0. : 1.;
	streak = vec4(.395,.653,1.,.15*exposed);
	if (drizzle) {
		// A gota acompanha a câmera. O facho permanece preso à luminária.
		vec3 light = vec3(0.);
		for (int i=0; i<20; i++) {
			vec3 d = lamps[i] - p;
			float r = clamp(1.4 + .56*d.y,1.4,5.7);
			float beam = max(0.,1. - dot(d.xz,d.xz)/(r*r));
			light += hues[i] * beam*beam * smoothstep(-.5,.3,d.y);
		}
		float distance_to_eye = length(p-CAMERA_POSITION_WORLD);
		float fade = smoothstep(.7,2.9,distance_to_eye) * (1.-smoothstep(18.,32.,distance_to_eye));
		streak = vec4(vec3(.24,.39,.66)+light*1.52,exposed*fade*(.10+.23*min(1.,length(light))));
	}
}

void fragment(){
	ALBEDO=streak.rgb;
	ALPHA=streak.a;
}
