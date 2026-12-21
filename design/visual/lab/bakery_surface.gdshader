shader_type spatial;
render_mode cull_disabled;

// O relevo e a junta acompanham a peça em metros, inclusive nas quinas.
uniform vec3 tint : source_color;
uniform int finish = 0;
uniform vec2 module_m = vec2(.2);
varying vec3 world;
varying vec3 axis;

float hash2(vec2 p) {
	vec3 q = fract(vec3(p.xyx)*.1031);
	q += dot(q,q.zyx+33.33);
	return fract((q.x+q.y)*q.z);
}

float noise2(vec2 p) {
	vec2 i=floor(p), f=fract(p);
	f *= f*(3.-2.*f);
	return mix(mix(hash2(i),hash2(i+vec2(1,0)),f.x), mix(hash2(i+vec2(0,1)),hash2(i+1.),f.x),f.y);
}

void vertex(){
	world = (MODEL_MATRIX * vec4(VERTEX,1.)).xyz;
	axis = normalize(MODEL_NORMAL_MATRIX * NORMAL);
}

void fragment(){
	vec3 n=normalize(axis);
	vec3 u=abs(n.x)>.5 ? vec3(0.,0.,1.) : vec3(1.,0.,0.);
	vec3 v=abs(n.y)>.5 ? vec3(0.,0.,1.) : vec3(0.,1.,0.);
	vec2 p=vec2(dot(u,world),dot(v,world));
	float px=max(.0004,max(fwidth(p).x,fwidth(p).y));
	float grain=noise2(p*180.);
	float stain=noise2(p*3.1);
	float fine=1.-smoothstep(.002,.016,px);
	vec3 base=tint*(.89+.17*stain+.13*(grain-.5)*fine);
	vec2 perturb=vec2(0.);
	float rough=.42;
	if (finish<=2) {
		// Azulejo esmaltado, piso de granilite e pastilha das colunas.
		vec2 tile=(p-vec2(0.,.16))/module_m;
		if(finish==0) tile.x+=.5*mod(floor(tile.y),2.);
		if(finish==1) tile=mat2(vec2(.707,.707),vec2(-.707,.707))*tile;
		vec2 cell=floor(tile);
		vec2 f=fract(tile)-.5;
		vec2 edge=(.5-abs(f))*module_m;
		float d=min(edge.x,edge.y);
		float grout=(1.-smoothstep(.001-px*.5,.0018+px*.5,d))*min(1.,.004/px);
		float bevel=1.-smoothstep(0.,.006+px,d);
		float variation=hash2(cell);
		if(finish==1){
			base*=mix(.12,1.,mod(cell.x+cell.y,2.));
			base*=.9+.22*grain;
		}
		base*=.84+variation*.24;
		base=mix(base,vec3(.085,.071,.061),grout*.86);
		rough=.20+grout*.48+.11*variation;
		perturb=.28*bevel*(edge.x<edge.y ? vec2(sign(f.x),0.) : vec2(0.,sign(f.y)));
		perturb+=.017*(vec2(variation,noise2(p*9.))-.5);
	}else if(finish==3){
		// Madeira selada na direção das réguas.
		float line=noise2(p*vec2(3.1,97.)+vec2(0.,stain*2.8));
		base*=.71+.43*line+.22*noise2(p*vec2(1.,15.));
		rough=.30+.13*line;
	}else if(finish==4){
		// Lona costurada com ourela de cor creme.
		float seam=abs(fract((world.z+16.)/.4)-.5)*.4;
		float hem=1.-smoothstep(.006,.012+px,seam);
		float stripe=1.-smoothstep(.068-px,.069+px,seam);
		base=mix(base,vec3(.65,.50,.32),stripe*.90);
		base*=1.-.23*hem;
		base*=.92+.1*grain*fine;
		rough=.88;
	}else{
		float film=noise2(p*vec2(37.,.85));
		base*=.86+.19*film+.1*stain;
		rough=.34+.14*grain;
	}
	float dirt=(1.-smoothstep(.16,.60,world.y))*(1.-stain*.56);
	ALBEDO=base*(1.-.48*dirt);
	ROUGHNESS=rough;
	NORMAL=normalize(mat3(VIEW_MATRIX)*(n+u*perturb.x+v*perturb.y));
}
