shader_type spatial;
render_mode cull_disabled, depth_draw_never;

uniform float wetness = .85;
varying vec3 world;
float noise_cell(vec2 p) {
	vec3 q=fract(vec3(p.xyx)*.1031);
	q+=dot(q,q.yzx+33.33);
	return fract((q.x+q.y)*q.z);
}

void vertex() {
	world=(MODEL_MATRIX*vec4(VERTEX,1.)).xyz;
}

void fragment() {
	vec3 n=normalize(NORMAL);
	float fresnel=pow(1.-abs(dot(VIEW,n)),4.);
	float border=1.-smoothstep(.0,.045,min(UV.x,1.-UV.x));
	float haze=1.-smoothstep(.55,1.17,world.y);
	vec2 pane=vec2(world.z,world.y);
	vec2 grid=pane*vec2(80.,38.);
	vec2 offset=fract(grid)-.5;
	float speck=(1.-smoothstep(.038,.19,length(offset))) * step(.92,noise_cell(floor(grid)));
	speck*=wetness*haze;
	// A fachada oposta se desloca no vidro com a câmera. A projeção
	// distante complementa as luzes locais da sonda na faixa visível.
	vec3 look=normalize(world-CAMERA_POSITION_WORLD);
	vec3 ray=reflect(look,vec3(-1.,0.,0.));
	float pane_front=step(world.x,9.72)*step(ray.x,-.02);
	vec3 hit=world+ray*(world.x+11.2)/max(.02,-ray.x);
	vec2 units=hit.zy/vec2(2.4,3.);
	vec2 edge=abs(fract(units)-.5);
	float bay=(1.-smoothstep(.25,.34,edge.x))*(1.-smoothstep(.20,.30,edge.y));
	float window=step(.77,noise_cell(floor(units)));
	vec3 shine=vec3(.019,.034,.058)+bay*window*step(3.45,hit.y)*vec3(.75,.61,.39);
	float streak=1.-smoothstep(.02,.33,abs(mod(hit.z+6.+10.5,21.)-10.5));
	shine+=vec3(.11,.175,.24)*streak*step(.0,hit.y);
	float grime=noise_cell(floor(pane*vec2(183.,3.)));
	ALBEDO=vec3(.035,.084,.095);
	EMISSION=shine*pane_front;
	ALPHA=.125+.41*fresnel+.11*border+.10*haze+.23*speck+.014*grime;
	ROUGHNESS=.105+.14*haze;
	SPECULAR=.68;
}
